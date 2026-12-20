#requires -Version 7.3
param(
	[switch]$VerifyOnly,
	[string]$PackageDirectory = (Join-Path (Split-Path -Parent $PSScriptRoot) 'target\windows')
)
$ErrorActionPreference = 'Stop'
if (!$IsWindows) {
	throw 'Windows packaging tools are required'
}

$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root

$metadata = cargo metadata --locked --format-version 1 --no-deps --manifest-path src-tauri/Cargo.toml | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) {
	throw 'Cargo metadata unavailable'
}
$package = $metadata.packages | Where-Object name -eq 'devenvlite'
$version = $package.version
$packageVersion = (Get-Content -LiteralPath package.json -Raw | ConvertFrom-Json).version
$tauriVersion = (Get-Content -LiteralPath src-tauri/tauri.conf.json -Raw | ConvertFrom-Json).version
if ($version -ne $packageVersion -or $version -ne $tauriVersion) {
	throw "Version mismatch: Cargo=$version package=$packageVersion tauri=$tauriVersion"
}
$targetDirectory = $metadata.target_directory
$bundleDirectory = Join-Path $targetDirectory 'release\bundle'
$output = $PackageDirectory
$setupName = "DevEnvLite_${version}_x64-setup.exe"
$msiName = "DevEnvLite_${version}_x64.msi"
$setupPath = Join-Path $output $setupName
$msiPath = Join-Path $output $msiName
$setupSigPath = "$setupPath.sig"
$msiSigPath = "$msiPath.sig"
$updaterPath = Join-Path $output 'updater.json'

function Get-SingleMsiRecord([string]$sql) {
	$view = $database.OpenView($sql)
	[void]$view.Execute()
	$row = $view.Fetch()
	if (!$row -or $view.Fetch()) {
		throw 'Expected exactly one MSI record'
	}
	return , $row
}

function Find-SingleFile([string]$directory, [string]$filter) {
	if (!(Test-Path -LiteralPath $directory -PathType Container)) {
		throw "Missing bundle directory: $directory"
	}
	$files = @(Get-ChildItem -LiteralPath $directory -File -Filter $filter)
	if ($files.Count -ne 1) {
		throw "Expected exactly one $filter file under $directory, found $($files.Count)"
	}
	return $files[0]
}

function New-Packages {
	if ([string]::IsNullOrWhiteSpace($env:TAURI_SIGNING_PRIVATE_KEY)) {
		throw 'TAURI_SIGNING_PRIVATE_KEY is required to create updater artifacts'
	}
	if (Test-Path -LiteralPath $output) {
		Remove-Item -LiteralPath $output -Recurse -Force
	}
	pnpm exec tauri build --ci --bundles nsis,msi
	if ($LASTEXITCODE -ne 0) {
		throw 'Cannot build Windows desktop packages'
	}

	$nsisFile = Find-SingleFile (Join-Path $bundleDirectory 'nsis') '*setup*.exe'
	$nsisSig = Find-SingleFile (Join-Path $bundleDirectory 'nsis') '*.sig'
	$msiFile = Find-SingleFile (Join-Path $bundleDirectory 'msi') '*.msi'
	$msiSig = Find-SingleFile (Join-Path $bundleDirectory 'msi') '*.sig'

	[void](New-Item -ItemType Directory -Path $output -Force)
	Copy-Item -LiteralPath $nsisFile.FullName -Destination $setupPath -Force
	Copy-Item -LiteralPath $nsisSig.FullName -Destination $setupSigPath -Force
	Copy-Item -LiteralPath $msiFile.FullName -Destination $msiPath -Force
	Copy-Item -LiteralPath $msiSig.FullName -Destination $msiSigPath -Force
}

function Test-Packages {
	foreach ($file in @($setupPath, $msiPath, $setupSigPath, $msiSigPath)) {
		if (!(Test-Path -LiteralPath $file -PathType Leaf)) {
			throw "Missing package file: $file"
		}
	}
	$setupSignature = (Get-Content -LiteralPath $setupSigPath -Raw).Trim()
	if ($setupSignature.Length -lt 20) {
		throw 'Empty NSIS updater signature'
	}
	$msiSignature = (Get-Content -LiteralPath $msiSigPath -Raw).Trim()
	if ($msiSignature.Length -lt 20) {
		throw 'Empty MSI updater signature'
	}

	$builtExe = Get-ChildItem -LiteralPath (Join-Path $targetDirectory 'release') -File -Filter '*.exe' |
		Where-Object { $_.Name -in @('DevEnvLite.exe', 'devenvlite.exe') } |
		Select-Object -First 1
	if (!$builtExe) {
		throw 'Cannot find built executable under target release directory'
	}
	$versionInfo = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($builtExe.FullName)
	if ($versionInfo.ProductVersion -ne $version -or $versionInfo.FileVersion -ne $version) {
		throw "Unexpected executable version: ProductVersion=$($versionInfo.ProductVersion) FileVersion=$($versionInfo.FileVersion)"
	}

	foreach ($artifact in @($builtExe.FullName, $setupPath, $msiPath)) {
		if ((Get-AuthenticodeSignature -LiteralPath $artifact).Status -ne 'NotSigned') {
			throw "Expected an unsigned Windows package: $artifact"
		}
	}

	$stage = [System.IO.Directory]::CreateTempSubdirectory('devenvlite-msi-').FullName
	try {
		$installer = New-Object -ComObject WindowsInstaller.Installer
		$database = $installer.OpenDatabase($msiPath, 0)
		$property = Get-SingleMsiRecord "SELECT ``Value`` FROM ``Property`` WHERE ``Property`` = 'ProductVersion'"
		if ($property.StringData(1) -ne $version) {
			throw 'Incorrect MSI version'
		}
		$product = Get-SingleMsiRecord "SELECT ``Value`` FROM ``Property`` WHERE ``Property`` = 'ProductName'"
		if ($product.StringData(1) -ne 'DevEnvLite') {
			throw "Unexpected MSI product name: $($product.StringData(1))"
		}
		$file = Get-SingleMsiRecord 'SELECT `File`, `FileName`, `FileSize` FROM `File`'
		$id = $file.StringData(1)
		if ($id -notmatch '^[a-zA-Z_][a-zA-Z0-9_.]*$' -or $file.IntegerData(3) -ne $builtExe.Length) {
			throw 'Unexpected desktop payload in MSI'
		}
		$media = Get-SingleMsiRecord 'SELECT `Cabinet` FROM `Media`'
		if ($media.StringData(1) -notmatch '^#([a-zA-Z0-9_.-]+)$') {
			throw 'Missing embedded cabinet in MSI'
		}
		$cabinet = $Matches[1]
		$row = Get-SingleMsiRecord ("SELECT ``Data`` FROM ``_Streams`` WHERE ``Name`` = '{0}'" -f $cabinet)
		$cab = Join-Path $stage 'payload.cab'
		$stream = [IO.File]::Create($cab)
		try {
			while ($chunk = $row.ReadStream(1, 65536, 1)) {
				$stream.Write([Text.Encoding]::Latin1.GetBytes($chunk))
			}
		} finally {
			$stream.Dispose()
		}
		$payload = New-Item -ItemType Directory -Path (Join-Path $stage 'payload')
		& "$env:SystemRoot\System32\expand.exe" $cab "-F:$id" (Join-Path $payload.FullName '') | Out-Null
		$extracted = @(Get-ChildItem -LiteralPath $payload.FullName -File)
		if ($LASTEXITCODE -ne 0 -or $extracted.Count -ne 1 -or
			$extracted[0].Length -ne $builtExe.Length) {
			throw 'Embedded executable differs from the tested build'
		}
		# Tauri patches the main executable with bundle type information between
		# NSIS/MSI builds, so the embedded copy is verified by identity and
		# version instead of byte-for-byte hash.
		$embeddedVersion = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($extracted[0].FullName)
		if ($embeddedVersion.ProductVersion -ne $version -or $embeddedVersion.FileVersion -ne $version) {
			throw "Unexpected embedded executable version: $($embeddedVersion.ProductVersion)"
		}
		if ((Get-AuthenticodeSignature -LiteralPath $extracted[0].FullName).Status -ne 'NotSigned') {
			throw 'Expected an unsigned embedded executable'
		}
	} finally {
		$resolved = (Resolve-Path -LiteralPath $stage).Path
		if ($resolved -eq $stage -and (Split-Path -Parent $resolved) -eq [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetTempPath()) -and
			(Split-Path -Leaf $resolved) -like 'devenvlite-msi-*') {
			Remove-Item -LiteralPath $resolved -Recurse -Force
		}
	}

	foreach ($asset in @($setupName, $msiName)) {
		$file = Join-Path $output $asset
		$digest = "$file.sha256"
		$hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
		if ($VerifyOnly) {
			if (!(Test-Path -LiteralPath $digest -PathType Leaf)) {
				throw "Missing checksum: $digest"
			}
			if ((Get-Content -LiteralPath $digest -Raw).Trim() -ne $hash) {
				throw "SHA256 mismatch for $asset"
			}
		} else {
			Set-Content -LiteralPath $digest -Value $hash -Encoding ascii
		}
	}

	if ($VerifyOnly) {
		if (!(Test-Path -LiteralPath $updaterPath -PathType Leaf)) {
			throw "Missing updater manifest fragment: $updaterPath"
		}
		$fragment = Get-Content -LiteralPath $updaterPath -Raw | ConvertFrom-Json
		$entry = $fragment.'windows-x86_64'
		$expectedUrl = "https://github.com/ddki/devEnvLite/releases/download/v$version/$setupName"
		if (!$entry -or !$entry.signature -or $entry.url -ne $expectedUrl) {
			throw 'Incomplete or unexpected Windows updater fragment'
		}
	} else {
		$fragment = @{
			'windows-x86_64' = @{
				signature = $setupSignature
				url       = "https://github.com/ddki/devEnvLite/releases/download/v$version/$setupName"
			}
		}
		$fragment | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $updaterPath -Encoding utf8
	}

	Write-Output "Windows $version packages verified:"
	Write-Output "  $setupPath"
	Write-Output "  $msiPath"
}

if (!$VerifyOnly) {
	New-Packages
}
Test-Packages

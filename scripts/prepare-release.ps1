#requires -Version 7.3
param([Parameter(Mandatory)][string]$Tag)
$ErrorActionPreference = 'Stop'
if ($Tag -cnotmatch '^v(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,4})\z') {
	throw 'Expected a stable vMAJOR.MINOR.PATCH tag'
}
$version = [version]$Tag.Substring(1)
if ($version.Major -gt 255 -or $version.Minor -gt 255 -or $version.Build -gt 65535) {
	throw 'Version exceeds MSI limits'
}
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root

function Set-VersionField([string]$file, [string]$pattern) {
	$source = [System.IO.File]::ReadAllText($file)
	$matches = [regex]::Matches($source, $pattern)
	if ($matches.Count -ne 1) {
		throw "Missing or ambiguous version in $file"
	}
	$updated = [regex]::Replace($source, $pattern, {
		param($m)
		$m.Groups[1].Value + $version + $m.Groups[2].Value
	})
	$utf8 = New-Object System.Text.UTF8Encoding($false)
	[System.IO.File]::WriteAllText($file, $updated, $utf8)
}

Set-VersionField 'package.json' '(?m)^(\t"version": ")[^"]+(")'
Set-VersionField 'src-tauri/tauri.conf.json' '(?m)^(\t"version": ")[^"]+(")'
Set-VersionField 'src-tauri/Cargo.toml' '(?ms)^(\[package\]\r?\n.*?\r?\nversion = ")[^"]+(")'
Set-VersionField 'src-tauri/Cargo.lock' '(name = "devenvlite"\r?\nversion = ")[^"]+(")'

# GitHub runners use upstream registries while keeping the pinned tool versions.
if ($env:GITHUB_ACTIONS -eq 'true') {
	$misePath = Join-Path $root 'mise.toml'
	$mise = [System.IO.File]::ReadAllText($misePath)
	$start = $mise.IndexOf('[tools]')
	if ($start -lt 0) {
		throw 'Missing [tools] in mise.toml'
	}
	$utf8 = New-Object System.Text.UTF8Encoding($false)
	[System.IO.File]::WriteAllText($misePath, $mise.Substring($start), $utf8)
	[System.IO.File]::WriteAllText(
		(Join-Path $root '.cargo/config.toml'),
		"# Use crates.io on GitHub runners`n",
		$utf8
	)
}

Write-Output "Prepared DevEnvLite release $version"

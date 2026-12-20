import fs from "node:fs";
import path from "node:path";

const [, , packagesDir, outFile] = process.argv;
const tag = process.env.RELEASE_TAG || "";

if (!/^v(0|[1-9]\d{0,2})\.(0|[1-9]\d{0,2})\.(0|[1-9]\d{0,4})$/.test(tag)) {
	throw new Error(`Expected a stable vMAJOR.MINOR.PATCH RELEASE_TAG, got: ${tag}`);
}
if (!packagesDir || !outFile) {
	throw new Error("Usage: node scripts/assemble-latest-json.mjs <packages-dir> <output-file>");
}

const version = tag.slice(1);
const expectedPrefix = `https://github.com/ddki/devEnvLite/releases/download/${tag}/`;
const requiredPlatforms = [
	"windows-x86_64",
	"linux-x86_64",
	"darwin-aarch64",
	"darwin-x86_64",
];

function findFragments(dir) {
	const results = [];
	for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
		const fullPath = path.join(dir, entry.name);
		if (entry.isDirectory()) {
			results.push(...findFragments(fullPath));
		} else if (entry.name === "updater.json") {
			results.push(fullPath);
		}
	}
	return results;
}

const fragments = findFragments(packagesDir);
if (fragments.length === 0) {
	throw new Error(`No updater.json fragments found under ${packagesDir}`);
}

const platforms = {};
for (const fragment of fragments) {
	const data = JSON.parse(fs.readFileSync(fragment, "utf8"));
	for (const [platform, entry] of Object.entries(data)) {
		if (!requiredPlatforms.includes(platform)) {
			throw new Error(`Unexpected platform ${platform} in ${fragment}`);
		}
		if (platforms[platform]) {
			throw new Error(`Duplicate platform ${platform}`);
		}
		if (!entry || typeof entry.url !== "string" || typeof entry.signature !== "string") {
			throw new Error(`Incomplete updater entry for ${platform} in ${fragment}`);
		}
		const signature = entry.signature.trim();
		if (signature.length < 20) {
			throw new Error(`Empty updater signature for ${platform}`);
		}
		if (!entry.url.startsWith(expectedPrefix)) {
			throw new Error(`Unexpected updater url for ${platform}: ${entry.url}`);
		}
		const assetName = entry.url.slice(expectedPrefix.length);
		if (!assetName || assetName.includes("/") || assetName.includes("\\")) {
			throw new Error(`Unexpected updater asset for ${platform}: ${assetName}`);
		}
		const assetPath = path.join(path.dirname(fragment), assetName);
		if (!fs.existsSync(assetPath)) {
			throw new Error(`Missing updater asset ${assetPath} for ${platform}`);
		}
		platforms[platform] = { signature, url: entry.url };
	}
}

for (const platform of requiredPlatforms) {
	if (!platforms[platform]) {
		throw new Error(`Missing updater platform: ${platform}`);
	}
}

const orderedPlatforms = {};
for (const platform of requiredPlatforms) {
	orderedPlatforms[platform] = platforms[platform];
}

const manifest = {
	version,
	notes: process.env.RELEASE_NOTES || "",
	pub_date: new Date().toISOString(),
	platforms: orderedPlatforms,
};

fs.writeFileSync(outFile, `${JSON.stringify(manifest, null, 2)}\n`, "utf8");
console.log(
	`Wrote ${outFile} for ${version} with platforms: ${Object.keys(orderedPlatforms).join(", ")}`,
);

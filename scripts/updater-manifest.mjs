// Writes latest.json, the file the app's updater reads, from the signed
// update files of a release. Usage:
//   node scripts/updater-manifest.mjs v1.0.0 <folder with the .sig files> > latest.json
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { execFileSync } from "node:child_process";

const tag = process.argv[2];
const dir = process.argv[3] ?? "release";
const version = tag.replace(/^v/, "");
const repo = process.env.GITHUB_REPOSITORY ?? "huanfrancischinelli/domanage";
const base = `https://github.com/${repo}/releases/download/${tag}`;

const entry = (file) => ({
  signature: readFileSync(join(dir, `${file}.sig`), "utf8").trim(),
  url: `${base}/${file}`,
});
const mac = entry(`Domanage_${version}_universal.app.tar.gz`);
const manifest = {
  version,
  notes: execFileSync("node", ["scripts/release-notes.mjs", version, "--short"], { encoding: "utf8" }).trim(),
  pub_date: new Date().toISOString(),
  platforms: {
    "windows-x86_64": entry(`Domanage_${version}_x64-setup.exe`),
    "darwin-aarch64": mac,
    "darwin-x86_64": mac,
  },
};
process.stdout.write(JSON.stringify(manifest, null, 2) + "\n");

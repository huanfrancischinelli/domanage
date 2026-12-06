// Prepares a new version: bumps the version in package.json, tauri.conf.json
// and Cargo.toml, closes the "Unreleased" section of the CHANGELOG, commits
// and tags.
//
// Usage:  npm run release 0.4.0              (then: git push --follow-tags)
//         npm run release 0.4.0 -- --push
import { execSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const [version, ...flags] = process.argv.slice(2);
const fail = (msg) => {
  console.error(`✗ ${msg}`);
  process.exit(1);
};
const run = (cmd, opts = {}) => execSync(cmd, { stdio: "inherit", ...opts });

if (!/^\d+\.\d+\.\d+(-[\w.]+)?$/.test(version ?? "")) fail("give the version, e.g. npm run release 0.4.0");
const tag = `v${version}`;

if (execSync("git status --porcelain").toString().trim()) fail("there are uncommitted changes");
if (execSync("git branch --show-current").toString().trim() !== "main") fail("releases are made from main");
if (execSync(`git tag -l ${tag}`).toString().trim()) fail(`tag ${tag} already exists`);

// CHANGELOG: "## [Unreleased]" becomes "## [x.y.z] - date" and a new empty section is added.
const changelog = readFileSync("CHANGELOG.md", "utf8");
const m = changelog.match(/## \[Unreleased\]\n([\s\S]*?)(?=\n## \[|$)/);
if (!m || !m[1].trim()) fail('describe the changes under "## [Unreleased]" in CHANGELOG.md');
const today = new Date().toISOString().slice(0, 10);
writeFileSync("CHANGELOG.md", changelog.replace("## [Unreleased]\n", `## [Unreleased]\n\n## [${version}] - ${today}\n`));

const setJson = (file, fn) => {
  const data = JSON.parse(readFileSync(file, "utf8"));
  fn(data);
  writeFileSync(file, JSON.stringify(data, null, 2) + "\n");
};
setJson("package.json", (p) => (p.version = version));
setJson("package-lock.json", (p) => {
  p.version = version;
  if (p.packages?.[""]) p.packages[""].version = version;
});
setJson("src-tauri/tauri.conf.json", (c) => (c.version = version));
const cargo = readFileSync("src-tauri/Cargo.toml", "utf8");
writeFileSync("src-tauri/Cargo.toml", cargo.replace(/^version = ".*"$/m, `version = "${version}"`));
run("cargo update --workspace --offline", { cwd: "src-tauri", stdio: "ignore" });

run("git add -A");
run(`git commit -q -m "Release ${version}"`);
run(`git tag -a ${tag} -m "Release ${version}"`);
console.log(`✓ version ${version} ready (tag ${tag}).`);

if (flags.includes("--push")) {
  run("git push --follow-tags");
  console.log("✓ pushed; GitHub Actions will build the release.");
} else {
  console.log("  To publish: git push --follow-tags");
}

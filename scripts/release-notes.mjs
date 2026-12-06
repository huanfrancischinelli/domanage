// Prints one version's section of CHANGELOG.md (the GitHub release text).
// Usage: node scripts/release-notes.mjs 0.4.0
import { readFileSync } from "node:fs";

const version = process.argv[2]?.replace(/^v/, "");
const changelog = readFileSync("CHANGELOG.md", "utf8");
const escaped = version.replace(/\./g, String.raw`\.`);
const m = changelog.match(new RegExp(String.raw`## \[${escaped}\][^\n]*\n([\s\S]*?)(?=\n## \[|$)`));
if (!m) {
  console.error(`Version ${version} not found in CHANGELOG.md`);
  process.exit(1);
}
process.stdout.write(`${m[1].trim()}

---

**Downloads**
- **Installer** (recommended): \`Domanage_${version}_x64-setup.exe\`
- **Portable**: \`Domanage_${version}_x64-portable.zip\`. Unzip anywhere and run \`Domanage.exe\`; settings stay in the \`data\` folder next to it.

The app is not code-signed: if Windows SmartScreen warns you, click "More info" → "Run anyway".
`);

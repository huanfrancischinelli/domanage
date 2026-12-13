// Prints one version's section of CHANGELOG.md (the GitHub release text).
// Usage: node scripts/release-notes.mjs 0.4.0 [--short]
// --short prints only the changelog section (used for the in-app update notes).
import { readFileSync } from "node:fs";

const version = process.argv[2]?.replace(/^v/, "");
const short = process.argv.includes("--short");
const changelog = readFileSync("CHANGELOG.md", "utf8");
const escaped = version.replace(/\./g, String.raw`\.`);
const m = changelog.match(new RegExp(String.raw`## \[${escaped}\][^\n]*\n([\s\S]*?)(?=\n## \[|$)`));
if (!m) {
  console.error(`Version ${version} not found in CHANGELOG.md`);
  process.exit(1);
}
const notes = m[1].trim();
if (short) {
  process.stdout.write(`${notes}\n`);
  process.exit(0);
}
process.stdout.write(`${notes}

---

**Downloads**

Windows:
- **Installer** (recommended): \`Domanage_${version}_x64-setup.exe\`
- **Portable**: \`Domanage_${version}_x64-portable.zip\`. Unzip anywhere and run \`Domanage.exe\`; settings stay in the \`data\` folder next to it.

macOS (Apple Silicon and Intel, macOS 11 or later):
- \`Domanage_${version}_universal.dmg\`: open it and drag Domanage to Applications. On first launch, allow it in System Settings → Privacy & Security → Accessibility.

The installed app updates itself: it shows when a new version is available.
Windows builds are not code-signed: if SmartScreen warns you, click "More info" → "Run anyway".
`);

// Prepara uma versão nova: atualiza a versão nos 3 arquivos, fecha a seção
// "Não lançado" do CHANGELOG, faz o commit e cria a tag.
//
// Uso:  npm run release 0.3.0          (depois: git push --follow-tags)
//       npm run release 0.3.0 -- --push
import { execSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const [version, ...flags] = process.argv.slice(2);
const fail = (msg) => {
  console.error(`✗ ${msg}`);
  process.exit(1);
};
const run = (cmd, opts = {}) => execSync(cmd, { stdio: "inherit", ...opts });

if (!/^\d+\.\d+\.\d+(-[\w.]+)?$/.test(version ?? "")) fail("informe a versão, ex.: npm run release 0.3.0");
const tag = `v${version}`;

if (execSync("git status --porcelain").toString().trim()) fail("há mudanças não commitadas");
if (execSync(`git tag -l ${tag}`).toString().trim()) fail(`a tag ${tag} já existe`);

// CHANGELOG: "## [Não lançado]" vira "## [x.y.z] - data" e ganha uma seção nova vazia.
const changelog = readFileSync("CHANGELOG.md", "utf8");
const m = changelog.match(/## \[Não lançado\]\n([\s\S]*?)(?=\n## \[|$)/);
if (!m || !m[1].trim()) fail('escreva as mudanças em "## [Não lançado]" no CHANGELOG.md');
const today = new Date().toISOString().slice(0, 10);
writeFileSync(
  "CHANGELOG.md",
  changelog.replace("## [Não lançado]\n", `## [Não lançado]\n\n## [${version}] - ${today}\n`),
);

// Versão em package.json, tauri.conf.json e Cargo.toml.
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
run(`git commit -q -m "Versão ${version}"`);
run(`git tag -a ${tag} -m "Versão ${version}"`);
console.log(`✓ versão ${version} pronta (tag ${tag}).`);

if (flags.includes("--push")) {
  run("git push --follow-tags");
  console.log("✓ enviado; o GitHub Actions vai gerar a Release.");
} else {
  console.log("  Para publicar: git push --follow-tags");
}

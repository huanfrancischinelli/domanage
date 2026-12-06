// Imprime a seção de uma versão do CHANGELOG.md (texto da Release no GitHub).
// Uso: node scripts/release-notes.mjs 0.3.0
import { readFileSync } from "node:fs";

const version = process.argv[2]?.replace(/^v/, "");
const changelog = readFileSync("CHANGELOG.md", "utf8");
const escaped = version.replace(/\./g, String.raw`\.`);
const m = changelog.match(new RegExp(String.raw`## \[${escaped}\][^\n]*\n([\s\S]*?)(?=\n## \[|$)`));
if (!m) {
  console.error(`Versão ${version} não encontrada no CHANGELOG.md`);
  process.exit(1);
}
process.stdout.write(`${m[1].trim()}

---

**Downloads**
- **Instalador** (recomendado): \`Organizador-de-Contas_${version}_x64-setup.exe\`
- **Portátil**: \`Organizador-de-Contas_${version}_x64-portable.zip\`. Descompacte e rode o .exe; a configuração fica na pasta \`dados\` ao lado dele.

O app não é assinado: se o Windows SmartScreen avisar, clique em "Mais informações" → "Executar assim mesmo".
`);

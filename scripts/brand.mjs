// Gera a identidade visual: SVGs do ícone/logo e PNGs para o `tauri icon`
// e para as imagens do instalador. Uso: node scripts/brand.mjs
import { Resvg } from "@resvg/resvg-js";
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { execSync } from "node:child_process";

const OUT = "branding";
mkdirSync(OUT, { recursive: true });

const C = {
  bgTop: "#2f7d5a",
  bgBottom: "#0f2b20",
  gold: "#f0d68c",
  goldDeep: "#c9a24a",
  cream: "#f3ead2",
  ink: "#0f2b20",
};

const rad = (d) => (d * Math.PI) / 180;
const pt = (cx, cy, r, deg) => [cx + r * Math.cos(rad(deg)), cy + r * Math.sin(rad(deg))];
const f = (n) => n.toFixed(1);

/** Arco no sentido horário de a0 a a1 com ponta de seta no fim. */
function arrowArc(cx, cy, r, a0, a1, width, color) {
  const [x0, y0] = pt(cx, cy, r, a0);
  const [x1, y1] = pt(cx, cy, r, a1);
  const large = a1 - a0 > 180 ? 1 : 0;
  // Ponta: triângulo centrado no fim do arco, apontando na tangente horária.
  const tip = pt(cx, cy, r, a1 + 16);
  const outer = pt(cx, cy, r + width * 0.95, a1 - 2);
  const inner = pt(cx, cy, r - width * 0.95, a1 - 2);
  return `
    <path d="M${f(x0)} ${f(y0)} A${r} ${r} 0 ${large} 1 ${f(x1)} ${f(y1)}"
      fill="none" stroke="${color}" stroke-width="${width}" stroke-linecap="round"/>
    <path d="M${f(outer[0])} ${f(outer[1])} L${f(tip[0])} ${f(tip[1])} L${f(inner[0])} ${f(inner[1])} Z"
      fill="${color}" stroke="${color}" stroke-width="${width * 0.2}" stroke-linejoin="round"/>`;
}

/** Silhueta de personagem (cabeça + ombros), base em (x, y). */
function person(x, y, s, fill, ring) {
  const head = `<circle cx="${x}" cy="${y - 1.55 * s}" r="${0.62 * s}" fill="${fill}" stroke="${ring}" stroke-width="${0.16 * s}"/>`;
  const body = `<path d="M${x - 1.05 * s} ${y + 0.55 * s}
      C${x - 1.05 * s} ${y - 0.55 * s} ${x - 0.55 * s} ${y - 0.75 * s} ${x} ${y - 0.75 * s}
      C${x + 0.55 * s} ${y - 0.75 * s} ${x + 1.05 * s} ${y - 0.55 * s} ${x + 1.05 * s} ${y + 0.55 * s} Z"
      fill="${fill}" stroke="${ring}" stroke-width="${0.16 * s}" stroke-linejoin="round"/>`;
  return body + head;
}

/** Símbolo (sem fundo) num quadrado de 1024. `small` = versão para 16–32 px. */
function mark(small = false) {
  const cx = 512, cy = 512;
  if (small) {
    return `
    ${arrowArc(cx, cy, 330, 200, 318, 112, C.gold)}
    ${arrowArc(cx, cy, 330, 20, 138, 112, C.gold)}
    ${person(512, 690, 150, C.cream, C.ink)}`;
  }
  return `
    ${arrowArc(cx, cy, 322, 198, 320, 76, C.gold)}
    ${arrowArc(cx, cy, 322, 18, 140, 76, C.gold)}
    ${person(594, 584, 108, C.cream, C.ink)}
    ${person(458, 648, 122, "url(#goldFill)", C.ink)}`;
}

function defs() {
  return `<defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="${C.bgTop}"/>
      <stop offset="1" stop-color="${C.bgBottom}"/>
    </linearGradient>
    <radialGradient id="glow" cx="0.5" cy="0.42" r="0.55">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.16"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="goldFill" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#f7e3a6"/>
      <stop offset="1" stop-color="${C.goldDeep}"/>
    </linearGradient>
  </defs>`;
}

function iconSvg(small = false) {
  const border = small
    ? ""
    : `<rect x="62" y="62" width="900" height="900" rx="198" fill="none" stroke="${C.gold}" stroke-opacity="0.4" stroke-width="10"/>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  ${defs()}
  <rect x="${small ? 16 : 48}" y="${small ? 16 : 48}" width="${small ? 992 : 928}" height="${small ? 992 : 928}" rx="${small ? 200 : 210}" fill="url(#bg)"/>
  <rect x="48" y="48" width="928" height="928" rx="210" fill="url(#glow)"/>
  ${border}
  ${mark(small)}
</svg>`;
}

function render(svg, width, file) {
  const png = new Resvg(svg, { fitTo: { mode: "width", value: width } }).render().asPng();
  writeFileSync(`${OUT}/${file}`, png);
}

const icon = iconSvg();
const iconSmall = iconSvg(true);
writeFileSync(`${OUT}/icon.svg`, icon);
writeFileSync(`${OUT}/icon-small.svg`, iconSmall);
render(icon, 1024, "icon-1024.png");
for (const n of [16, 24, 32]) render(iconSmall, n, `icon-small-${n}.png`);
for (const n of [48, 64, 128, 256]) render(icon, n, `icon-${n}.png`);

// Logo para a interface (só o símbolo, fundo transparente).
writeFileSync(
  "src/assets/logo.svg",
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">${defs()}${mark()}</svg>`,
);

// ---- Ícones do app ----
// O `tauri icon` gera todos os formatos a partir da versão detalhada...
execSync("npx tauri icon branding/icon-1024.png", { stdio: "ignore" });
for (const d of ["android", "ios"]) rmSync(`src-tauri/icons/${d}`, { recursive: true, force: true });

// ...e o .ico é refeito: 16–32 px usam a versão simplificada (legível na barra
// de tarefas e na bandeja), 48 px ou mais usam a detalhada.
const icoParts = [
  ...[16, 24, 32].map((n) => [n, iconSmall]),
  ...[48, 64, 128, 256].map((n) => [n, icon]),
];
writeFileSync("src-tauri/icons/icon.ico", ico(icoParts));
copyFileSync(`${OUT}/icon-small-32.png`, "src-tauri/icons/32x32.png");
copyFileSync(`${OUT}/icon-small-32.png`, "src-tauri/icons/tray.png");

/**
 * Monta um .ico. Até 128 px as imagens vão como bitmap 32 bits (DIB), que
 * qualquer parte do Windows lê; 256 px vai como PNG, o formato padrão nesse tamanho.
 */
function ico(parts) {
  const images = parts.map(([n, svg]) => {
    const img = new Resvg(svg, { fitTo: { mode: "width", value: n } }).render();
    return n >= 256 ? img.asPng() : dib(n, img.pixels);
  });
  const header = Buffer.alloc(6 + 16 * parts.length);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(parts.length, 4);
  let offset = header.length;
  parts.forEach(([n], i) => {
    const e = 6 + 16 * i;
    header.writeUInt8(n >= 256 ? 0 : n, e);
    header.writeUInt8(n >= 256 ? 0 : n, e + 1);
    header.writeUInt16LE(1, e + 4);
    header.writeUInt16LE(32, e + 6);
    header.writeUInt32LE(images[i].length, e + 8);
    header.writeUInt32LE(offset, e + 12);
    offset += images[i].length;
  });
  return Buffer.concat([header, ...images]);
}

/** Entrada de ícone em DIB: cabeçalho, pixels BGRA de baixo para cima e máscara AND vazia. */
function dib(n, rgba) {
  const maskRow = Math.ceil(n / 32) * 4;
  const buf = Buffer.alloc(40 + n * n * 4 + maskRow * n);
  buf.writeUInt32LE(40, 0);
  buf.writeInt32LE(n, 4);
  buf.writeInt32LE(n * 2, 8); // altura dobrada: imagem + máscara
  buf.writeUInt16LE(1, 12);
  buf.writeUInt16LE(32, 14);
  buf.writeUInt32LE(n * n * 4 + maskRow * n, 20);
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      const i = (y * n + x) * 4;
      const o = 40 + ((n - 1 - y) * n + x) * 4;
      buf[o] = rgba[i + 2];
      buf[o + 1] = rgba[i + 1];
      buf[o + 2] = rgba[i];
      buf[o + 3] = rgba[i + 3];
    }
  }
  return buf;
}

// ---- Imagens do instalador (NSIS pede BMP 24 bits) ----
const FONT = "Segoe UI, Helvetica Neue, Arial, sans-serif";

/** Conteúdo do ícone sem a tag <svg> nem os <defs> (já declarados no documento de fora). */
function iconBody() {
  return iconSvg()
    .replace(/^<svg[^>]*>/, "")
    .replace(/<\/svg>$/, "")
    .replace(/<defs>[\s\S]*?<\/defs>/, "");
}

function sidebarSvg() {
  // 164x314, à esquerda nas telas de boas-vindas e conclusão.
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 164 314" width="164" height="314">
  ${defs()}
  <rect width="164" height="314" fill="url(#bg)"/>
  <rect width="164" height="314" fill="url(#glow)"/>
  <g transform="translate(22 40) scale(0.117)">${iconBody()}</g>
  <text x="82" y="200" text-anchor="middle" font-family="${FONT}" font-size="17" font-weight="700" fill="${C.cream}">Organizador</text>
  <text x="82" y="222" text-anchor="middle" font-family="${FONT}" font-size="17" font-weight="700" fill="${C.cream}">de Contas</text>
  <rect x="52" y="236" width="60" height="3" rx="1.5" fill="${C.gold}"/>
  <text x="82" y="262" text-anchor="middle" font-family="${FONT}" font-size="11" fill="${C.gold}">multi-conta · Dofus 3</text>
</svg>`;
}

function headerSvg() {
  // 150x57, no canto do cabeçalho branco das demais telas.
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 150 57" width="150" height="57">
  ${defs()}
  <rect width="150" height="57" fill="#ffffff"/>
  <g transform="translate(97 5) scale(0.0459)">${iconBody()}</g>
</svg>`;
}

/** Renderiza e grava como BMP 24 bits (compondo a transparência sobre branco). */
function bmp(svg, file) {
  const img = new Resvg(svg, { font: { loadSystemFonts: true } }).render();
  const { width: w, height: h, pixels } = img;
  const row = Math.ceil((w * 3) / 4) * 4;
  const buf = Buffer.alloc(54 + row * h);
  buf.write("BM", 0);
  buf.writeUInt32LE(buf.length, 2);
  buf.writeUInt32LE(54, 10);
  buf.writeUInt32LE(40, 14);
  buf.writeInt32LE(w, 18);
  buf.writeInt32LE(h, 22);
  buf.writeUInt16LE(1, 26);
  buf.writeUInt16LE(24, 28);
  buf.writeUInt32LE(row * h, 34);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4;
      const a = pixels[i + 3] / 255;
      const o = 54 + (h - 1 - y) * row + x * 3;
      buf[o] = Math.round(pixels[i + 2] * a + 255 * (1 - a));
      buf[o + 1] = Math.round(pixels[i + 1] * a + 255 * (1 - a));
      buf[o + 2] = Math.round(pixels[i] * a + 255 * (1 - a));
    }
  }
  writeFileSync(file, buf);
  // Prévia em PNG, para conferir sem abrir o instalador.
  const name = file.split("/").pop().replace(/\.bmp$/, ".png");
  writeFileSync(`${OUT}/installer-${name}`, img.asPng());
}

mkdirSync("src-tauri/installer", { recursive: true });
bmp(sidebarSvg(), "src-tauri/installer/sidebar.bmp");
bmp(headerSvg(), "src-tauri/installer/header.bmp");
console.log("ok");

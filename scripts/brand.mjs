// Generates the visual identity: icon/logo SVGs, the PNG/ICO/ICNS app icons,
// the tray icon and the NSIS installer images. Usage: npm run brand
import { Resvg } from "@resvg/resvg-js";
import { copyFileSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { execSync } from "node:child_process";

const OUT = "branding";
mkdirSync(OUT, { recursive: true });

const C = {
  bgTop: "#1d3b30",
  bgBottom: "#0a1712",
  gold: "#f0d68c",
  goldDeep: "#b8913e",
  cream: "#f3ead2",
  gemDark: "#06402a",
  gemMid: "#14935a",
  gemLight: "#7cf0b4",
  ink: "#04140d",
};

const f = (n) => n.toFixed(1);
const lerp = (a, b, t) => a + (b - a) * t;
const hex = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const mix = (a, b, t) => {
  const [x, y] = [hex(a), hex(b)];
  return `rgb(${x.map((v, i) => Math.round(lerp(v, y[i], t))).join(",")})`;
};

// ---- Faceted egg ("gem egg"): original shape, not based on any in-game art ----

/** Point on an egg outline: narrower at the top, rounder at the bottom. */
function eggPoint(cx, cy, w, h, deg, scale = 1) {
  const a = (deg * Math.PI) / 180; // 0° = top, clockwise
  const width = w * (1 - 0.14 * Math.cos(a)); // narrow top
  const yStretch = Math.cos(a) > 0 ? h * 1.06 : h * 0.94;
  return [cx + width * Math.sin(a) * scale, cy - yStretch * Math.cos(a) * scale];
}

function eggPath(cx, cy, w, h, scale = 1, steps = 96) {
  const pts = [];
  for (let i = 0; i < steps; i++) pts.push(eggPoint(cx, cy, w, h, (360 * i) / steps, scale));
  return `M${pts.map(([x, y]) => `${f(x)} ${f(y)}`).join(" L")} Z`;
}

/**
 * Gem egg: three rings of vertices (outline, middle, table) joined into
 * triangular facets, each shaded by its direction relative to a light
 * coming from the top left.
 */
function gemEgg(cx, cy, w, h, { facets = 10, detail = true } = {}) {
  const rings = detail ? [1, 0.66, 0.3] : [1, 0.48];
  const tableShift = [-0.06 * w, -0.1 * h]; // table pulled to the top left
  const ring = (r, k) => {
    const offset = (k % 2) * (180 / facets);
    return Array.from({ length: facets }, (_, i) => {
      const [x, y] = eggPoint(cx, cy, w, h, (360 * i) / facets + offset, r);
      const t = 1 - r; // inner rings get closer to the table centre
      return [x + tableShift[0] * t * 1.6, y + tableShift[1] * t * 1.6];
    });
  };
  const rs = rings.map((r, k) => ring(r, k));
  const light = [-0.55, -0.83]; // from the top left
  const shade = (pts, base) => {
    const mx = pts.reduce((s, p) => s + p[0], 0) / pts.length - cx;
    const my = pts.reduce((s, p) => s + p[1], 0) / pts.length - cy;
    const len = Math.hypot(mx, my) || 1;
    const d = (mx / len) * light[0] + (my / len) * light[1]; // -1..1
    const t = Math.min(1, Math.max(0, 0.5 + 0.5 * d + base));
    return t < 0.5 ? mix(C.gemDark, C.gemMid, t * 2) : mix(C.gemMid, C.gemLight, (t - 0.5) * 2);
  };
  const polys = [];
  for (let k = 0; k < rs.length - 1; k++) {
    const [outer, inner] = [rs[k], rs[k + 1]];
    for (let i = 0; i < facets; i++) {
      const j = (i + 1) % facets;
      polys.push([[outer[i], outer[j], inner[i]], k * 0.08]);
      polys.push([[outer[j], inner[j], inner[i]], k * 0.08 + 0.06]);
    }
  }
  const table = rs[rs.length - 1];
  const id = `egg${Math.round(cx)}${Math.round(cy)}`;
  const strokeW = w * (detail ? 0.012 : 0.03);
  return `
    <clipPath id="${id}"><path d="${eggPath(cx, cy, w, h)}"/></clipPath>
    <g clip-path="url(#${id})">
      <path d="${eggPath(cx, cy, w, h)}" fill="${C.gemMid}"/>
      ${polys
        .map(([p, base]) => `<path d="M${p.map(([x, y]) => `${f(x)} ${f(y)}`).join(" L")} Z" fill="${shade(p, base)}" stroke="${C.ink}" stroke-opacity="0.35" stroke-width="${f(strokeW)}" stroke-linejoin="round"/>`)
        .join("")}
      <path d="M${table.map(([x, y]) => `${f(x)} ${f(y)}`).join(" L")} Z" fill="${mix(C.gemMid, C.gemLight, 0.75)}" stroke="${C.ink}" stroke-opacity="0.3" stroke-width="${f(strokeW)}"/>
      <ellipse cx="${f(cx - w * 0.32)}" cy="${f(cy - h * 0.42)}" rx="${f(w * 0.16)}" ry="${f(h * 0.26)}" fill="#ffffff" opacity="0.28" transform="rotate(-24 ${f(cx - w * 0.32)} ${f(cy - h * 0.42)})"/>
    </g>
    <path d="${eggPath(cx, cy, w, h)}" fill="none" stroke="${C.gold}" stroke-width="${f(w * (detail ? 0.05 : 0.09))}"/>`;
}

/** Four-pointed sparkle. */
function sparkle(x, y, r, color = "#ffffff") {
  const k = r * 0.22;
  return `<path d="M${x} ${y - r} Q${x + k} ${y - k} ${x + r} ${y} Q${x + k} ${y + k} ${x} ${y + r} Q${x - k} ${y + k} ${x - r} ${y} Q${x - k} ${y - k} ${x} ${y - r} Z" fill="${color}"/>`;
}

/** Gold orbit with an arrow head: the "switch" around the egg. */
function orbit(cx, cy, rx, ry, width, tilt) {
  // Back half (behind the egg) is drawn first, front half after the egg.
  const at = (deg) => {
    const a = (deg * Math.PI) / 180;
    return [cx + rx * Math.cos(a), cy + ry * Math.sin(a)];
  };
  const endDeg = 128;
  const [ex, ey] = at(endDeg);
  // Travel direction at the end of the arc (increasing angle) and its normal.
  const a = (endDeg * Math.PI) / 180;
  let [dx, dy] = [-rx * Math.sin(a), ry * Math.cos(a)];
  const len = Math.hypot(dx, dy);
  [dx, dy] = [dx / len, dy / len];
  const [nx, ny] = [-dy, dx];
  const tip = [ex + dx * width * 1.9, ey + dy * width * 1.9];
  const b1 = [ex + nx * width * 1.25, ey + ny * width * 1.25];
  const b2 = [ex - nx * width * 1.25, ey - ny * width * 1.25];
  const g = (body) => `<g transform="rotate(${tilt} ${cx} ${cy})">${body}</g>`;
  const back = g(`<path d="M${cx - rx} ${cy} A${rx} ${ry} 0 0 1 ${cx + rx} ${cy}" fill="none" stroke="${C.goldDeep}" stroke-width="${width}" stroke-linecap="round"/>`);
  const front = g(`<path d="M${cx + rx} ${cy} A${rx} ${ry} 0 0 1 ${f(ex)} ${f(ey)}" fill="none" stroke="${C.gold}" stroke-width="${width}" stroke-linecap="round"/>
    <path d="M${f(b1[0])} ${f(b1[1])} L${f(tip[0])} ${f(tip[1])} L${f(b2[0])} ${f(b2[1])} Z" fill="${C.gold}" stroke="${C.gold}" stroke-width="${f(width * 0.35)}" stroke-linejoin="round"/>`);
  return { back, front };
}

/** Symbol without background, 1024×1024. `small` = simplified for 16–32 px. */
function mark(small = false) {
  if (small) return gemEgg(512, 530, 330, 430, { facets: 6, detail: false });
  const o = orbit(512, 600, 420, 118, 34, -10);
  return `${o.back}${gemEgg(512, 500, 270, 360)}${o.front}${sparkle(712, 236, 46)}`;
}

function defs() {
  return `<defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="${C.bgTop}"/>
      <stop offset="1" stop-color="${C.bgBottom}"/>
    </linearGradient>
    <radialGradient id="glow" cx="0.5" cy="0.45" r="0.5">
      <stop offset="0" stop-color="${C.gemMid}" stop-opacity="0.45"/>
      <stop offset="1" stop-color="${C.gemMid}" stop-opacity="0"/>
    </radialGradient>
  </defs>`;
}

function iconSvg(small = false) {
  const inset = small ? 16 : 48;
  const size = 1024 - inset * 2;
  const border = small
    ? ""
    : `<rect x="62" y="62" width="900" height="900" rx="198" fill="none" stroke="${C.gold}" stroke-opacity="0.35" stroke-width="10"/>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  ${defs()}
  <rect x="${inset}" y="${inset}" width="${size}" height="${size}" rx="${small ? 200 : 210}" fill="url(#bg)"/>
  <rect x="${inset}" y="${inset}" width="${size}" height="${size}" rx="${small ? 200 : 210}" fill="url(#glow)"/>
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

if (process.argv.includes("--preview")) {
  console.log("preview only");
  process.exit(0);
}

// In-app logo (symbol only, transparent background).
writeFileSync("src/assets/logo.svg", `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">${defs()}${mark()}</svg>`);

// ---- App icons ----
// `tauri icon` generates every format from the detailed version...
execSync("npx tauri icon branding/icon-1024.png", { stdio: "ignore" });
for (const d of ["android", "ios"]) rmSync(`src-tauri/icons/${d}`, { recursive: true, force: true });

// ...then the .ico is rebuilt: 16–32 px use the simplified version (readable in
// the taskbar and tray), 48 px and up use the detailed one.
const icoParts = [...[16, 24, 32].map((n) => [n, iconSmall]), ...[48, 64, 128, 256].map((n) => [n, icon])];
writeFileSync("src-tauri/icons/icon.ico", ico(icoParts));
copyFileSync(`${OUT}/icon-small-32.png`, "src-tauri/icons/32x32.png");
copyFileSync(`${OUT}/icon-small-32.png`, "src-tauri/icons/tray.png");

/**
 * Builds an .ico. Up to 128 px images are stored as 32-bit bitmaps (DIB), which
 * every part of Windows can read; 256 px is stored as PNG, the usual format there.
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

/** Icon entry as DIB: header, bottom-up BGRA pixels and an empty AND mask. */
function dib(n, rgba) {
  const maskRow = Math.ceil(n / 32) * 4;
  const buf = Buffer.alloc(40 + n * n * 4 + maskRow * n);
  buf.writeUInt32LE(40, 0);
  buf.writeInt32LE(n, 4);
  buf.writeInt32LE(n * 2, 8); // doubled height: image + mask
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

// ---- Installer images (NSIS wants 24-bit BMP) ----
const FONT = "Segoe UI, Helvetica Neue, Arial, sans-serif";

/** Icon content without the <svg> tag or <defs> (declared by the outer document). */
function iconBody() {
  return iconSvg()
    .replace(/^<svg[^>]*>/, "")
    .replace(/<\/svg>$/, "")
    .replace(/<defs>[\s\S]*?<\/defs>/, "");
}

function sidebarSvg() {
  // 164×314, on the left of the welcome and finish pages.
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 164 314" width="164" height="314">
  ${defs()}
  <rect width="164" height="314" fill="url(#bg)"/>
  <rect width="164" height="314" fill="url(#glow)"/>
  <g transform="translate(22 46) scale(0.117)">${iconBody()}</g>
  <text x="82" y="214" text-anchor="middle" font-family="${FONT}" font-size="24" font-weight="700" fill="${C.cream}">Domanage</text>
  <rect x="52" y="230" width="60" height="3" rx="1.5" fill="${C.gold}"/>
  <text x="82" y="256" text-anchor="middle" font-family="${FONT}" font-size="11" fill="${C.gold}">multi-account organizer</text>
</svg>`;
}

function headerSvg() {
  // 150×57, in the corner of the white header on the other pages.
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 150 57" width="150" height="57">
  ${defs()}
  <rect width="150" height="57" fill="#ffffff"/>
  <g transform="translate(97 5) scale(0.0459)">${iconBody()}</g>
</svg>`;
}

/** Renders and writes a 24-bit BMP (alpha composited over white). */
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
  // PNG preview, to check without opening the installer.
  const name = file.split("/").pop().replace(/\.bmp$/, ".png");
  writeFileSync(`${OUT}/installer-${name}`, img.asPng());
}

mkdirSync("src-tauri/installer", { recursive: true });
bmp(sidebarSvg(), "src-tauri/installer/sidebar.bmp");
bmp(headerSvg(), "src-tauri/installer/header.bmp");
console.log("ok");

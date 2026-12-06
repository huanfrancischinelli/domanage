import { en, type MessageKey, type Messages } from "../locales/en";
import { fr } from "../locales/fr";
import { es } from "../locales/es";
import { pt } from "../locales/pt";
import { de } from "../locales/de";
import { it } from "../locales/it";

/** Languages available in Dofus, with the flags of their main countries. */
export const LOCALES = [
  { code: "fr", name: "Français", flags: ["fr"] },
  { code: "en", name: "English", flags: ["gb", "us"] },
  { code: "es", name: "Español", flags: ["es", "mx"] },
  { code: "pt", name: "Português", flags: ["br", "pt"] },
  { code: "de", name: "Deutsch", flags: ["de"] },
  { code: "it", name: "Italiano", flags: ["it"] },
] as const;

export type Locale = (typeof LOCALES)[number]["code"];
export type FlagCode = (typeof LOCALES)[number]["flags"][number];

const MESSAGES: Record<Locale, Messages> = { fr, en, es, pt, de, it };

let current = $state<Locale>("en");

export function locale(): Locale {
  return current;
}

export function setLocale(l: Locale) {
  current = l;
  document.documentElement.lang = l;
}

/** "auto" → system language (if supported), otherwise English. */
export function resolveLocale(preference: string): Locale {
  const known = (c: string): c is Locale => Object.hasOwn(MESSAGES, c);
  if (known(preference)) return preference;
  for (const tag of navigator.languages ?? [navigator.language]) {
    const base = tag.slice(0, 2).toLowerCase();
    if (known(base)) return base;
  }
  return "en";
}

/** Translates a key, filling `{placeholders}` from `params`. Reactive in templates. */
export function t(key: MessageKey, params: Record<string, string | number> = {}): string {
  const text = MESSAGES[current][key] ?? en[key];
  return text.replace(/\{(\w+)\}/g, (m, name) => (name in params ? String(params[name]) : m));
}

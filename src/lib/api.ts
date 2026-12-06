import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type SortMode = "manual" | "initiative" | "combat";
export type HotkeyScope = "dofusFocused" | "always";

export interface Config {
  order: string[];
  initiative: Record<string, number>;
  sortMode: SortMode;
  slotHotkeys: string[];
  nextHotkey: string;
  prevHotkey: string;
  hotkeyScope: HotkeyScope;
  autoFocusTurn: boolean;
  processNames: string[];
  showOverlay: boolean;
  overlayVertical: boolean;
  overlayOpacity: number;
  overlayPosition: [number, number] | null;
  launchAtLogin: boolean;
}

export interface Account {
  id: number;
  key: string;
  character: string | null;
  class: string | null;
  title: string;
  slot: number;
  hotkey: string | null;
  initiative: number | null;
  focused: boolean;
  turn: boolean;
}

export interface Snapshot {
  accounts: Account[];
  config: Config;
  capabilities: { os: string; turnDetection: boolean; portable: boolean; configPath: string };
  hotkeys: { paused: boolean; errors: string[] };
}

export type Settings = Pick<
  Config,
  | "slotHotkeys"
  | "nextHotkey"
  | "prevHotkey"
  | "hotkeyScope"
  | "autoFocusTurn"
  | "processNames"
  | "showOverlay"
  | "overlayVertical"
  | "overlayOpacity"
  | "launchAtLogin"
>;

export const api = {
  snapshot: () => invoke<Snapshot>("get_snapshot"),
  focus: (id: number) => invoke<boolean>("focus_account", { id }),
  setOrder: (keys: string[]) => invoke<void>("set_order", { keys }),
  setInitiative: (key: string, value: number | null) => invoke<void>("set_initiative", { key, value }),
  setSortMode: (mode: SortMode) => invoke<void>("set_sort_mode", { mode }),
  updateSettings: (settings: Settings) => invoke<void>("update_settings", { settings }),
  setHotkeysPaused: (paused: boolean) => invoke<void>("set_hotkeys_paused", { paused }),
  setOverlayVisible: (visible: boolean) => invoke<void>("set_overlay_visible", { visible }),
  resetOverlayPosition: () => invoke<void>("reset_overlay_position"),
  suspendHotkeys: (suspend: boolean) => invoke<void>("suspend_hotkeys", { suspend }),
  onSnapshot: (cb: (s: Snapshot) => void): Promise<UnlistenFn> =>
    listen<Snapshot>("snapshot", (e) => cb(e.payload)),
};

/** "KeyA" -> "A", "Digit1" -> "1", "Control+F1" -> "Ctrl + F1" */
export function prettyHotkey(h: string | null | undefined): string {
  if (!h) return "—";
  return h
    .split("+")
    .map((p) =>
      p
        .replace(/^Key([A-Z])$/, "$1")
        .replace(/^Digit(\d)$/, "$1")
        .replace(/^Numpad(\d)$/, "Num $1")
        .replace(/^Control$/, "Ctrl")
        .replace(/^Super$/, "Cmd"),
    )
    .join(" + ");
}

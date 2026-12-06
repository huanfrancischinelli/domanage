<script lang="ts">
  import { api, prettyHotkey } from "./api";

  let { value = $bindable(""), label = "" }: { value: string; label?: string } = $props();
  let capturing = $state(false);

  const MODIFIERS = ["Shift", "Control", "Alt", "Meta"];

  function start() {
    capturing = true;
    api.suspendHotkeys(true);
  }

  function stop() {
    if (!capturing) return;
    capturing = false;
    api.suspendHotkeys(false);
  }

  function onKeydown(e: KeyboardEvent) {
    if (!capturing) return;
    e.preventDefault();
    e.stopPropagation();
    if (MODIFIERS.includes(e.key)) return;
    if (e.code === "Escape") return stop();
    if (e.code === "Backspace" || e.code === "Delete") {
      value = "";
      return stop();
    }
    const mods: string[] = [];
    if (e.ctrlKey) mods.push("Control");
    if (e.altKey) mods.push("Alt");
    if (e.shiftKey) mods.push("Shift");
    if (e.metaKey) mods.push("Super");
    value = [...mods, e.code].join("+");
    stop();
  }
</script>

<button
  type="button"
  class="hotkey"
  class:capturing
  aria-label={label ? `Atalho: ${label}` : "Atalho"}
  title="Clique e pressione a tecla. Backspace limpa, Esc cancela."
  onclick={start}
  onblur={stop}
  onkeydown={onKeydown}
>
  {capturing ? "pressione…" : prettyHotkey(value)}
</button>

<style>
  .hotkey {
    min-width: 92px;
    padding: 5px 10px;
    font: inherit;
    font-family: var(--mono);
    font-size: 12px;
    color: var(--text);
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 6px;
    cursor: pointer;
  }
  .hotkey:hover {
    border-color: var(--accent);
  }
  .capturing {
    border-color: var(--gold);
    color: var(--gold);
  }
</style>

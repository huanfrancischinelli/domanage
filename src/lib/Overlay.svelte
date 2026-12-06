<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
  import { api, prettyHotkey, type Snapshot } from "./api";
  import { resolveLocale, setLocale, t } from "./i18n.svelte";

  let snap = $state<Snapshot | null>(null);
  let bar: HTMLDivElement | undefined = $state();

  onMount(() => {
    api.snapshot().then((s) => (snap = s));
    const un = api.onSnapshot((s) => (snap = s));

    // The window follows the size of its content.
    const win = getCurrentWindow();
    const ro = new ResizeObserver(() => {
      if (!bar) return;
      const r = bar.getBoundingClientRect();
      win.setSize(new LogicalSize(Math.ceil(r.width), Math.ceil(r.height)));
    });
    if (bar) ro.observe(bar);
    return () => {
      ro.disconnect();
      un.then((f) => f());
    };
  });

  // Follows the language chosen in the main window.
  $effect(() => {
    if (snap) setLocale(resolveLocale(snap.config.language));
  });

  let vertical = $derived(snap?.config.overlayVertical ?? false);
  let opacity = $derived(snap?.config.overlayOpacity ?? 0.92);
</script>

<div class="bar" class:vertical bind:this={bar} style:opacity>
  <div class="grip" data-tauri-drag-region title={t("overlay.drag")}>
    <span data-tauri-drag-region>⋮⋮</span>
  </div>
  {#each snap?.accounts ?? [] as a (a.id)}
    <button
      type="button"
      class:focused={a.focused}
      class:turn={a.turn}
      title={a.turn ? t("overlay.turnOf", { name: a.character ?? a.title }) : (a.character ?? a.title)}
      onclick={() => api.focus(a.id)}
    >
      <kbd>{prettyHotkey(a.hotkey)}</kbd>
      <span class="name">{a.character ?? "…"}</span>
    </button>
  {/each}
</div>

<style>
  .bar {
    display: inline-flex;
    align-items: stretch;
    gap: 4px;
    width: max-content;
    padding: 4px;
    background: rgb(18 24 21 / 0.94);
    border: 1px solid var(--border);
    border-radius: 10px;
  }
  .vertical {
    flex-direction: column;
  }
  .grip {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0 4px;
    color: var(--muted);
    letter-spacing: -3px;
    cursor: grab;
  }
  .vertical .grip {
    padding: 2px 0 0;
  }
  button {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px 4px 4px;
    font: inherit;
    font-size: 12px;
    color: var(--text);
    background: var(--surface);
    border: 1px solid transparent;
    border-radius: 7px;
    cursor: pointer;
  }
  button:hover {
    border-color: var(--border);
  }
  button.focused {
    background: var(--accent-soft);
    border-color: var(--accent);
  }
  button.turn {
    border-color: var(--gold);
    animation: turn-pulse 1.4s ease-in-out infinite;
  }
  kbd {
    min-width: 24px;
    padding: 2px 4px;
    font-family: var(--mono);
    font-size: 11px;
    text-align: center;
    color: var(--gold);
    background: var(--surface-2);
    border-radius: 4px;
  }
  .name {
    max-width: 110px;
    overflow: hidden;
    font-weight: 600;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>

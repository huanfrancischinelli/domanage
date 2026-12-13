<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorMessage, prettyHotkey, type Account, type Snapshot, type SortMode } from "./lib/api";
  import { resolveLocale, setLocale, t } from "./lib/i18n.svelte";
  import Settings from "./lib/Settings.svelte";
  import logo from "./assets/logo.svg";

  let snap = $state<Snapshot | null>(null);
  let showSettings = $state(false);
  let updating = $state(false);
  let updateError = $state("");

  async function installUpdate() {
    updating = true;
    updateError = "";
    try {
      await api.installUpdate(); // restarts the app on success
    } catch (e) {
      updateError = errorMessage(e);
      updating = false;
    }
  }
  let dragKey = $state<string | null>(null);
  let overKey = $state<string | null>(null);

  onMount(() => {
    api.snapshot().then((s) => (snap = s));
    const un = api.onSnapshot((s) => (snap = s));
    return () => {
      un.then((f) => f());
    };
  });

  const MODES = ["manual", "initiative", "combat"] as const;

  // Applies the language and tells the backend which one is shown (tray menu).
  let sentLocale = "";
  $effect(() => {
    const pref = snap?.config.language;
    if (!pref) return;
    const resolved = resolveLocale(pref);
    setLocale(resolved);
    if (resolved !== sentLocale) {
      sentLocale = resolved;
      api.setLanguage(pref, resolved);
    }
  });

  let mode = $derived(snap?.config.sortMode ?? "manual");
  let canDrag = $derived(mode !== "initiative");

  function modeHint(m: SortMode, turnDetection: boolean): string {
    if (m === "manual") return t("sort.hint.manual");
    if (m === "initiative") return t("sort.hint.initiative");
    return turnDetection ? t("sort.hint.combat") : t("sort.hint.combatUnavailable");
  }

  function drop(target: Account) {
    if (!snap || !dragKey || dragKey === target.key) return;
    const keys = snap.accounts.map((a) => a.key);
    const from = keys.indexOf(dragKey);
    keys.splice(from, 1);
    keys.splice(keys.indexOf(target.key) + (from <= keys.indexOf(target.key) ? 1 : 0), 0, dragKey);
    api.setOrder(keys);
  }

  function setInitiative(a: Account, raw: string) {
    const n = parseInt(raw, 10);
    api.setInitiative(a.key, Number.isFinite(n) && n >= 0 ? n : null);
  }
</script>

<main>
  <header>
    <div class="brand">
      <img src={logo} alt="" width="26" height="26" />
      <h1>{t("app.title")}</h1>
    </div>
    <button
      type="button"
      class="ghost icon"
      aria-label={t("app.settings")}
      title={t("app.settings")}
      aria-pressed={showSettings}
      onclick={() => (showSettings = !showSettings)}
    >
      ⚙
    </button>
  </header>

  {#if !snap}
    <p class="muted">{t("app.loading")}</p>
  {:else if showSettings}
    <Settings
      config={snap.config}
      turnDetection={snap.capabilities.turnDetection}
      portable={snap.capabilities.portable}
      configPath={snap.capabilities.configPath}
      version={snap.capabilities.version}
      onclose={() => (showSettings = false)}
    />
  {:else}
    {#if snap.update}
      <div class="update" role="status">
        <p>{t("update.available", { version: snap.update.version })}</p>
        {#if snap.capabilities.portable}
          <button type="button" onclick={() => api.openReleasesPage()}>{t("update.download")}</button>
        {:else}
          <button type="button" class="primary" onclick={installUpdate} disabled={updating}>
            {updating ? t("update.installing") : t("update.install")}
          </button>
        {/if}
        {#if updateError}<p class="error" role="alert">{updateError}</p>{/if}
      </div>
    {/if}
    {#if !snap.capabilities.accessibility}
      <div class="permission" role="alert">
        <p><strong>{t("permission.title")}</strong></p>
        <p>{t("permission.body")}</p>
        <button type="button" onclick={() => api.openAccessibilitySettings()}>{t("permission.open")}</button>
      </div>
    {/if}
    <div class="modes" role="radiogroup" aria-label={t("sort.label")}>
      {#each MODES as m}
        <button
          type="button"
          role="radio"
          aria-checked={mode === m}
          class:active={mode === m}
          onclick={() => api.setSortMode(m)}
        >
          {t(`sort.${m}`)}
        </button>
      {/each}
    </div>
    <p class="hint">{modeHint(mode, snap.capabilities.turnDetection)}</p>

    {#if snap.accounts.length === 0}
      <div class="empty">
        <p><strong>{t("empty.title")}</strong></p>
        <p class="muted">{t("empty.body", { names: snap.config.processNames.join(", ") })}</p>
      </div>
    {:else}
      <ul class="list">
        {#each snap.accounts as a (a.id)}
          <li
            class:focused={a.focused}
            class:turn={a.turn}
            class:over={overKey === a.key && dragKey !== a.key}
            class:dragging={dragKey === a.key}
            draggable={canDrag}
            ondragstart={() => (dragKey = a.key)}
            ondragend={() => ((dragKey = null), (overKey = null))}
            ondragover={(e) => {
              if (!canDrag) return;
              e.preventDefault();
              overKey = a.key;
            }}
            ondrop={(e) => {
              e.preventDefault();
              drop(a);
              dragKey = overKey = null;
            }}
          >
            {#if canDrag}<span class="grip" aria-hidden="true">⋮⋮</span>{/if}
            <button type="button" class="slot" title={t("account.focus")} onclick={() => api.focus(a.id)}>
              <kbd>{prettyHotkey(a.hotkey)}</kbd>
              <span class="who">
                <span class="name">
                  {a.character ?? t("account.connecting")}
                  {#if a.turn}<span class="badge">{t("account.turnBadge")}</span>{/if}
                </span>
                <span class="class">{a.class ?? (a.character ? "" : a.title)}</span>
              </span>
            </button>
            {#if a.character}
              <label class="ini" title={t("account.initiative")}>
                <span aria-hidden="true">⚡</span>
                <input
                  type="number"
                  min="0"
                  placeholder="—"
                  aria-label={t("account.initiativeOf", { name: a.character })}
                  value={a.initiative ?? ""}
                  onchange={(e) => setInitiative(a, e.currentTarget.value)}
                />
              </label>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}

    {#if snap.hotkeys.errors.length > 0 && !snap.hotkeys.paused}
      <p class="warn" role="alert">
        {t("hotkeys.conflict", { keys: snap.hotkeys.errors.map(prettyHotkey).join(", ") })}
      </p>
    {/if}

    <footer>
      <div class="status" class:paused={snap.hotkeys.paused}>
        <span class="dot" aria-hidden="true"></span>
        <span>
          {#if snap.hotkeys.paused}
            {t("hotkeys.paused")}
          {:else if snap.config.hotkeyScope === "always"}
            {t("hotkeys.activeExclusive")}
          {:else}
            {t("hotkeys.activeFocused")}
          {/if}
        </span>
        <button
          type="button"
          class="ghost small"
          onclick={() => api.setHotkeysPaused(!snap!.hotkeys.paused)}
        >
          {snap.hotkeys.paused ? t("hotkeys.resume") : t("hotkeys.pause")}
        </button>
      </div>
      <div class="links">
        <button type="button" class="link" onclick={() => api.setOverlayVisible(!snap!.config.showOverlay)}>
          {snap.config.showOverlay ? t("overlay.hide") : t("overlay.show")}
        </button>
        <span class="muted">{t("app.trayHint")}</span>
      </div>
    </footer>
  {/if}
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px 16px;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  h1 {
    margin: 0;
    font-size: 18px;
    font-weight: 600;
  }
  .icon {
    font-size: 16px;
    padding: 4px 9px;
  }
  .modes {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    padding: 3px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  .modes button {
    padding: 6px 0;
    font: inherit;
    color: var(--muted);
    background: none;
    border: 0;
    border-radius: 6px;
    cursor: pointer;
  }
  .modes button.active {
    color: var(--text);
    background: var(--accent-soft);
  }
  .hint {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  li.focused {
    border-color: var(--accent);
    box-shadow: inset 3px 0 0 var(--accent);
  }
  li.turn {
    border-color: var(--gold);
    animation: turn-pulse 1.4s ease-in-out infinite;
  }
  .badge {
    margin-left: 6px;
    padding: 1px 6px;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: #1d1704;
    background: var(--gold);
    border-radius: 999px;
    vertical-align: 2px;
  }
  li.over {
    border-color: var(--gold);
  }
  li.dragging {
    opacity: 0.4;
  }
  .grip {
    color: var(--muted);
    cursor: grab;
    letter-spacing: -3px;
  }
  .slot {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 10px;
    min-width: 0;
    padding: 2px;
    font: inherit;
    color: inherit;
    text-align: left;
    background: none;
    border: 0;
    cursor: pointer;
  }
  kbd {
    min-width: 34px;
    padding: 3px 6px;
    font-family: var(--mono);
    font-size: 12px;
    text-align: center;
    color: var(--gold);
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 5px;
  }
  .who {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .name {
    font-weight: 600;
  }
  .class {
    overflow: hidden;
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .ini {
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--muted);
  }
  .ini input {
    width: 64px;
    padding: 4px 6px;
    font: inherit;
    color: var(--text);
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 5px;
  }
  .empty {
    padding: 18px;
    text-align: center;
    background: var(--surface);
    border: 1px dashed var(--border);
    border-radius: 8px;
  }
  .empty p {
    margin: 4px 0;
  }
  .permission {
    padding: 12px 14px;
    margin-bottom: 12px;
    background: var(--surface);
    border: 1px solid var(--gold);
    border-radius: 8px;
    font-size: 13px;
  }
  .permission p {
    margin: 0 0 8px;
  }
  .update {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 10px 14px;
    margin-bottom: 12px;
    background: var(--surface);
    border: 1px solid var(--accent);
    border-radius: 8px;
    font-size: 13px;
  }
  .update p {
    margin: 0;
  }
  footer {
    margin-top: 4px;
    font-size: 12px;
  }
  .links {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-top: 8px;
  }
  .link {
    padding: 0;
    font: inherit;
    color: var(--accent);
    background: none;
    border: 0;
    cursor: pointer;
  }
  .link:hover {
    text-decoration: underline;
  }
  .status {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  .status > span:nth-child(2) {
    flex: 1;
  }
  .dot {
    width: 8px;
    height: 8px;
    flex: none;
    background: var(--accent);
    border-radius: 50%;
  }
  .status.paused .dot {
    background: var(--gold);
  }
  .small {
    padding: 3px 10px;
    font-size: 12px;
  }
  .warn {
    margin: 0;
    padding: 8px 10px;
    font-size: 12px;
    color: #ffe3b0;
    background: #4a3a1a;
    border-radius: 6px;
  }
</style>

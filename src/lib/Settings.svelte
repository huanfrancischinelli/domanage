<script lang="ts">
  import { untrack } from "svelte";
  import { api, errorMessage, type Config, type Settings } from "./api";
  import { t } from "./i18n.svelte";
  import HotkeyInput from "./HotkeyInput.svelte";
  import LanguagePicker from "./LanguagePicker.svelte";

  let {
    config,
    turnDetection,
    portable,
    configPath,
    version,
    onclose,
  }: {
    config: Config;
    turnDetection: boolean;
    portable: boolean;
    configPath: string;
    version: string;
    onclose: () => void;
  } = $props();

  // Editable local copy; only sent to the backend on save.
  const initial: Settings = untrack(() => ({
    slotHotkeys: Array.from({ length: 8 }, (_, i) => config.slotHotkeys[i] ?? ""),
    nextHotkey: config.nextHotkey,
    prevHotkey: config.prevHotkey,
    hotkeyScope: config.hotkeyScope,
    autoFocusTurn: config.autoFocusTurn,
    processNames: [...config.processNames],
    showOverlay: config.showOverlay,
    overlayVertical: config.overlayVertical,
    overlayOpacity: config.overlayOpacity,
    launchAtLogin: config.launchAtLogin,
    checkUpdates: config.checkUpdates,
  }));
  let checking = $state(false);
  let checkResult = $state("");

  async function checkNow() {
    checking = true;
    checkResult = "";
    try {
      const found = await api.checkUpdate();
      checkResult = found ? t("update.available", { version: found.version }) : t("settings.upToDate", { version });
    } catch (e) {
      checkResult = errorMessage(e);
    } finally {
      checking = false;
    }
  }
  let form = $state(initial);
  let processText = $state(initial.processNames.join(", "));
  let error = $state("");
  let saving = $state(false);

  async function save() {
    error = "";
    saving = true;
    try {
      await api.updateSettings({
        ...form,
        processNames: processText.split(",").map((s) => s.trim()).filter(Boolean),
      });
      onclose();
    } catch (e) {
      error = errorMessage(e);
    } finally {
      saving = false;
    }
  }
</script>

<section class="settings">
  <!-- The language applies right away (it is not part of "Save"). -->
  <h2>{t("settings.language")}</h2>
  <LanguagePicker value={config.language} onchange={(l) => api.setLanguage(l, l)} />

  <h2>{t("settings.slotHotkeys")}</h2>
  <div class="grid">
    {#each form.slotHotkeys as _, i}
      <label>
        <span>{t("settings.account", { n: i + 1 })}</span>
        <HotkeyInput bind:value={form.slotHotkeys[i]} label={t("settings.account", { n: i + 1 })} />
      </label>
    {/each}
  </div>

  <h2>{t("settings.navigation")}</h2>
  <div class="grid">
    <label>
      <span>{t("settings.next")}</span>
      <HotkeyInput bind:value={form.nextHotkey} label={t("settings.next")} />
    </label>
    <label>
      <span>{t("settings.prev")}</span>
      <HotkeyInput bind:value={form.prevHotkey} label={t("settings.prev")} />
    </label>
  </div>

  <h2>{t("settings.scope")}</h2>
  <label class="radio">
    <input type="radio" bind:group={form.hotkeyScope} value="always" />
    <span>
      {t("settings.scopeAlways")} <em>{t("settings.recommended")}</em><br />
      <em>{t("settings.scopeAlwaysHint")}</em>
    </span>
  </label>
  <label class="radio">
    <input type="radio" bind:group={form.hotkeyScope} value="dofusFocused" />
    <span>{t("settings.scopeFocused")}</span>
  </label>

  <h2>{t("settings.turns")}</h2>
  <label class="radio" class:disabled={!turnDetection}>
    <input type="checkbox" bind:checked={form.autoFocusTurn} disabled={!turnDetection} />
    <span>{t("settings.autoFocus")}</span>
  </label>
  <p class="hint">{turnDetection ? t("settings.turnHint") : t("settings.turnUnavailable")}</p>

  <h2>{t("settings.overlay")}</h2>
  <label class="radio">
    <input type="checkbox" bind:checked={form.showOverlay} />
    <span>{t("settings.overlayShow")}</span>
  </label>
  <label class="radio">
    <input type="checkbox" bind:checked={form.overlayVertical} />
    <span>{t("settings.overlayVertical")}</span>
  </label>
  <label class="stack">
    <span>{t("settings.overlayOpacity", { value: Math.round(form.overlayOpacity * 100) })}</span>
    <input type="range" min="0.3" max="1" step="0.05" bind:value={form.overlayOpacity} />
  </label>
  <div>
    <button type="button" class="ghost small" onclick={() => api.resetOverlayPosition()}>
      {t("settings.overlayReset")}
    </button>
  </div>

  <h2>{t("settings.system")}</h2>
  <label class="radio">
    <input type="checkbox" bind:checked={form.launchAtLogin} />
    <span>{t("settings.launchAtLogin")}</span>
  </label>

  <h2>{t("settings.updates")}</h2>
  <label class="radio">
    <input type="checkbox" bind:checked={form.checkUpdates} />
    <span>{t("settings.checkUpdates")}</span>
  </label>
  <div class="row">
    <button type="button" class="ghost small" onclick={checkNow} disabled={checking}>
      {checking ? t("settings.checking") : t("settings.checkNow")}
    </button>
    <span class="hint">{checkResult || t("settings.version", { version })}</span>
  </div>

  <h2>{t("settings.advanced")}</h2>
  <label class="stack">
    <span>{t("settings.processNames")}</span>
    <input type="text" bind:value={processText} spellcheck="false" />
  </label>

  <p class="hint">
    {portable ? `${t("settings.portable")} ` : ""}{t("settings.configPath")} <code>{configPath}</code>
  </p>
  <div>
    <button type="button" class="ghost small" onclick={() => api.openLogsFolder()}>{t("settings.openLogs")}</button>
  </div>

  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <div class="actions">
    <button type="button" class="ghost" onclick={onclose}>{t("settings.cancel")}</button>
    <button type="button" class="primary" onclick={save} disabled={saving}>{t("settings.save")}</button>
  </div>
</section>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  h2 {
    margin: 14px 0 2px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px 14px;
  }
  .grid label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .radio {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    line-height: 1.35;
  }
  .radio em {
    color: var(--muted);
    font-style: normal;
  }
  .disabled {
    opacity: 0.5;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .row .hint {
    margin: 0;
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  input[type="text"] {
    padding: 6px 8px;
    font: inherit;
    color: var(--text);
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 6px;
  }
  .small {
    padding: 4px 10px;
    font-size: 12px;
  }
  input[type="range"] {
    accent-color: var(--accent);
  }
  code {
    font-family: var(--mono);
    font-size: 11px;
    word-break: break-all;
    user-select: text;
  }
  .hint {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
  .error {
    margin: 8px 0 0;
    padding: 8px 10px;
    color: #ffd2cc;
    background: #4a1f1a;
    border-radius: 6px;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 14px;
  }
</style>

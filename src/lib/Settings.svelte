<script lang="ts">
  import { untrack } from "svelte";
  import { api, type Config, type Settings } from "./api";
  import HotkeyInput from "./HotkeyInput.svelte";

  let {
    config,
    turnDetection,
    portable,
    configPath,
    onclose,
  }: {
    config: Config;
    turnDetection: boolean;
    portable: boolean;
    configPath: string;
    onclose: () => void;
  } = $props();

  // Cópia local editável; só vai para o backend ao salvar.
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
  }));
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
      error = String(e);
    } finally {
      saving = false;
    }
  }
</script>

<section class="settings">
  <h2>Atalhos das contas</h2>
  <div class="grid">
    {#each form.slotHotkeys as _, i}
      <label>
        <span>Conta {i + 1}</span>
        <HotkeyInput bind:value={form.slotHotkeys[i]} label={`conta ${i + 1}`} />
      </label>
    {/each}
  </div>

  <h2>Navegação</h2>
  <div class="grid">
    <label>
      <span>Próxima conta</span>
      <HotkeyInput bind:value={form.nextHotkey} label="próxima conta" />
    </label>
    <label>
      <span>Conta anterior</span>
      <HotkeyInput bind:value={form.prevHotkey} label="conta anterior" />
    </label>
  </div>

  <h2>Quando os atalhos funcionam</h2>
  <label class="radio">
    <input type="radio" bind:group={form.hotkeyScope} value="always" />
    <span>
      Sempre, exclusivos do organizador <em>(recomendado)</em><br />
      <em>Enquanto o app estiver aberto, essas teclas não chegam a nenhum outro programa. Use
        "Pausar atalhos" para liberá-las temporariamente.</em>
    </span>
  </label>
  <label class="radio">
    <input type="radio" bind:group={form.hotkeyScope} value="dofusFocused" />
    <span>Só com uma janela do Dofus em foco</span>
  </label>

  <h2>Turnos</h2>
  <label class="radio" class:disabled={!turnDetection}>
    <input type="checkbox" bind:checked={form.autoFocusTurn} disabled={!turnDetection} />
    <span>Focar automaticamente a conta quando chegar o turno dela</span>
  </label>
  <p class="hint">
    {#if turnDetection}
      Ative no Dofus a notificação de início de turno: o app detecta quando a janela pisca.
    {:else}
      Detecção de turno ainda não disponível neste sistema.
    {/if}
  </p>

  <h2>Barra flutuante</h2>
  <label class="radio">
    <input type="checkbox" bind:checked={form.showOverlay} />
    <span>Mostrar a barra sempre no topo enquanto houver contas abertas</span>
  </label>
  <label class="radio">
    <input type="checkbox" bind:checked={form.overlayVertical} />
    <span>Barra na vertical</span>
  </label>
  <label class="stack">
    <span>Opacidade: {Math.round(form.overlayOpacity * 100)}%</span>
    <input type="range" min="0.3" max="1" step="0.05" bind:value={form.overlayOpacity} />
  </label>
  <div>
    <button type="button" class="ghost small" onclick={() => api.resetOverlayPosition()}>
      Voltar a barra para o topo da tela
    </button>
  </div>

  <h2>Sistema</h2>
  <label class="radio">
    <input type="checkbox" bind:checked={form.launchAtLogin} />
    <span>Iniciar junto com o sistema (abre minimizado na bandeja)</span>
  </label>

  <h2>Avançado</h2>
  <label class="stack">
    <span>Nomes do processo do jogo (separados por vírgula)</span>
    <input type="text" bind:value={processText} spellcheck="false" />
  </label>

  <p class="hint">
    {portable ? "Modo portátil. " : ""}Configuração salva em <code>{configPath}</code>
  </p>

  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <div class="actions">
    <button type="button" class="ghost" onclick={onclose}>Cancelar</button>
    <button type="button" class="primary" onclick={save} disabled={saving}>Salvar</button>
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

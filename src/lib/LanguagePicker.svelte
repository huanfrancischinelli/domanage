<script lang="ts">
  import Flag from "./Flag.svelte";
  import { LOCALES, resolveLocale, t } from "./i18n.svelte";

  // `value`: "auto" or a language code.
  let { value, onchange }: { value: string; onchange: (language: string) => void } = $props();
  const system = LOCALES.find((l) => l.code === resolveLocale("auto"))!;
</script>

<div class="langs" role="radiogroup" aria-label={t("settings.language")}>
  <button
    type="button"
    role="radio"
    aria-checked={value === "auto"}
    class:active={value === "auto"}
    onclick={() => onchange("auto")}
  >
    <span class="flags"><Flag code={system.flags[0]} size={16} /></span>
    <span class="name">{t("settings.languageAuto")}</span>
  </button>
  {#each LOCALES as l (l.code)}
    <button
      type="button"
      role="radio"
      lang={l.code}
      aria-checked={value === l.code}
      class:active={value === l.code}
      onclick={() => onchange(l.code)}
    >
      <span class="flags">
        {#each l.flags as code}<Flag {code} size={16} />{/each}
      </span>
      <span class="name">{l.name}</span>
    </button>
  {/each}
</div>

<style>
  .langs {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 6px;
  }
  button {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 8px;
    font: inherit;
    color: var(--text);
    text-align: left;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 8px;
    cursor: pointer;
  }
  button:hover {
    border-color: var(--accent);
  }
  button.active {
    background: var(--accent-soft);
    border-color: var(--accent);
  }
  .flags {
    display: flex;
    gap: 3px;
  }
  .name {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
</style>

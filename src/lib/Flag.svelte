<script lang="ts" module>
  let counter = 0;
</script>

<script lang="ts">
  import type { FlagCode } from "./i18n.svelte";

  // Simplified flags drawn as SVG: Windows does not render flag emoji.
  let { code, size = 18 }: { code: FlagCode; size?: number } = $props();
  const id = `flag-${++counter}`;
</script>

<svg
  class="flag"
  width={size * 1.5}
  height={size}
  viewBox="0 0 30 20"
  preserveAspectRatio="xMidYMid slice"
  aria-hidden="true"
>
  <defs>
    <clipPath id="{id}-r"><rect width="30" height="20" rx="2.5" /></clipPath>
  </defs>
  <g clip-path="url(#{id}-r)">
    {#if code === "fr"}
      <rect width="10" height="20" fill="#002654" />
      <rect x="10" width="10" height="20" fill="#fff" />
      <rect x="20" width="10" height="20" fill="#ce1126" />
    {:else if code === "gb"}
      <rect width="30" height="20" fill="#012169" />
      <path d="M0 0L30 20M30 0L0 20" stroke="#fff" stroke-width="4" />
      <clipPath id="{id}-x"><path d="M15 10H30V20ZV20H0ZH0V0ZV0H30Z" /></clipPath>
      <path d="M0 0L30 20M30 0L0 20" stroke="#c8102e" stroke-width="2.2" clip-path="url(#{id}-x)" />
      <path d="M15 0V20M0 10H30" stroke="#fff" stroke-width="6" />
      <path d="M15 0V20M0 10H30" stroke="#c8102e" stroke-width="3.4" />
    {:else if code === "us"}
      <rect width="30" height="20" fill="#fff" />
      {#each [0, 2, 4, 6, 8, 10, 12] as i}
        <rect y={(i * 20) / 13} width="30" height={20 / 13} fill="#b22234" />
      {/each}
      <rect width="13" height={(7 * 20) / 13} fill="#3c3b6e" />
      {#each [0, 1, 2, 3] as r}
        {#each [0, 1, 2, 3, 4] as c}
          <circle cx={1.6 + c * 2.45 + (r % 2) * 1.2} cy={1.5 + r * 2.5} r="0.55" fill="#fff" />
        {/each}
      {/each}
    {:else if code === "es"}
      <rect width="30" height="20" fill="#aa151b" />
      <rect y="5" width="30" height="10" fill="#f1bf00" />
      <rect x="6.5" y="7.2" width="3.6" height="5.2" rx="0.8" fill="#aa151b" opacity="0.85" />
    {:else if code === "mx"}
      <rect width="10" height="20" fill="#006847" />
      <rect x="10" width="10" height="20" fill="#fff" />
      <rect x="20" width="10" height="20" fill="#ce1126" />
      <circle cx="15" cy="10" r="2.6" fill="none" stroke="#8c6b2b" stroke-width="1" />
      <circle cx="15" cy="9.6" r="1.1" fill="#8c6b2b" />
    {:else if code === "br"}
      <rect width="30" height="20" fill="#009c3b" />
      <path d="M15 2.2L27.5 10L15 17.8L2.5 10Z" fill="#ffdf00" />
      <circle cx="15" cy="10" r="4.6" fill="#002776" />
      <path d="M10.5 9.1Q15 7.6 19.5 10.6" stroke="#fff" stroke-width="0.9" fill="none" />
    {:else if code === "pt"}
      <rect width="30" height="20" fill="#ff0000" />
      <rect width="12" height="20" fill="#006600" />
      <circle cx="12" cy="10" r="4.4" fill="none" stroke="#ffcc00" stroke-width="1.3" />
      <path d="M10 7.6H14V11.2Q12 13.4 10 11.2Z" fill="#fff" stroke="#ff0000" stroke-width="0.7" />
    {:else if code === "de"}
      <rect width="30" height="20" fill="#000" />
      <rect y="6.67" width="30" height="6.67" fill="#dd0000" />
      <rect y="13.33" width="30" height="6.67" fill="#ffce00" />
    {:else if code === "it"}
      <rect width="10" height="20" fill="#009246" />
      <rect x="10" width="10" height="20" fill="#fff" />
      <rect x="20" width="10" height="20" fill="#ce2b37" />
    {/if}
  </g>
  <rect width="30" height="20" rx="2.5" fill="none" stroke="#000" stroke-opacity="0.25" stroke-width="0.8" />
</svg>

<style>
  .flag {
    display: block;
    flex: none;
  }
</style>

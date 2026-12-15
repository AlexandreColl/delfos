<script lang="ts">
  import type { RefLabel } from './api';
  import { groupBadges } from './badges';
  import { m } from './i18n.svelte';
  import { laneColor } from './palette';

  let {
    refs,
    color,
    all = false,
  }: {
    refs: RefLabel[];
    color: number;
    /** Every badge, wrapping onto more lines (the detail panel); otherwise the first one and `+N`. */
    all?: boolean;
  } = $props();

  const badges = $derived(groupBadges(refs));
  const shown = $derived(all ? badges : badges.slice(0, 1));

  const tooltip = $derived(all ? undefined : refs.map((r) => r.name).join('\n'));
</script>

{#if badges.length > 0}
  <div class="badges" class:all style:--c={laneColor(color)} title={tooltip}>
    {#each shown as b (b.name)}
      <span class="badge" class:current={b.current} class:tag={b.tag}>
        {#if b.current}
          <svg viewBox="0 0 16 16" aria-label={m().badges.current}><path d="M3 8.5l3 3 7-7" /></svg>
        {/if}
        <span class="name">{b.name}</span>
        {#if b.local}
          <svg viewBox="0 0 16 16" aria-label={m().badges.local}>
            <rect x="2.5" y="3" width="11" height="7.5" rx="1" /><path d="M1 13h14" />
          </svg>
        {/if}
        {#if b.remote}
          <svg viewBox="0 0 16 16" aria-label={m().badges.remote}>
            <path d="M4.5 12.5h7.2a2.8 2.8 0 0 0 .3-5.6 4 4 0 0 0-7.7-.9A3.3 3.3 0 0 0 4.5 12.5z" />
          </svg>
        {/if}
        {#if b.tag}
          <svg viewBox="0 0 16 16" aria-label={m().badges.tag}>
            <path d="M2 2.5h5.5l6.5 6.5-5 5-6.5-6.5z" /><circle cx="5.2" cy="5.7" r="0.9" />
          </svg>
        {/if}
      </span>
    {/each}
    {#if shown.length < badges.length}
      <span class="more">+{badges.length - shown.length}</span>
    {/if}
  </div>
{/if}

<style>
  .badges {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 4px;
    min-width: 0;
  }
  .badges.all {
    flex-wrap: wrap;
    justify-content: flex-start;
  }
  .badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
    height: 20px;
    padding: 0 6px;
    border-radius: 4px;
    border: 1px solid color-mix(in srgb, var(--c) 70%, transparent);
    background: color-mix(in srgb, var(--c) 22%, var(--bg));
    color: var(--text-strong);
    font-size: 12px;
  }
  .badge.current {
    font-weight: 600;
    background: color-mix(in srgb, var(--c) 38%, var(--bg));
  }
  .badge.tag {
    border-style: dashed;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  svg {
    flex: none;
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
    opacity: 0.85;
  }
  .more {
    flex: none;
    padding: 0 5px;
    height: 18px;
    line-height: 18px;
    border-radius: 9px;
    background: var(--bg-elev-2);
    color: var(--text-dim);
    font-size: 11px;
  }
</style>

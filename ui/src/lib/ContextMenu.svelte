<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { nextEnabled, placeMenu, type MenuAction, type MenuItem } from './contextmenu';

  let {
    items,
    x,
    y,
    label,
    trigger = null,
    onselect,
    onclose,
  }: {
    items: MenuItem[];
    /** Where it was opened, in window coordinates. */
    x: number;
    y: number;
    /** Accessible name: what the menu is about. */
    label: string;
    /** The button that opens and closes it: pressing it is not a click elsewhere, so it can close the menu itself. */
    trigger?: HTMLElement | null;
    onselect: (action: MenuAction) => void;
    /** `refocus`: give the focus back to what opened the menu (Escape), not when clicking elsewhere. */
    onclose: (refocus: boolean) => void;
  } = $props();

  let menu = $state<HTMLDivElement | null>(null);
  const buttons: HTMLButtonElement[] = $state([]);
  let width = $state(0);
  let height = $state(0);
  let innerWidth = $state(window.innerWidth);
  let innerHeight = $state(window.innerHeight);
  /** Leaves room for the ✓ in every entry, so their names line up. */
  const marks = $derived(items.some((item) => item.checked !== undefined));
  const place = $derived(placeMenu(x, y, width, height, innerWidth, innerHeight));

  /** The entries split where a group starts, each with its index for the keyboard. */
  const sections = $derived.by(() => {
    const out: { name?: string; entries: { item: MenuItem; i: number }[] }[] = [];
    items.forEach((item, i) => {
      if (item.group !== undefined || out.length === 0) out.push({ name: item.group, entries: [] });
      out[out.length - 1].entries.push({ item, i });
    });
    return out;
  });

  onMount(async () => {
    await tick();
    focusAt(nextEnabled(items, -1, 1));
  });

  function focusAt(i: number) {
    if (i >= 0) buttons[i]?.focus();
  }

  function onKey(e: KeyboardEvent) {
    const current = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const moves: Record<string, () => number> = {
      ArrowDown: () => nextEnabled(items, current, 1),
      ArrowUp: () => nextEnabled(items, current < 0 ? items.length : current, -1),
      Home: () => nextEnabled(items, -1, 1),
      End: () => nextEnabled(items, items.length, -1),
    };
    if (e.key in moves) {
      e.preventDefault();
      focusAt(moves[e.key]());
    } else if (e.key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      onclose(true);
    } else if (e.key === 'Tab') {
      e.preventDefault();
      onclose(true);
    } else if (e.ctrlKey && e.key !== 'Control') {
      // A shortcut of the window, such as Ctrl+T: what the menu was opened on may no longer be on screen.
      onclose(false);
    }
  }

  function onOutside(e: PointerEvent) {
    const target = e.target as Node;
    if (menu && !menu.contains(target) && !trigger?.contains(target)) onclose(false);
  }
</script>

<svelte:window
  bind:innerWidth
  bind:innerHeight
  onpointerdowncapture={onOutside}
  onblur={() => onclose(false)}
  onresize={() => onclose(false)}
  onscrollcapture={() => onclose(false)}
/>

<div
  bind:this={menu}
  bind:offsetWidth={width}
  bind:offsetHeight={height}
  class="menu"
  role="menu"
  tabindex="-1"
  aria-label={label}
  style:left="{place.x}px"
  style:top="{place.y}px"
  style:visibility={width ? undefined : 'hidden'}
  onkeydown={onKey}
  oncontextmenu={(e) => e.preventDefault()}
>
  {#each sections as section, s (s)}
    {#if section.name}
      {#if s > 0}<div class="separator" role="separator"></div>{/if}
      <div role="group" aria-label={section.name}>
        <div class="group" aria-hidden="true">{section.name}</div>
        {#each section.entries as { item, i } (i)}{@render entry(item, i)}{/each}
      </div>
    {:else}
      {#each section.entries as { item, i } (i)}{@render entry(item, i)}{/each}
    {/if}
  {/each}
</div>

{#snippet entry(item: MenuItem, i: number)}
  {#if item.separator}<div class="separator" role="separator"></div>{/if}
  <button
    bind:this={buttons[i]}
    role={item.checked === undefined ? 'menuitem' : item.toggle ? 'menuitemcheckbox' : 'menuitemradio'}
    aria-checked={item.checked}
    disabled={item.disabled}
    onclick={() => onselect(item.action)}
    onpointerenter={() => !item.disabled && buttons[i]?.focus()}
  >
    {#if marks}<span class="check" aria-hidden="true">{item.checked ? '✓' : ''}</span>{/if}
    {item.label}
  </button>
{/snippet}

<style>
  .menu {
    position: fixed;
    z-index: 50;
    min-width: 190px;
    max-width: 360px;
    padding: 4px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--bg-elev);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.35);
  }
  .menu:focus {
    outline: none;
  }
  button {
    display: block;
    width: 100%;
    height: 28px;
    padding: 0 10px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--text);
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    cursor: pointer;
  }
  button:focus {
    outline: none;
    background: var(--row-selected);
    color: var(--text-strong);
  }
  button:disabled {
    color: var(--text-dim);
    opacity: 0.6;
    cursor: default;
  }
  .check {
    display: inline-block;
    width: 18px;
    color: var(--accent);
  }
  .group {
    padding: 6px 10px 2px;
    color: var(--text-dim);
    font-size: 11px;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .separator {
    height: 1px;
    margin: 4px 6px;
    background: var(--border);
  }
</style>

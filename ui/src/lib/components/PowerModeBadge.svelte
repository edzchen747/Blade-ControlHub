<script lang="ts">
  import { tick } from "svelte";
  import PowerDial from "./PowerDial.svelte";
  import type { WindowsPowerMode } from "../types";

  interface Props {
    /** The performance mode this badge belongs to, as the user reads it. */
    perfModeLabel: string;
    /** "plugged in" or "on battery": which Windows setting gets written. */
    source: string;
    value: WindowsPowerMode | null;
    /** Sits on the selected (accent) chip, so it takes the chip's ink. */
    onAccent?: boolean;
    onchange: (mode: WindowsPowerMode | null) => void;
  }

  let { perfModeLabel, source, value, onAccent = false, onchange }: Props = $props();

  const CHOICES: Array<{ mode: WindowsPowerMode | null; label: string }> = [
    { mode: null, label: "No change" },
    { mode: "BestPowerEfficiency", label: "Best power efficiency" },
    { mode: "Balanced", label: "Balanced" },
    { mode: "BestPerformance", label: "Best performance" },
  ];

  const currentLabel = $derived(CHOICES.find((choice) => choice.mode === value)?.label ?? "No change");

  let open = $state(false);
  let trigger: HTMLButtonElement | undefined = $state();
  let menu: HTMLDivElement | undefined = $state();
  let position = $state({ left: 0, top: 0 });

  async function show() {
    open = true;
    await tick();
    if (!trigger || !menu) return;
    const anchor = trigger.getBoundingClientRect();
    const width = menu.offsetWidth;
    const height = menu.offsetHeight;
    const left = Math.max(8, Math.min(anchor.right - width, innerWidth - width - 8));
    const below = anchor.bottom + 6;
    const top = below + height > innerHeight - 8 ? Math.max(8, anchor.top - height - 6) : below;
    position = { left, top };
    menu.querySelector<HTMLElement>('[aria-checked="true"]')?.focus();
  }

  function hide(refocus: boolean) {
    if (!open) return;
    open = false;
    if (refocus) trigger?.focus();
  }

  function choose(mode: WindowsPowerMode | null) {
    hide(true);
    if (mode !== value) onchange(mode);
  }

  function onMenuKey(event: KeyboardEvent) {
    if (!menu) return;
    const items = [...menu.querySelectorAll<HTMLElement>('[role="menuitemradio"]')];
    const index = items.indexOf(document.activeElement as HTMLElement);
    const step =
      event.key === "ArrowDown" ? 1 : event.key === "ArrowUp" ? -1 : 0;
    if (step) {
      event.preventDefault();
      items[(index + step + items.length) % items.length].focus();
    } else if (event.key === "Home" || event.key === "End") {
      event.preventDefault();
      items[event.key === "Home" ? 0 : items.length - 1].focus();
    } else if (event.key === "Tab") {
      hide(false);
    }
  }

  function onWindowPointer(event: PointerEvent) {
    const target = event.target as Node;
    if (open && !menu?.contains(target) && !trigger?.contains(target)) hide(false);
  }
</script>

<svelte:window
  onpointerdown={onWindowPointer}
  onkeydown={(event) => open && event.key === "Escape" && hide(true)}
  onresize={() => hide(false)}
  onblur={() => hide(false)}
/>
<svelte:document onscrollcapture={() => hide(false)} />

<button
  bind:this={trigger}
  type="button"
  class="badge"
  class:set={value !== null}
  class:on-accent={onAccent}
  aria-haspopup="menu"
  aria-expanded={open}
  aria-label="Windows power mode with {perfModeLabel}: {currentLabel}"
  title="Windows power mode: {currentLabel}"
  onclick={() => (open ? hide(false) : show())}
>
  <PowerDial mode={value} />
</button>

{#if open}
  <div
    bind:this={menu}
    class="menu"
    role="menu"
    tabindex="-1"
    aria-label="Windows power mode with {perfModeLabel}"
    style="left: {position.left}px; top: {position.top}px"
    onkeydown={onMenuKey}
  >
    <div class="title">Windows power mode</div>
    <div class="sub">With {perfModeLabel}, while {source}</div>
    {#each CHOICES as choice, index (choice.label)}
      {#if index === 1}<hr />{/if}
      <button
        type="button"
        role="menuitemradio"
        aria-checked={choice.mode === value}
        onclick={() => choose(choice.mode)}
      >
        <span class="icon"><PowerDial mode={choice.mode} /></span>
        {choice.label}
      </button>
    {/each}
  </div>
{/if}

<style>
  .badge {
    position: absolute;
    top: 50%;
    right: 5px;
    translate: 0 -50%;
    width: 26px;
    height: 26px;
    padding: 0;
    display: grid;
    place-items: center;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 5px;
    color: var(--fg-muted);
  }

  .badge:hover,
  .badge[aria-expanded="true"] {
    background: rgb(255 255 255 / 0.06);
    border-color: var(--line-strong);
    color: var(--fg);
  }

  .badge.set {
    color: var(--fg);
  }

  .badge.on-accent {
    color: var(--accent-fg);
  }

  .badge.on-accent:hover,
  .badge.on-accent[aria-expanded="true"] {
    background: rgb(0 0 0 / 0.1);
    border-color: rgb(0 0 0 / 0.2);
    color: var(--accent-fg);
  }

  .menu {
    position: fixed;
    z-index: 50;
    min-width: 248px;
    padding: 6px;
    background: var(--bg-raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    box-shadow: 0 8px 28px rgb(0 0 0 / 0.45);
    animation: drop var(--duration) var(--ease);
  }

  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
  }

  .title {
    padding: 6px 10px 2px;
    font-size: 13px;
    font-weight: 600;
  }

  .sub {
    padding: 0 10px 6px;
    font-size: 12px;
    color: var(--fg-faint);
  }

  hr {
    border: 0;
    border-top: 1px solid var(--line);
    margin: 4px 6px;
  }

  [role="menuitemradio"] {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 7px 10px;
    text-align: left;
    background: transparent;
    border: 0;
    border-radius: var(--radius-sm);
  }

  [role="menuitemradio"]:hover,
  [role="menuitemradio"][aria-checked="true"] {
    background: var(--bg-hover);
  }

  /* The same marker Windows' own flyout uses for the current choice. */
  [role="menuitemradio"][aria-checked="true"]::before {
    content: "";
    position: absolute;
    left: 2px;
    top: 9px;
    bottom: 9px;
    width: 3px;
    border-radius: 2px;
    background: var(--accent);
  }

  .icon {
    display: inline-flex;
    color: var(--fg-muted);
  }
</style>

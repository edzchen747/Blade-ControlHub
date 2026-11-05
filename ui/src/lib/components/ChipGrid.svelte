<script lang="ts" generics="T extends string | number">
  import type { Snippet } from "svelte";

  interface Chip {
    value: T;
    label: string;
    /** A chip the device cannot do: visible, but not selectable. */
    unsupported?: boolean;
    title?: string;
  }

  interface Props {
    chips: Chip[];
    value: T | null;
    ariaLabel: string;
    /** Narrowest a chip may get before the grid wraps, in pixels. */
    minWidth?: number;
    onselect: (value: T) => void;
    /**
     * A small control pinned to the end of a chip, e.g. a settings badge. It
     * renders beside the chip's button rather than inside it, so it stays a
     * separate click target and valid markup.
     */
    extra?: Snippet<[chip: Chip, selected: boolean]>;
  }

  let { chips, value, ariaLabel, minWidth = 104, onselect, extra }: Props = $props();
</script>

<div
  class="grid"
  role="radiogroup"
  aria-label={ariaLabel}
  style="--min-width: {minWidth}px"
>
  {#each chips as chip (chip.value)}
    <div class="cell" class:has-extra={extra && !chip.unsupported}>
    <button
      type="button"
      role="radio"
      aria-checked={chip.value === value}
      aria-disabled={chip.unsupported}
      class:selected={chip.value === value}
      class:unsupported={chip.unsupported}
      title={chip.title}
      onclick={() => !chip.unsupported && onselect(chip.value)}
    >
      {chip.label}
    </button>
    {#if extra && !chip.unsupported}
      {@render extra(chip, chip.value === value)}
    {/if}
    </div>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(var(--min-width), 1fr));
    gap: var(--gap-sm);
  }

  .cell {
    position: relative;
    display: flex;
  }

  .cell > button {
    flex: 1;
    padding: 7px 10px;
    text-align: center;
  }

  /* Keep the label centred and clear of the badge on the right. */
  .cell.has-extra > button {
    padding-inline: 34px;
  }

  .cell > button.selected {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-fg);
    font-weight: 600;
  }

  .cell > button.selected:hover {
    background: var(--accent);
  }

  /* Unsupported modes stay visible so the list matches the hardware's own
     documentation, but they read as unavailable and do nothing on click. */
  .cell > button.unsupported {
    color: var(--fg-faint);
    border-style: dashed;
    cursor: not-allowed;
  }

  .cell > button.unsupported:hover {
    background: var(--bg-raised);
  }
</style>

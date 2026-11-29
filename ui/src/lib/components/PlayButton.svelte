<script lang="ts">
  interface Props {
    ariaLabel?: string;
    title?: string;
    disabled?: boolean;
    onplay: () => void | Promise<void>;
  }

  let { ariaLabel = "Play capture", title, disabled = false, onplay }: Props = $props();

  let ringing = $state(false);
  let ringCount = $state(0);

  async function handleClick() {
    if (disabled) return;
    await onplay();
    ringCount += 1;
    ringing = true;
  }
</script>

<button
  type="button"
  class="icon play"
  aria-label={ariaLabel}
  {title}
  {disabled}
  onclick={handleClick}
>
  <svg class="glyph" viewBox="0 0 12 12" aria-hidden="true">
    <path d="M3 1.75L10.25 6L3 10.25Z" fill="currentColor" />
  </svg>

  {#if ringing}
    {#key ringCount}
      <svg
        class="ring"
        viewBox="0 0 28 28"
        aria-hidden="true"
        onanimationend={() => (ringing = false)}
      >
        <circle cx="14" cy="14" r="12.5" transform="rotate(-90 14 14)" />
      </svg>
    {/key}
  {/if}
</button>

<style>
  .play {
    position: relative;
    border-radius: 50%;
  }

  .glyph {
    width: 11px;
    height: 11px;
    display: block;
  }

  .ring {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    overflow: visible;
  }

  .ring circle {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    stroke-linecap: round;
    /* 2 * pi * 12.5 ~= 78.54 */
    stroke-dasharray: 78.54;
    stroke-dashoffset: 78.54;
    animation: ring-sweep 500ms var(--ease) forwards;
  }

  @keyframes ring-sweep {
    0% {
      stroke-dashoffset: 78.54;
      opacity: 1;
    }
    80% {
      stroke-dashoffset: 0;
      opacity: 1;
    }
    100% {
      stroke-dashoffset: 0;
      opacity: 0;
    }
  }
</style>

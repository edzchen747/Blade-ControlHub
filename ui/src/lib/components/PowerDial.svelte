<script lang="ts">
  import type { WindowsPowerMode } from "../types";

  interface Props {
    /** `null` is "No change", drawn as a plain chevron instead of a gauge. */
    mode: WindowsPowerMode | null;
    size?: number;
  }

  let { mode, size = 18 }: Props = $props();

  const LEVEL: Record<WindowsPowerMode, number> = {
    BestPowerEfficiency: 1,
    Balanced: 2,
    BestPerformance: 3,
  };
  const level = $derived(mode ? LEVEL[mode] : 0);
</script>

<!-- A 240° gauge pivoting at (12,15). The needle points left, up or right for
     the three Windows modes, and the arc fills behind it. -->
<svg
  class="dial"
  viewBox="0 0 24 24"
  width={size}
  height={size}
  data-level={level}
  aria-hidden="true"
>
  <path class="track" d="M5.07 19 A8 8 0 1 1 18.93 19" />
  <path class="fill" pathLength="100" d="M5.07 19 A8 8 0 1 1 18.93 19" />
  <g class="needle"><line x1="12" y1="15" x2="12" y2="8.8" /></g>
  <circle class="hub" cx="12" cy="15" r="1.7" />
  <path class="chevron" d="M10 8 L14 12 L10 16" />
</svg>

<style>
  .dial {
    display: block;
    overflow: visible;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    /* A real needle overshoots a little and settles. */
    --swing: calc(var(--duration) * 3) cubic-bezier(0.34, 1.45, 0.55, 1);
  }

  .track {
    opacity: 0.3;
    transition: opacity var(--duration) var(--ease);
  }

  .fill {
    transition: stroke-dasharray var(--swing), opacity var(--duration) var(--ease);
  }

  .hub {
    fill: currentColor;
    stroke: none;
    transition: opacity var(--duration) var(--ease);
  }

  .chevron {
    stroke-linejoin: round;
    opacity: 0;
    transition: opacity var(--duration) var(--ease);
  }

  .needle {
    transform-box: view-box;
    transform-origin: 12px 15px;
    transition: transform var(--swing), opacity var(--duration) var(--ease);
  }

  /* No change: the gauge gives way to a chevron, a hint that the badge
     opens a menu. Picking a mode fades the gauge back in. */
  [data-level="0"] .track,
  [data-level="0"] .fill,
  [data-level="0"] .hub {
    opacity: 0;
  }
  [data-level="0"] .chevron {
    opacity: 1;
  }
  [data-level="0"] .fill {
    stroke-dasharray: 0 100;
  }
  [data-level="0"] .needle {
    transform: rotate(-120deg);
    opacity: 0;
  }

  /* Fill fractions put the end of the fill under the needle tip:
     (angle + 120) / 240 of the arc. */
  [data-level="1"] .fill {
    stroke-dasharray: 18.75 100;
  }
  [data-level="1"] .needle {
    transform: rotate(-75deg);
  }
  [data-level="2"] .fill {
    stroke-dasharray: 50 100;
  }
  [data-level="2"] .needle {
    transform: rotate(0deg);
  }
  [data-level="3"] .fill {
    stroke-dasharray: 81.25 100;
  }
  [data-level="3"] .needle {
    transform: rotate(75deg);
  }
</style>

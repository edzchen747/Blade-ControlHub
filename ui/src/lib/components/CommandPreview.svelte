<script lang="ts">
  import { fitCommandPreview, formatCommandFull } from "../commandPreview";
  import type { CapturedCommand } from "../types";

  interface Props {
    commands: readonly CapturedCommand[];
  }

  let { commands }: Props = $props();

  let element = $state<HTMLElement | null>(null);
  let innerWidth = $state(0);
  let font = $state("");

  let measureCtx: CanvasRenderingContext2D | null = null;
  function getMeasureContext(): CanvasRenderingContext2D | null {
    if (!measureCtx && typeof document !== "undefined") {
      measureCtx = document.createElement("canvas").getContext("2d");
    }
    return measureCtx;
  }

  $effect(() => {
    const el = element;
    if (!el) return;

    const update = () => {
      const style = getComputedStyle(el);
      const paddingX = parseFloat(style.paddingLeft) + parseFloat(style.paddingRight);
      innerWidth = Math.max(0, el.clientWidth - paddingX);
      font = `${style.fontStyle} ${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
    };

    update();
    const observer = new ResizeObserver(update);
    observer.observe(el);
    return () => observer.disconnect();
  });

  const tooltip = $derived(commands.map(formatCommandFull).join("\n"));

  const text = $derived.by(() => {
    const ctx = getMeasureContext();
    if (innerWidth > 0 && ctx && font) {
      ctx.font = font;
      return fitCommandPreview(commands, innerWidth, (candidate) => ctx.measureText(candidate).width);
    }
    return fitCommandPreview(commands, 22, (candidate) => candidate.length);
  });
</script>

<code class="code" bind:this={element} title={tooltip}>{text}</code>

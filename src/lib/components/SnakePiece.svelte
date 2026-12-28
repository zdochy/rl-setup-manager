<script lang="ts">
  // A cropped part of the snake artwork (2400 x 720), used as a quiet decoration.
  // x, y: top-left of the part in artwork pixels. w, h: size on screen. zoom: scale of the artwork.
  let { x, y, w, h, zoom = 0.5, fade = "sides" }: { x: number; y: number; w: number; h: number; zoom?: number; fade?: "left" | "sides" | "corner" | "none" } = $props();
</script>

<div
  class={["piece", fade]}
  aria-hidden="true"
  style:width={w + "px"}
  style:height={h + "px"}
  style:background-size={2400 * zoom + "px auto"}
  style:background-position={`${-x * zoom}px ${-y * zoom}px`}
></div>

<style>
  .piece {
    flex: none;
    background-image: url("/snake/gold.svg");
    background-repeat: no-repeat;
    pointer-events: none;
  }
  .left {
    mask-image: linear-gradient(to right, transparent, black 40%);
  }
  .corner {
    mask-image: linear-gradient(to right, transparent, black 40%), linear-gradient(to bottom, black 55%, transparent);
    mask-composite: intersect;
  }
  .sides {
    mask-image: linear-gradient(to right, transparent, black 22%, black 78%, transparent);
  }
</style>

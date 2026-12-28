<script lang="ts">
  import type { Snippet } from "svelte";
  import type { IconName } from "#lib/icons.ts";
  import Icon from "./Icon.svelte";
  import SnakePiece from "./SnakePiece.svelte";

  let { icon, title, children }: { icon: IconName; title: string; children?: Snippet } = $props();
</script>

<div class="empty">
  <div class="mark"><SnakePiece x={1560} y={112} w={170} h={100} zoom={0.5} fade="sides" /></div>
  <div class="body">
    <span class="icon"><Icon name={icon} size={20} /></span>
    <p class="title">{title}</p>
    {#if children}<div class="text">{@render children()}</div>{/if}
  </div>
</div>

<style>
  .empty {
    display: flex;
    align-items: flex-start;
    gap: 20px;
    padding: 24px 16px;
    max-width: 620px;
  }
  .mark {
    flex: none;
    opacity: 0.34;
    overflow: hidden;
    border-radius: var(--radius);
  }
  .body {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .icon {
    color: var(--text-faint);
  }
  .title {
    margin: 4px 0 0;
    font-weight: 600;
  }
  .text {
    color: var(--text-dim);
  }
</style>

<script lang="ts">
  import type { Snippet } from "svelte";
  import type { IconName } from "$lib/icons";
  import Icon from "./Icon.svelte";

  let { icon, title, children }: { icon: IconName; title: string; children?: Snippet } = $props();
</script>

<div class="empty">
  <span class="icon"><Icon name={icon} size={24} /></span>
  <p class="title">{title}</p>
  {#if children}<div class="text">{@render children()}</div>{/if}
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    padding: 24px 8px;
    max-width: 520px;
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

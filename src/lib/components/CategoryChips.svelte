<script lang="ts">
  import type { CategoryCount, CategoryInfo } from "$lib/api";
  import { categoryIcon } from "$lib/labels";
  import Icon from "./Icon.svelte";

  let { all, held }: { all: CategoryInfo[]; held: CategoryCount[] } = $props();
</script>

<div class="cats">
  {#each all as c (c.id)}
    {@const n = held.find((h) => h.category === c.id)?.fields}
    <span class:on={n !== undefined} title={n !== undefined ? `${c.label}: ${n} settings` : `${c.label}: not in this preset`}>
      <Icon name={categoryIcon(c.id)} size={15} />
    </span>
  {/each}
</div>

<style>
  .cats {
    display: flex;
    gap: 4px;
  }
  span {
    display: grid;
    place-items: center;
    width: 26px;
    height: 24px;
    color: var(--text-faint);
    border-radius: var(--radius);
    opacity: 0.45;
  }
  span.on {
    color: var(--text);
    background: var(--panel-raised);
    opacity: 1;
  }
</style>

<script lang="ts">
  import type { CategoryCount, CategoryInfo } from "#lib/api.ts";
  import { categoryIcon } from "#lib/labels.ts";
  import Icon from "./Icon.svelte";

  let { all, held }: { all: CategoryInfo[]; held: CategoryCount[] } = $props();
  const count = (id: string) => held.find((h) => h.category === id)?.fields;
</script>

<div class="cats">
  {#each all as c (c.id)}
    <span
      class={{ on: count(c.id) !== undefined }}
      title={count(c.id) !== undefined ? `${c.label}: ${count(c.id)} settings` : `${c.label}: not in this preset`}
    >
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

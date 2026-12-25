<script lang="ts">
  import type { Snippet } from "svelte";
  import type { IconName } from "$lib/icons";
  import Icon from "./Icon.svelte";

  let {
    title,
    icon,
    aside,
    flush = false,
    children,
  }: { title?: string; icon?: IconName; aside?: Snippet; flush?: boolean; children: Snippet } = $props();
</script>

<section>
  {#if title}
    <header>
      <h2>{#if icon}<Icon name={icon} size={18} />{/if}{title}</h2>
      {#if aside}<div class="aside">{@render aside()}</div>{/if}
    </header>
  {/if}
  <div class={["body", { flush }]}>{@render children()}</div>
</section>

<style>
  section {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    min-width: 0;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 45px;
    padding: 0 16px;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    font: 600 var(--fs-sm) / 1 var(--font-display);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-dim);
  }
  .aside {
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  .body {
    padding: 16px;
  }
  .body.flush {
    padding: 0;
  }
</style>

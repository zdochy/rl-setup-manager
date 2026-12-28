<script lang="ts">
  import { page } from "$app/state";
  import { nav } from "#lib/nav.ts";
  import Icon from "./Icon.svelte";
  import SnakePiece from "./SnakePiece.svelte";

  const version = __APP_VERSION__;
</script>

<nav>
  {#each nav as group (group.title)}
    <div class="group">{group.title}</div>
    {#each group.items.filter((i) => !i.hidden) as item (item.href)}
      <a href={item.href} class={{ active: page.url.pathname === item.href }} aria-current={page.url.pathname === item.href ? "page" : undefined}>
        <Icon name={item.icon} />
        <span>{item.label}</span>
      </a>
    {/each}
  {/each}
  <div class="coil"><SnakePiece x={1540} y={112} w={220} h={90} zoom={0.46} fade="sides" /></div>
  <div class="foot">v{version} · offline · no telemetry</div>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    padding: 16px 0;
    background: var(--panel);
    border-right: 1px solid var(--line);
  }
  .group {
    padding: 16px 20px 6px;
    font: 600 var(--fs-xs) / 1 var(--font-display);
    color: var(--text-faint);
  }
  a {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 38px;
    margin: 0 10px;
    padding: 0 10px;
    border-radius: var(--radius);
    color: var(--text-dim);
    font-weight: 500;
    text-decoration: none;
    transition: color var(--t-fast), background var(--t-fast);
  }
  a:hover,
  a.active {
    color: var(--text);
    background: var(--panel-raised);
  }
  a:focus-visible {
    outline: 2px solid var(--accent);
  }
  .coil {
    margin-top: auto;
    overflow: hidden;
    opacity: 0.38;
  }
  .foot {
    padding: 16px 20px 0;
    border-top: 1px solid var(--line);
    font-size: var(--fs-xs);
    color: var(--text-faint);
  }
</style>

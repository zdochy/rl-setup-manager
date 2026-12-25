<script lang="ts">
  import { page } from "$app/state";
  import { nav } from "$lib/nav";
  import Icon from "./Icon.svelte";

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
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--text-faint);
  }
  a {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 38px;
    padding: 0 20px;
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
  a.active::before {
    content: "";
    position: absolute;
    left: 0;
    top: 6px;
    bottom: 6px;
    width: 3px;
    background: var(--text);
    clip-path: polygon(0 0, 100% 4px, 100% 100%, 0 100%);
  }
  a:focus-visible {
    outline: 1px solid var(--text-dim);
    outline-offset: -1px;
  }
  .foot {
    margin-top: auto;
    padding: 16px 20px 0;
    border-top: 1px solid var(--line);
    font-size: var(--fs-xs);
    color: var(--text-faint);
  }
</style>

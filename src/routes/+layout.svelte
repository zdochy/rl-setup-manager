<script lang="ts">
  import "../app.css";
  import type { Snippet } from "svelte";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { accounts } from "#lib/app.svelte.ts";
  import { game } from "#lib/game.svelte.ts";
  import { titleFor } from "#lib/nav.ts";
  import { arcFor } from "#lib/pieces.ts";
  import SnakePiece from "#lib/components/SnakePiece.svelte";
  import Sidebar from "#lib/components/Sidebar.svelte";
  import TopBar from "#lib/components/TopBar.svelte";
  import AccountGate from "#lib/components/AccountGate.svelte";
  import AccountHint from "#lib/components/AccountHint.svelte";

  let { children }: { children: Snippet } = $props();

  onMount(() => {
    game.start();
    return () => game.stop();
  });

  // The account list can only be read while the game is closed.
  $effect(() => {
    if (game.state === "closed") accounts.load();
  });
  const part = $derived(arcFor(page.url.pathname));
</script>

<div class="app">
  <div class="brand"><img src="/snake/head.svg" alt="" width="34" height="34" /><span>RL Setup Manager</span></div>
  <TopBar title={titleFor(page.url.pathname)} />
  <Sidebar />
  <main>
    {#if accounts.needsChoice}
      <AccountGate />
    {:else}
      <AccountHint />
      {@render children()}
      {#if page.url.pathname !== "/"}<div class="tail"><SnakePiece x={part.x} y={part.y} w={420} h={90} zoom={0.6} fade="sides" /></div>{/if}
    {/if}
  </main>
</div>

<style>
  .app {
    display: grid;
    grid-template-columns: 220px 1fr;
    grid-template-rows: 48px 1fr;
    height: 100vh;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 20px;
    background: var(--panel);
    border-right: 1px solid var(--line);
    border-bottom: 1px solid var(--line);
    font: 600 var(--fs-md) / 1 var(--font-display);
  }
  .brand img {
    display: block;
  }
  .tail {
    display: flex;
    justify-content: flex-end;
    margin: auto -28px -24px 0;
    overflow: hidden;
    opacity: 0.38;
  }
  main {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 20px;
    min-width: 0;
    padding: 24px 28px;
    overflow-y: auto;
  }
</style>

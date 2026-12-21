<script lang="ts">
  import EmptyState from "$lib/components/EmptyState.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import Panel from "$lib/components/Panel.svelte";
</script>

<PageHeader title="Pro presets" lead="Settings of pro players, with the date each value was read." />

<Panel>
  <EmptyState icon="pro" title="Catalog not downloaded yet">
    The catalog comes from this project's GitHub repository and nowhere else.
  </EmptyState>
</Panel>

<p class="credit">Player settings from Liquipedia, licensed CC BY-SA 3.0.</p>

<style>
  .credit {
    margin: 0;
    font-size: var(--fs-xs);
    color: var(--text-faint);
  }
</style>

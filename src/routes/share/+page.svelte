<script lang="ts">
  import EmptyState from "$lib/components/EmptyState.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import Panel from "$lib/components/Panel.svelte";
</script>

<PageHeader title="Share & import" lead="A code holds settings and nothing else. No account, no server." />

<div class="two">
  <Panel title="Create a code" icon="share">
    <EmptyState icon="presets" title="No preset to share">Save a preset first, then pick it here.</EmptyState>
  </Panel>
  <Panel title="Import a code" icon="import">
    <EmptyState icon="import" title="Not available yet">Pasted codes will be size-limited and checked field by field before anything is saved.</EmptyState>
  </Panel>
</div>

<style>
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 20px;
    align-items: start;
  }
</style>

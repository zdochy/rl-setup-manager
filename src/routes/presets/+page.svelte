<script lang="ts">
  import Button from "$lib/components/Button.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import Panel from "$lib/components/Panel.svelte";
</script>

<PageHeader title="My presets" lead="Apply a preset whole, or mix categories from several.">
  {#snippet actions()}
    <Button icon="import" disabled title="Share codes are not supported yet">Import code</Button>
    <Button variant="primary" icon="plus" disabled title="Available once game files can be read">Save current setup</Button>
  {/snippet}
</PageHeader>

<Panel>
  <EmptyState icon="presets" title="No presets yet">Presets you save or import will be listed here.</EmptyState>
</Panel>

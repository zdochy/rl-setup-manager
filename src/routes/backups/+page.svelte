<script lang="ts">
  import Button from "$lib/components/Button.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import Panel from "$lib/components/Panel.svelte";
</script>

<PageHeader title="Backups" lead="Taken before every apply. Kept on this PC only.">
  {#snippet actions()}
    <Button icon="plus" disabled title="Available once game files can be read">Back up now</Button>
  {/snippet}
</PageHeader>

<Panel>
  <EmptyState icon="backup" title="No backups yet">A backup of your settings files is taken before the first change.</EmptyState>
</Panel>

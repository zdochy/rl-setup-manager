<script lang="ts">
  import Button from "$lib/components/Button.svelte";
  import EmptyState from "$lib/components/EmptyState.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import Panel from "$lib/components/Panel.svelte";
</script>

<PageHeader title="Current setup" lead="What your game uses right now. Nothing is written until you apply.">
  {#snippet actions()}
    <Button icon="plus" disabled title="Available once game files can be read">Save as preset</Button>
    <Button variant="primary" disabled title="Available once game files can be read">Browse presets</Button>
  {/snippet}
</PageHeader>

<Panel title="Camera" icon="camera">
  <EmptyState icon="camera" title="Game files not read yet">
    This early build does not read or change any game file. Your camera, controls and video settings will show here.
  </EmptyState>
</Panel>

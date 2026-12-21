<script lang="ts">
  import EmptyState from "$lib/components/EmptyState.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import Panel from "$lib/components/Panel.svelte";
</script>

<PageHeader title="Bindings" lead="What each button and key does, on a drawing of your controller or keyboard." />

<Panel>
  <EmptyState icon="controller" title="No bindings to show">Bindings appear once your game files can be read.</EmptyState>
</Panel>

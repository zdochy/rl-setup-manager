<script lang="ts">
  import EmptyState from "$lib/components/EmptyState.svelte";
  import PageHeader from "$lib/components/PageHeader.svelte";
  import Panel from "$lib/components/Panel.svelte";
</script>

<PageHeader title="Featured" lead="Presets picked by the maintainer." />

<Panel>
  <EmptyState icon="featured" title="Nothing featured yet">Featured presets arrive with the catalog.</EmptyState>
</Panel>

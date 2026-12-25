<script lang="ts">
  import Icon from "./Icon.svelte";

  type Option = { value: string | null; label: string; hint?: string };
  let {
    options,
    value = $bindable(),
    label,
  }: { options: Option[]; value?: string | null; label: string } = $props();

  let open = $state(false);
  const chosen = $derived(options.find((o) => o.value === (value ?? null)) ?? options[0]);

  function pick(o: Option) {
    value = o.value;
    open = false;
  }
  function keydown(e: KeyboardEvent) {
    if (e.key === "Escape" && open) {
      open = false;
      e.stopPropagation();
    }
  }
  function focusout(e: FocusEvent) {
    if (!(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node | null)) open = false;
  }
</script>

<div class="select" onkeydown={keydown} onfocusout={focusout} role="presentation">
  <button
    type="button"
    class="trigger"
    class:open
    class:keep={chosen.value === null}
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-label={label}
    onclick={() => (open = !open)}
  >
    <span class="text">{chosen.label}</span>
    <Icon name="down" size={14} />
  </button>
  {#if open}
    <ul role="listbox" aria-label={label}>
      {#each options as o (o.value)}
        <li role="option" aria-selected={o.value === value}>
          <button type="button" class:on={o.value === value} class:keep={o.value === null} onclick={() => pick(o)}>
            <span class="text">{o.label}</span>
            {#if o.hint}<span class="hint">{o.hint}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .select {
    position: relative;
    width: 196px;
  }
  .trigger {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    width: 100%;
    height: 30px;
    padding: 0 8px 0 10px;
    font: inherit;
    font-size: var(--fs-xs);
    font-weight: 500;
    color: var(--text);
    background: var(--panel-raised);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    cursor: pointer;
    transition: border-color var(--t-fast);
  }
  .trigger:hover,
  .trigger.open {
    border-color: var(--line-strong);
  }
  .trigger:focus-visible,
  li button:focus-visible {
    outline: 1px solid var(--text-dim);
    outline-offset: 2px;
  }
  .keep {
    color: var(--text-faint);
  }
  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  ul {
    position: absolute;
    z-index: 5;
    top: 34px;
    right: 0;
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    box-shadow: var(--shadow-pop);
  }
  li button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    width: 100%;
    height: 34px;
    padding: 0 12px;
    font: inherit;
    font-size: var(--fs-xs);
    color: var(--text);
    background: none;
    border: 0;
    border-bottom: 1px solid var(--line-soft);
    cursor: pointer;
  }
  li:last-child button {
    border-bottom: 0;
  }
  li button:hover,
  li button.on {
    background: var(--panel-raised);
  }
  li button.keep {
    color: var(--text-dim);
  }
  .hint {
    color: var(--text-faint);
  }
</style>

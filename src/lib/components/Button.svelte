<script lang="ts">
  import type { Snippet } from "svelte";
  import type { IconName } from "#lib/icons.ts";
  import Icon from "./Icon.svelte";

  let {
    variant = "secondary",
    type = "button",
    icon,
    disabled = false,
    title,
    onclick,
    children,
  }: {
    variant?: "primary" | "secondary" | "ghost" | "danger";
    type?: "button" | "submit";
    icon?: IconName;
    disabled?: boolean;
    title?: string;
    onclick?: () => void;
    children: Snippet;
  } = $props();
</script>

<button class={variant} {type} {disabled} {title} {onclick}>
  {#if icon}<Icon name={icon} size={16} />{/if}
  {@render children()}
</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 34px;
    padding: 0 16px;
    font: 600 var(--fs-sm) / 1 var(--font-display);
    white-space: nowrap;
    color: var(--text);
    background: transparent;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    cursor: pointer;
    transition: background var(--t-fast), border-color var(--t-fast), color var(--t-fast);
  }
  button:hover:not(:disabled) {
    background: var(--panel-raised);
  }
  button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .primary {
    padding: 0 20px;
    color: var(--on-accent);
    background: var(--accent);
    border-color: var(--accent);
  }
  .primary:hover:not(:disabled) {
    background: var(--accent-hover);
    border-color: var(--accent-hover);
  }
  .ghost {
    padding: 0 10px;
    color: var(--text-dim);
    border-color: transparent;
  }
  .danger {
    color: var(--danger);
    border-color: var(--danger-line);
  }
  button:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
</style>

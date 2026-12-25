import type { IconName } from "./icons";

export type NavItem = { href: string; label: string; icon: IconName; hidden?: boolean };
export type NavGroup = { title: string; items: NavItem[] };

export const nav: NavGroup[] = [
  {
    title: "Library",
    items: [
      { href: "/", label: "Home", icon: "home" },
      { href: "/presets", label: "My presets", icon: "presets" },
      { href: "/pros", label: "Pro presets", icon: "pro" },
      // Later: a curated list. The page exists but stays out of the sidebar until it has data.
      { href: "/featured", label: "Featured", icon: "featured", hidden: true },
    ],
  },
  {
    title: "Tools",
    items: [
      { href: "/share", label: "Share & import", icon: "share" },
      { href: "/bindings", label: "Bindings", icon: "controller" },
      { href: "/backups", label: "Backups", icon: "backup" },
    ],
  },
];

export function titleFor(path: string): string {
  for (const group of nav) {
    const item = group.items.find((i) => i.href === path);
    if (item) return item.label;
  }
  return "";
}

// What the pages share: the look of a panel and of its choices.
export const panel = "rounded-lg border border-border bg-surface px-5 py-4 flex flex-col gap-3";
export const heading = "text-[0.72rem] font-semibold tracking-[0.08em] uppercase text-text-muted/80";
export const choice = (on: boolean) =>
  `flex-1 px-4 py-2.5 rounded border text-[0.85rem] transition-colors ${on ? "border-primary bg-primary/10 text-text-bright font-semibold" : "border-border text-text hover:border-primary/60"}`;

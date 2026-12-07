import type { ReactNode } from "react";

interface ActionBarProps {
  summary: ReactNode;
  actions: ReactNode;
}

export function ActionBar({ summary, actions }: ActionBarProps) {
  return (
    <footer className="h-[56px] shrink-0 border-t border-[var(--border-hairline)] bg-[var(--surface-panel)] px-5 flex items-center justify-between gap-4">
      <div className="min-w-0 flex-1 text-xs text-[var(--ink-muted)] truncate flex items-center gap-2">
        {summary}
      </div>
      <div className="shrink-0 flex items-center gap-2.5">{actions}</div>
    </footer>
  );
}

import type { ReactNode } from "react";

interface CheckboxCardProps {
  checked: boolean;
  disabled?: boolean;
  onChange: (checked: boolean) => void;
  title: string;
  description?: string;
  badge?: ReactNode;
  trailingTag?: string;
  tone?: "default" | "warn";
  variant?: "card" | "row";
}

export function CheckboxCard({
  checked,
  disabled = false,
  onChange,
  title,
  description,
  badge,
  trailingTag,
  tone = "default",
  variant = "card",
}: CheckboxCardProps) {
  const isWarn = tone === "warn";

  if (variant === "row") {
    return (
      <label
        className={`flex items-center justify-between gap-3 px-4 py-3 transition select-none ${
          disabled ? "opacity-55 cursor-not-allowed" : "cursor-pointer hover:bg-[var(--surface-subtle)]"
        }`}
      >
        <div className="flex items-start gap-2.5 min-w-0">
          <input
            type="checkbox"
            checked={checked}
            disabled={disabled}
            onChange={(e) => onChange(e.target.checked)}
            className={`cw-checkbox mt-0.5 ${isWarn ? "cw-checkbox-warn" : ""}`}
          />
          <div className="min-w-0">
            <div className="flex items-center gap-2 flex-wrap">
              <span
                className={`text-[13px] font-medium ${
                  isWarn ? "text-[var(--status-warn)]" : "text-[var(--ink-primary)]"
                }`}
              >
                {title}
              </span>
              {badge}
            </div>
            {description && (
              <p className="text-[11px] text-[var(--ink-muted)] mt-0.5 leading-snug">{description}</p>
            )}
          </div>
        </div>
        {trailingTag && (
          <span
            title={trailingTag}
            className="shrink-0 max-w-[330px] truncate px-2 py-0.5 rounded-md border border-[var(--border-hairline)] bg-[var(--surface-well)] text-[11px] font-mono-tabular text-[var(--ink-secondary)]"
          >
            {trailingTag}
          </span>
        )}
      </label>
    );
  }

  return (
    <label
      className={`flex items-center gap-2.5 min-h-[44px] px-3.5 py-2.5 rounded-xl border transition select-none ${
        disabled ? "opacity-55 cursor-not-allowed" : "cursor-pointer"
      } ${
        isWarn
          ? checked
            ? "border-[var(--status-warn-border)] bg-[var(--status-warn-soft)]"
            : "border-[var(--status-warn-border)] bg-[var(--surface-panel)] hover:bg-[var(--status-warn-soft)]"
          : checked
            ? "border-[var(--accent-border)] bg-[var(--surface-panel)]"
            : "border-[var(--border-hairline)] bg-[var(--surface-panel)] hover:border-[var(--border-strong)]"
      }`}
    >
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
        className={`cw-checkbox ${isWarn ? "cw-checkbox-warn" : ""}`}
      />
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2 flex-wrap">
          <span
            className={`text-xs font-medium leading-snug ${
              isWarn ? "text-[var(--status-warn)]" : "text-[var(--ink-primary)]"
            }`}
          >
            {title}
          </span>
          {badge}
        </div>
        {description && (
          <p className="text-[11px] text-[var(--ink-muted)] mt-0.5 leading-snug">{description}</p>
        )}
      </div>
    </label>
  );
}

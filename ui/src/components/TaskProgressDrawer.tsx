import { useEffect, useState, type ReactNode } from "react";
import { t } from "../i18n";
import type { DeploymentStepEvent, Language, StructuredError } from "../types";
import { AlertIcon, CheckIcon, ChevronDownIcon } from "./Icons";

interface TaskProgressDrawerProps {
  lang: Language;
  busy: boolean;
  steps: DeploymentStepEvent[];
  stepLabels?: readonly string[];
  successContent?: ReactNode;
  error: StructuredError | null;
}

export function TaskProgressDrawer({
  lang,
  busy,
  steps,
  stepLabels,
  successContent,
  error,
}: TaskProgressDrawerProps) {
  const s = t(lang);
  const [expanded, setExpanded] = useState(true);

  useEffect(() => {
    if (busy || error || successContent) {
      setExpanded(true);
    }
  }, [busy, error, successContent]);

  const hasContent = steps.length > 0 || Boolean(successContent) || Boolean(error);
  if (!hasContent) return null;

  const latest = steps[steps.length - 1] ?? null;
  const activeStep = latest?.step ?? 0;

  return (
    <section className="shrink-0 border-t border-[var(--border-hairline)] bg-[var(--surface-subtle)] px-5 py-2.5">
      {/* Header strip: Stepper (if provided) or status summary + collapse toggle */}
      <div className="flex items-center justify-between gap-3">
        {stepLabels && stepLabels.length > 0 ? (
          <div className="flex items-center gap-1.5 overflow-x-auto min-w-0 py-0.5">
            {stepLabels.map((label, idx) => {
              const stepNum = idx + 1;
              const isDone = Boolean(successContent) || (!error && activeStep > stepNum);
              const isCurrent = !successContent && activeStep === stepNum;
              const isFailed = Boolean(error) && isCurrent;

              let pillClass =
                "bg-[var(--surface-well)] text-[var(--ink-muted)] border-[var(--border-hairline)]";
              if (isDone) {
                pillClass =
                  "bg-[var(--status-success-soft)] text-[var(--status-success)] border-[var(--status-success-border)]";
              } else if (isFailed) {
                pillClass =
                  "bg-[var(--status-danger-soft)] text-[var(--status-danger)] border-[var(--status-danger-border)] font-semibold";
              } else if (isCurrent) {
                pillClass =
                  "bg-[var(--accent)] text-white border-[var(--accent)] font-semibold";
              }

              return (
                <div key={label} className="flex items-center gap-1.5 shrink-0">
                  <span
                    className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-md border text-[11px] whitespace-nowrap ${pillClass}`}
                  >
                    <span className="font-mono-tabular">{stepNum}</span>
                    <span>{label}</span>
                  </span>
                  {idx < stepLabels.length - 1 && (
                    <span className="text-[11px] text-[var(--ink-muted)]/60 select-none">→</span>
                  )}
                </div>
              );
            })}
          </div>
        ) : (
          <div className="flex items-center gap-2 text-xs min-w-0">
            <span
              className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-md text-[11px] font-medium ${
                error
                  ? "bg-[var(--status-danger-soft)] text-[var(--status-danger)]"
                  : successContent
                    ? "bg-[var(--status-success-soft)] text-[var(--status-success)]"
                    : "bg-[var(--accent-soft)] text-[var(--accent)]"
              }`}
            >
              {error ? s.drawerFailed : successContent ? s.drawerDone : s.drawerRunning}
            </span>
            {latest && (
              <span className="font-mono-tabular text-[var(--ink-secondary)] truncate">
                [{latest.step}/{latest.total_steps}] {latest.message}
              </span>
            )}
          </div>
        )}

        <button
          type="button"
          onClick={() => setExpanded((v) => !v)}
          className="shrink-0 inline-flex items-center gap-1 text-[11px] font-medium text-[var(--ink-muted)] hover:text-[var(--ink-primary)] transition px-1.5 py-0.5 rounded"
        >
          <span>{expanded ? s.drawerCollapse : s.drawerExpand}</span>
          <ChevronDownIcon
            className={`w-3.5 h-3.5 transition-transform ${expanded ? "rotate-0" : "rotate-180"}`}
          />
        </button>
      </div>

      {/* Collapsed single-line telemetry */}
      {!expanded && latest && (
        <div className="mt-1.5 px-2.5 py-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] font-mono-tabular text-[11px] text-[var(--ink-secondary)] truncate">
          [{latest.step}/{latest.total_steps}] {latest.message}
          {latest.progress_pct !== null ? ` · ${latest.progress_pct}%` : ""}
        </div>
      )}

      {/* Expanded step logs + Result + Error */}
      {expanded && (
        <div className="mt-2 space-y-2">
          {steps.length > 0 && (
            <div className="cw-scroll max-h-[116px] overflow-y-auto rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] px-3 py-2 space-y-1 font-mono-tabular text-[11px]">
              {steps.map((ev, idx) => (
                <div key={idx} className="flex items-start gap-2 leading-relaxed">
                  <span className="shrink-0 px-1.5 py-0.2 rounded bg-[var(--surface-well)] text-[var(--ink-muted)]">
                    [{ev.step}/{ev.total_steps}]
                  </span>
                  <span className="text-[var(--ink-primary)] break-all">
                    {ev.message}
                    {ev.progress_pct !== null ? ` · ${ev.progress_pct}%` : ""}
                  </span>
                </div>
              ))}
            </div>
          )}

          {successContent && (
            <div className="rounded-lg border border-[var(--status-success-border)] bg-[var(--status-success-soft)] px-3 py-2 text-xs flex items-start gap-2">
              <CheckIcon className="w-4 h-4 text-[var(--status-success)] mt-0.5 shrink-0" />
              <div className="min-w-0 flex-1 space-y-0.5">{successContent}</div>
            </div>
          )}

          {error && (
            <div className="rounded-lg border border-[var(--status-danger-border)] bg-[var(--status-danger-soft)] px-3 py-2 text-xs flex items-start gap-2">
              <AlertIcon className="w-4 h-4 text-[var(--status-danger)] mt-0.5 shrink-0" />
              <div className="min-w-0 flex-1 space-y-0.5">
                <div className="font-semibold text-[var(--status-danger)] break-words">
                  [{error.code}] {error.message}
                </div>
                {error.hresult && (
                  <div className="font-mono-tabular text-[11px] text-[var(--status-danger)]">
                    HRESULT: {error.hresult}
                  </div>
                )}
                {error.hint && (
                  <div className="text-[var(--ink-primary)] leading-snug">{error.hint}</div>
                )}
              </div>
            </div>
          )}
        </div>
      )}
    </section>
  );
}

import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { t } from "../i18n";
import {
  formatBytes,
  type DownloadProgressEvent,
  type DownloadRequest,
  type DownloadResult,
  type Language,
  type StructuredError,
} from "../types";
import { ActionBar } from "./ActionBar";
import { CheckboxCard } from "./CheckboxCard";
import {
  AlertIcon,
  ArrowRightIcon,
  CheckIcon,
  DownloadIcon,
  FolderIcon,
  SlidersIcon,
} from "./Icons";

interface Props {
  hostArch: string;
  initialArch: string | null;
  defaultOutDir: string;
  lang: Language;
  busy: boolean;
  progress: DownloadProgressEvent | null;
  result: DownloadResult | null;
  error: StructuredError | null;
  onStartDownload: (req: DownloadRequest) => Promise<void>;
  onCancelDownload: () => Promise<void>;
  onGoToInstall: () => void;
}

export function DownloadView({
  hostArch,
  initialArch,
  defaultOutDir,
  lang,
  busy,
  progress,
  result,
  error,
  onStartDownload,
  onCancelDownload,
  onGoToInstall,
}: Props) {
  const s = t(lang);
  const recommendedArch = hostArch === "arm64" ? "arm64" : "x64";
  const [arch, setArch] = useState<"x64" | "arm64">(
    initialArch === "arm64" || initialArch === "x64" ? initialArch : recommendedArch,
  );
  const [outDir, setOutDir] = useState(defaultOutDir);
  const [force, setForce] = useState(false);

  const isComplete = !busy && result !== null;

  const pickOutDir = async () => {
    const dir = await open({ directory: true, multiple: false, defaultPath: outDir });
    if (typeof dir === "string") setOutDir(dir);
  };

  const pct = isComplete
    ? 100
    : progress && progress.total_bytes && progress.total_bytes > 0
      ? Math.min(100, (progress.downloaded_bytes / progress.total_bytes) * 100)
      : null;

  const etaSeconds =
    !isComplete &&
    progress &&
    progress.total_bytes &&
    progress.total_bytes > progress.downloaded_bytes &&
    progress.speed_bytes_per_sec > 0
      ? Math.ceil((progress.total_bytes - progress.downloaded_bytes) / progress.speed_bytes_per_sec)
      : null;

  const phaseText = isComplete
    ? s.downloadPhaseDone
    : !progress
      ? "—"
      : progress.phase === "verify"
        ? s.downloadPhaseVerifying
        : progress.phase === "license"
          ? s.downloadPhaseLicense
          : s.downloadPhaseDownloading;

  const sourceDisplay = `persistent.oaistatic.com/codex-app-prod/ChatGPT-${arch}.msix`;
  const targetName = `ChatGPT-${arch}.msix`;

  return (
    <div className="flex-1 min-h-0 flex flex-col overflow-hidden">
      <div className="flex-1 min-h-0 overflow-y-auto cw-scroll px-6 py-5 space-y-4">
        {/* Page Header */}
        <div>
          <h2 className="text-[18px] font-semibold tracking-tight text-[var(--ink-primary)]">
            {s.downloadTitle}
          </h2>
          <p className="text-xs text-[var(--ink-muted)] mt-1">{s.downloadDesc}</p>
        </div>

        {/* Card 1: Download Configuration */}
        <section className="rounded-2xl border border-[var(--border-hairline)] bg-[var(--surface-panel)] p-4 space-y-4">
          <div className="flex items-center gap-2 text-xs font-semibold text-[var(--ink-primary)]">
            <SlidersIcon className="w-4 h-4 text-[var(--accent)]" />
            <span>{s.downloadConfigTitle}</span>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            {/* Architecture Segmented Control */}
            <div className="space-y-1.5">
              <div className="text-[11px] font-medium text-[var(--ink-muted)]">{s.downloadArch}</div>
              <div className="grid grid-cols-2 rounded-xl border border-[var(--border-hairline)] bg-[var(--surface-well)] p-1 gap-1">
                {(["x64", "arm64"] as const).map((item) => {
                  const active = arch === item;
                  const isRecommended = item === recommendedArch;
                  return (
                    <button
                      key={item}
                      type="button"
                      disabled={busy}
                      onClick={() => setArch(item)}
                      className={`px-3 py-1.5 rounded-lg text-xs font-medium transition truncate ${
                        active
                          ? "bg-[var(--surface-panel)] text-[var(--ink-primary)] border border-[var(--accent-border)] shadow-[0_1px_2px_rgba(0,0,0,0.04)]"
                          : "text-[var(--ink-muted)] border border-transparent hover:text-[var(--ink-primary)]"
                      }`}
                    >
                      <span className="font-mono-tabular font-semibold">{item}</span>
                      {isRecommended && (
                        <span className="ml-1 text-[11px] font-normal text-[var(--ink-muted)]">
                          ({s.downloadArchRecommended})
                        </span>
                      )}
                    </button>
                  );
                })}
              </div>
            </div>

            {/* Output Directory Picker */}
            <div className="space-y-1.5 min-w-0">
              <div className="text-[11px] font-medium text-[var(--ink-muted)]">{s.downloadOutDir}</div>
              <div className="flex items-center gap-2 min-w-0">
                <div
                  title={outDir}
                  className="h-[38px] px-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--surface-well)] flex items-center flex-1 min-w-0 text-[11px] font-mono-tabular text-[var(--ink-secondary)] truncate select-text"
                >
                  <span className="truncate">{outDir}</span>
                </div>
                <button
                  type="button"
                  disabled={busy}
                  onClick={pickOutDir}
                  className="shrink-0 h-[38px] inline-flex items-center gap-1.5 px-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--surface-panel)] hover:bg-[var(--surface-well)] text-xs font-medium text-[var(--ink-primary)] disabled:opacity-50 transition"
                >
                  <FolderIcon className="w-3.5 h-3.5 text-[var(--ink-secondary)]" />
                  <span>{s.downloadChangeDir}</span>
                </button>
              </div>
            </div>
          </div>

          <div className="space-y-1.5 min-w-0">
            <div className="text-[11px] font-medium text-[var(--ink-muted)]">
              {s.downloadSourceLabel}
            </div>
            <div
              title={`https://${sourceDisplay}`}
              className="h-[34px] px-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--surface-well)] flex items-center text-[11px] font-mono-tabular text-[var(--ink-secondary)] truncate select-text"
            >
              {sourceDisplay}
            </div>
          </div>

          <div className="pt-2 border-t border-[var(--border-hairline)]">
            <CheckboxCard
              checked={force}
              disabled={busy}
              onChange={setForce}
              title={s.downloadForce}
            />
          </div>
        </section>

        {/* Card 2: Live Download Telemetry */}
        {progress && (
          <section className="rounded-2xl border border-[var(--border-hairline)] bg-[var(--surface-panel)] p-4 space-y-3.5">
            <div className="flex items-center justify-between gap-3">
              <div className="flex items-center gap-2 min-w-0">
                <DownloadIcon className="w-4 h-4 text-[var(--accent)] shrink-0" />
                <span className="text-[13px] font-semibold font-mono-tabular text-[var(--ink-primary)] truncate">
                  {progress.file}
                </span>
                {isComplete && result && (
                  <span className="px-2 py-0.5 rounded-md border border-[var(--border-hairline)] bg-[var(--surface-well)] text-[11px] font-mono-tabular text-[var(--ink-secondary)] shrink-0">
                    v{result.version}
                  </span>
                )}
              </div>
              <span className="text-sm font-semibold font-mono-tabular text-[var(--accent)] shrink-0">
                {pct !== null ? `${pct.toFixed(1)}%` : "…"}
              </span>
            </div>

            <div className="h-2 rounded-full bg-[var(--surface-well)] overflow-hidden">
              <div
                className="h-full rounded-full bg-[var(--accent)] transition-all duration-150"
                style={{ width: `${pct ?? 0}%` }}
              />
            </div>

            <div className="grid grid-cols-2 sm:grid-cols-4 gap-2.5">
              <div className="rounded-xl border border-[var(--border-hairline)]/75 bg-[var(--surface-subtle)] px-3 py-2">
                <div className="text-[11px] text-[var(--ink-muted)]">{s.downloadDownloaded}</div>
                <div className="text-xs font-mono-tabular font-semibold text-[var(--ink-primary)] mt-0.5">
                  {isComplete && result
                    ? `${formatBytes(result.size_bytes)} / ${formatBytes(result.size_bytes)}`
                    : `${formatBytes(progress.downloaded_bytes)}${
                        progress.total_bytes ? ` / ${formatBytes(progress.total_bytes)}` : ""
                      }`}
                </div>
              </div>

              <div className="rounded-xl border border-[var(--border-hairline)]/75 bg-[var(--surface-subtle)] px-3 py-2">
                <div className="text-[11px] text-[var(--ink-muted)]">{s.downloadSpeed}</div>
                <div className="text-xs font-mono-tabular font-semibold text-[var(--ink-primary)] mt-0.5">
                  {!isComplete && progress.speed_bytes_per_sec > 0
                    ? `${formatBytes(progress.speed_bytes_per_sec)}/s`
                    : "—"}
                </div>
              </div>

              <div className="rounded-xl border border-[var(--border-hairline)]/75 bg-[var(--surface-subtle)] px-3 py-2">
                <div className="text-[11px] text-[var(--ink-muted)]">{s.downloadEta}</div>
                <div className="text-xs font-mono-tabular font-semibold text-[var(--ink-primary)] mt-0.5">
                  {etaSeconds !== null ? `${etaSeconds}s` : "—"}
                </div>
              </div>

              <div className="rounded-xl border border-[var(--border-hairline)]/75 bg-[var(--surface-subtle)] px-3 py-2">
                <div className="text-[11px] text-[var(--ink-muted)]">{s.downloadPhase}</div>
                <div
                  className={`text-xs font-medium mt-0.5 truncate ${
                    isComplete ? "text-[var(--status-success)]" : "text-[var(--accent)]"
                  }`}
                >
                  {phaseText}
                </div>
              </div>
            </div>
          </section>
        )}

        {/* Card 3: Verified Result Banner + Go to Install Handoff */}
        {result && (
          <section className="rounded-2xl border border-[var(--status-success-border)] bg-[var(--status-success-soft)] p-4 flex items-center justify-between gap-4">
            <div className="flex items-start gap-3 min-w-0">
              <div className="w-8 h-8 rounded-full bg-[var(--status-success)]/15 text-[var(--status-success)] flex items-center justify-center shrink-0 mt-0.5">
                <CheckIcon className="w-4 h-4" />
              </div>
              <div className="min-w-0 space-y-1">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="px-2 py-0.5 rounded-md bg-[var(--status-success)] text-[var(--on-accent)] text-[11px] font-semibold">
                    {result.reused ? s.downloadReused : s.downloadSuccess}
                  </span>
                  <span className="text-xs font-semibold font-mono-tabular text-[var(--ink-primary)]">
                    ChatGPT v{result.version} ({result.arch}) · {formatBytes(result.size_bytes)}
                  </span>
                </div>
                <div className="text-[11px] font-mono-tabular text-[var(--ink-secondary)] break-all select-text">
                  {result.msix_path}
                </div>
                <div className="text-[11px] font-mono-tabular text-[var(--ink-secondary)] break-all select-text">
                  {result.license_path}
                </div>
              </div>
            </div>

            <button
              type="button"
              onClick={onGoToInstall}
              className="shrink-0 inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--status-success-border)] bg-[var(--surface-panel)] hover:bg-[var(--surface-subtle)] text-xs font-semibold text-[var(--status-success)] transition whitespace-nowrap"
            >
              <span>{s.downloadGoToInstall}</span>
              <ArrowRightIcon className="w-3.5 h-3.5" />
            </button>
          </section>
        )}

        {/* Card 4: Error */}
        {error && (
          <section className="rounded-2xl border border-[var(--status-danger-border)] bg-[var(--status-danger-soft)] p-4 text-xs flex items-start gap-2.5">
            <AlertIcon className="w-4 h-4 text-[var(--status-danger)] shrink-0 mt-0.5" />
            <div className="space-y-1 min-w-0">
              <div className="font-semibold text-[var(--status-danger)]">
                [{error.code}] {error.message}
              </div>
              {error.hresult && (
                <div className="font-mono-tabular text-[var(--status-danger)]">
                  HRESULT: {error.hresult}
                </div>
              )}
              {error.hint && <div className="text-[var(--ink-primary)]">{error.hint}</div>}
            </div>
          </section>
        )}
      </div>

      {/* Sticky Bottom Action Bar */}
      <ActionBar
        summary={
          <span className="truncate">
            {s.downloadTargetPrefix}:{" "}
            <strong className="font-mono-tabular text-[var(--ink-primary)]">
              {outDir}\{targetName}
            </strong>
          </span>
        }
        actions={
          <>
            {busy && (
              <button
                type="button"
                onClick={onCancelDownload}
                className="px-3.5 py-2 rounded-xl text-xs font-semibold border border-[var(--status-danger-border)] bg-[var(--surface-panel)] text-[var(--status-danger)] hover:bg-[var(--status-danger-soft)] transition"
              >
                {s.downloadCancelBtn}
              </button>
            )}
            <button
              type="button"
              disabled={busy}
              onClick={() => onStartDownload({ arch, out_dir: outDir, force })}
              className="inline-flex items-center gap-2 px-4 py-2 rounded-xl text-xs font-semibold bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-[var(--on-accent)] disabled:opacity-45 disabled:cursor-not-allowed transition shadow-[0_1px_2px_rgba(0,0,0,0.08)]"
            >
              <DownloadIcon className="w-4 h-4" />
              <span>{s.downloadBtn}</span>
            </button>
          </>
        }
      />
    </div>
  );
}

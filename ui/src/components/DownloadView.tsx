import React from "react";
import { t } from "../i18n";
import {
  DownloadProgressEvent,
  DownloadResult,
  Language,
  StructuredError,
} from "../types";
import { IconDownload, IconFolder, IconShieldCheck } from "./Icons";

interface Props {
  lang: Language;
  arch: "x64" | "arm64";
  onChangeArch: (a: "x64" | "arm64") => void;
  outDir: string;
  onBrowseDir: () => void;
  force: boolean;
  onToggleForce: (v: boolean) => void;
  downloading: boolean;
  onStart: () => void;
  onCancel: () => void;
  msixProgress: DownloadProgressEvent | null;
  licenseProgress: DownloadProgressEvent | null;
  result: DownloadResult | null;
  error: StructuredError | null;
  onUseInInstall: (msixPath: string) => void;
}

function fmtMb(bytes: number): string {
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export const DownloadView: React.FC<Props> = ({
  lang,
  arch,
  onChangeArch,
  outDir,
  onBrowseDir,
  force,
  onToggleForce,
  downloading,
  onStart,
  onCancel,
  msixProgress,
  licenseProgress,
  result,
  error,
  onUseInInstall,
}) => {
  const dict = t(lang);
  const msixPct =
    msixProgress?.total_bytes && msixProgress.total_bytes > 0
      ? Math.min(100, Math.round((msixProgress.downloaded_bytes * 100) / msixProgress.total_bytes))
      : result
      ? 100
      : 0;
  const licPct =
    licenseProgress?.total_bytes && licenseProgress.total_bytes > 0
      ? Math.min(100, Math.round((licenseProgress.downloaded_bytes * 100) / licenseProgress.total_bytes))
      : result
      ? 100
      : 0;

  return (
    <div className="flex flex-col justify-between h-full gap-4">
      <div>
        <h1 className="text-base font-bold text-zinc-900 dark:text-zinc-100">{dict.dlTitle}</h1>
        <p className="text-xs text-zinc-500 dark:text-zinc-400 mt-1">{dict.dlSubtitle}</p>
      </div>

      {/* Settings Card */}
      <div className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-zinc-50/70 dark:bg-zinc-950/30 p-4 space-y-3.5">
        <div className="flex items-center justify-between gap-4">
          <span className="text-xs font-semibold text-zinc-700 dark:text-zinc-300">
            {dict.dlArch}
          </span>
          <div className="inline-flex rounded-lg border border-zinc-200 dark:border-zinc-700 bg-white dark:bg-zinc-900 p-0.5">
            {(["x64", "arm64"] as const).map((a) => (
              <button
                key={a}
                type="button"
                disabled={downloading}
                onClick={() => onChangeArch(a)}
                className={`px-4 py-1 rounded-md text-xs font-mono-tech font-medium transition-colors cursor-pointer ${
                  arch === a
                    ? "bg-[#10A37F] text-white"
                    : "text-zinc-600 dark:text-zinc-400 hover:text-zinc-900 dark:hover:text-zinc-100"
                }`}
              >
                {a}
              </button>
            ))}
          </div>
        </div>

        <div className="flex items-center justify-between gap-3">
          <span className="text-xs font-semibold text-zinc-700 dark:text-zinc-300 shrink-0">
            {dict.dlOutDir}
          </span>
          <div className="flex items-center gap-2 min-w-0 flex-1 justify-end">
            <span className="font-mono-tech text-xs px-2.5 py-1.5 rounded-lg border border-zinc-200 dark:border-zinc-700 bg-white dark:bg-zinc-900 text-zinc-700 dark:text-zinc-300 truncate max-w-[380px]">
              {outDir}
            </span>
            <button
              type="button"
              disabled={downloading}
              onClick={onBrowseDir}
              className="px-3 py-1.5 rounded-lg border border-zinc-200 dark:border-zinc-700 bg-white dark:bg-zinc-800 text-xs font-medium text-zinc-700 dark:text-zinc-200 hover:bg-zinc-100 dark:hover:bg-zinc-700 flex items-center gap-1.5 shrink-0 cursor-pointer"
            >
              <IconFolder className="w-3.5 h-3.5" />
              <span>{dict.dlChangeDir}</span>
            </button>
          </div>
        </div>

        <label className="flex items-center gap-2 text-xs text-zinc-700 dark:text-zinc-300 pt-2 border-t border-zinc-200/70 dark:border-zinc-800 cursor-pointer">
          <input
            type="checkbox"
            checked={force}
            disabled={downloading}
            onChange={(e) => onToggleForce(e.target.checked)}
            className="accent-[#10A37F] rounded"
          />
          <span>{dict.dlForce}</span>
        </label>
      </div>

      {/* Transfer Panel */}
      <div className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900/70 p-4 space-y-4">
        {/* Row 1: MSIX */}
        <div className="space-y-1.5">
          <div className="flex items-center justify-between text-xs">
            <span className="font-mono-tech font-semibold text-zinc-800 dark:text-zinc-200">
              ChatGPT-{arch}.msix
            </span>
            <div className="flex items-center gap-2 font-mono-tech text-[11px] text-zinc-500 dark:text-zinc-400">
              {msixProgress && (
                <>
                  <span>
                    {fmtMb(msixProgress.downloaded_bytes)}
                    {msixProgress.total_bytes ? ` / ${fmtMb(msixProgress.total_bytes)}` : ""}
                  </span>
                  <span>{`${(msixProgress.speed_bytes_per_sec / (1024 * 1024)).toFixed(1)} MB/s`}</span>
                </>
              )}
              <span
                className={`px-2 py-0.5 rounded-full text-[10px] font-medium ${
                  result
                    ? "bg-emerald-50 dark:bg-emerald-950/40 text-emerald-700 dark:text-emerald-300 border border-emerald-200 dark:border-emerald-800"
                    : downloading
                    ? "bg-[#10A37F]/10 text-[#10A37F]"
                    : "bg-zinc-100 dark:bg-zinc-800 text-zinc-500 dark:text-zinc-400"
                }`}
              >
                {result
                  ? result.reused
                    ? dict.dlReused
                    : dict.dlVerified
                  : downloading
                  ? `${msixPct}%`
                  : dict.dlWaiting}
              </span>
            </div>
          </div>
          <div className="h-2 rounded-full bg-zinc-100 dark:bg-zinc-800 overflow-hidden">
            <div
              className="h-full bg-[#10A37F] transition-all duration-150"
              style={{ width: `${msixPct}%` }}
            />
          </div>
        </div>

        {/* Row 2: License XML */}
        <div className="space-y-1.5">
          <div className="flex items-center justify-between text-xs">
            <span className="font-mono-tech font-semibold text-zinc-800 dark:text-zinc-200">
              ChatGPT-License.xml
            </span>
            <span
              className={`px-2 py-0.5 rounded-full text-[10px] font-mono-tech font-medium ${
                result
                  ? "bg-emerald-50 dark:bg-emerald-950/40 text-emerald-700 dark:text-emerald-300 border border-emerald-200 dark:border-emerald-800"
                  : downloading
                  ? "bg-[#10A37F]/10 text-[#10A37F]"
                  : "bg-zinc-100 dark:bg-zinc-800 text-zinc-500 dark:text-zinc-400"
              }`}
            >
              {result ? dict.dlVerified : downloading ? `${licPct}%` : dict.dlWaiting}
            </span>
          </div>
          <div className="h-2 rounded-full bg-zinc-100 dark:bg-zinc-800 overflow-hidden">
            <div
              className="h-full bg-[#10A37F] transition-all duration-150"
              style={{ width: `${licPct}%` }}
            />
          </div>
        </div>
      </div>

      {error && (
        <div className="px-3 py-2 rounded-lg border border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 text-xs text-red-700 dark:text-red-300">
          <span className="font-mono-tech font-semibold">[{error.code}] </span>
          {error.message}
        </div>
      )}

      {result && !error && (
        <div className="px-3 py-2.5 rounded-lg border border-emerald-200 dark:border-emerald-900 bg-emerald-50 dark:bg-emerald-950/40 text-xs text-emerald-800 dark:text-emerald-300 flex items-center justify-between gap-3">
          <div className="flex items-center gap-2 min-w-0">
            <IconShieldCheck className="w-4 h-4 shrink-0" />
            <span className="font-mono-tech truncate">
              v{result.version} ({fmtMb(result.size_bytes)}) — {result.msix_path}
            </span>
          </div>
          <button
            type="button"
            onClick={() => onUseInInstall(result.msix_path)}
            className="px-3 py-1 rounded-md bg-emerald-600 hover:bg-emerald-700 text-white text-[11px] font-medium shrink-0 cursor-pointer"
          >
            {dict.useInInstall}
          </button>
        </div>
      )}

      <div className="flex justify-end gap-2">
        {downloading ? (
          <button
            type="button"
            onClick={onCancel}
            className="px-4 py-2 rounded-lg border border-zinc-300 dark:border-zinc-700 bg-white dark:bg-zinc-800 text-xs font-semibold text-zinc-700 dark:text-zinc-200 hover:bg-zinc-100 dark:hover:bg-zinc-700 cursor-pointer"
          >
            {dict.dlCancel}
          </button>
        ) : (
          <button
            type="button"
            onClick={onStart}
            className="px-5 py-2.5 rounded-lg bg-[#10A37F] hover:bg-[#0d8c6d] text-white text-xs font-semibold flex items-center gap-2 shadow-sm cursor-pointer"
          >
            <IconDownload className="w-4 h-4" />
            <span>{dict.dlStart}</span>
          </button>
        )}
      </div>
    </div>
  );
};

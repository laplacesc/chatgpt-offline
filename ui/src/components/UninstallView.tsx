import React from "react";
import { t } from "../i18n";
import {
  DeploymentStepEvent,
  Language,
  StructuredError,
  UninstallInventory,
  UninstallResult,
} from "../types";
import { IconClean, IconRefresh, IconShieldAlert } from "./Icons";

interface Props {
  lang: Language;
  inventory: UninstallInventory | null;
  force: boolean;
  onToggleForce: (v: boolean) => void;
  removeUserData: boolean;
  onToggleRemoveUserData: (v: boolean) => void;
  removeCliConfig: boolean;
  onToggleRemoveCliConfig: (v: boolean) => void;
  busy: boolean;
  steps: DeploymentStepEvent[];
  result: UninstallResult | null;
  error: StructuredError | null;
  onRefresh: () => void;
  onUninstall: () => void;
  platformSupported: boolean;
}

export const UninstallView: React.FC<Props> = ({
  lang,
  inventory,
  force,
  onToggleForce,
  removeUserData,
  onToggleRemoveUserData,
  removeCliConfig,
  onToggleRemoveCliConfig,
  busy,
  steps,
  result,
  error,
  onRefresh,
  onUninstall,
  platformSupported,
}) => {
  const dict = t(lang);
  const pkgCount = inventory?.installed_packages.length ?? 0;
  const provPresent = inventory?.provisioned_present ?? false;
  const svcPresent = inventory?.service_status.exists ?? false;
  const pids = inventory?.running_owned_pids ?? [];

  return (
    <div className="flex flex-col justify-between h-full gap-3.5">
      <div className="flex items-start justify-between gap-3">
        <div>
          <h1 className="text-base font-bold text-zinc-900 dark:text-zinc-100">{dict.unTitle}</h1>
          <p className="text-xs text-zinc-500 dark:text-zinc-400 mt-1">{dict.unSubtitle}</p>
        </div>
        <button
          type="button"
          onClick={onRefresh}
          className="px-2.5 py-1.5 rounded-lg border border-zinc-200 dark:border-zinc-700 bg-white dark:bg-zinc-800 text-xs font-medium text-zinc-700 dark:text-zinc-200 hover:bg-zinc-100 dark:hover:bg-zinc-700 flex items-center gap-1.5 shrink-0 cursor-pointer"
        >
          <IconRefresh className="w-3.5 h-3.5" />
          <span>{dict.refresh}</span>
        </button>
      </div>

      {/* 3-tile inventory */}
      <div className="grid grid-cols-3 gap-2.5">
        <div className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-zinc-50/70 dark:bg-zinc-950/30 p-3">
          <div className="text-[11px] text-zinc-500 dark:text-zinc-400">{dict.unAppPkg}</div>
          <div className="mt-1 flex items-center gap-2">
            <span
              className={`w-2 h-2 rounded-full ${
                pkgCount > 0 ? "bg-amber-500" : "bg-emerald-500"
              }`}
            />
            <span className="text-xs font-semibold font-mono-tech text-zinc-800 dark:text-zinc-200">
              {pkgCount > 0 ? `v${inventory?.installed_packages[0].version}` : dict.unAbsent}
            </span>
          </div>
        </div>

        <div className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-zinc-50/70 dark:bg-zinc-950/30 p-3">
          <div className="text-[11px] text-zinc-500 dark:text-zinc-400">{dict.unProvisioned}</div>
          <div className="mt-1 flex items-center gap-2">
            <span
              className={`w-2 h-2 rounded-full ${
                provPresent ? "bg-amber-500" : "bg-emerald-500"
              }`}
            />
            <span className="text-xs font-semibold font-mono-tech text-zinc-800 dark:text-zinc-200">
              {provPresent ? dict.unPresent : dict.unAbsent}
            </span>
          </div>
        </div>

        <div className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-zinc-50/70 dark:bg-zinc-950/30 p-3">
          <div className="text-[11px] text-zinc-500 dark:text-zinc-400">{dict.unService}</div>
          <div className="mt-1 flex items-center gap-2">
            <span
              className={`w-2 h-2 rounded-full ${
                svcPresent ? "bg-amber-500" : "bg-emerald-500"
              }`}
            />
            <span className="text-xs font-semibold font-mono-tech text-zinc-800 dark:text-zinc-200">
              {svcPresent
                ? `${inventory?.service_status.state} (${inventory?.service_status.query_code})`
                : dict.unAbsent}
            </span>
          </div>
        </div>
      </div>

      {/* Running PIDs notice */}
      {pids.length > 0 && (
        <div className="px-3 py-2 rounded-lg border border-amber-200 dark:border-amber-800 bg-amber-50 dark:bg-amber-950/30 text-xs text-amber-800 dark:text-amber-300 flex items-center justify-between">
          <span className="font-mono-tech">
            {dict.unRunningPids}: {pids.join(", ")}
          </span>
          <label className="flex items-center gap-1.5 font-medium cursor-pointer">
            <input
              type="checkbox"
              checked={force}
              onChange={(e) => onToggleForce(e.target.checked)}
              className="accent-amber-600 rounded"
            />
            <span>{dict.unForce}</span>
          </label>
        </div>
      )}

      {/* Opt-in Data Removal */}
      <div className="rounded-xl border border-amber-200/80 dark:border-amber-900/50 bg-amber-50/40 dark:bg-amber-950/15 p-3.5 space-y-2.5">
        <div className="text-xs font-semibold text-amber-900 dark:text-amber-300 flex items-center gap-1.5">
          <IconShieldAlert className="w-4 h-4" />
          <span>{dict.unOptInTitle}</span>
        </div>

        <label className="flex items-center justify-between gap-3 text-xs text-zinc-700 dark:text-zinc-300 cursor-pointer">
          <span className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={removeUserData}
              onChange={(e) => onToggleRemoveUserData(e.target.checked)}
              className="accent-red-600 rounded"
            />
            <span>{dict.unRemoveData}</span>
          </span>
          <span className="font-mono-tech text-[11px] text-zinc-500 truncate">
            {inventory?.user_data_dir ?? "%LOCALAPPDATA%\\OpenAI"}
          </span>
        </label>

        <label className="flex items-center justify-between gap-3 text-xs text-zinc-700 dark:text-zinc-300 cursor-pointer">
          <span className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={removeCliConfig}
              onChange={(e) => onToggleRemoveCliConfig(e.target.checked)}
              className="accent-red-600 rounded"
            />
            <span>{dict.unRemoveCli}</span>
          </span>
          <span className="font-mono-tech text-[11px] text-zinc-500 truncate">
            {inventory?.cli_config_dir ?? "%USERPROFILE%\\.codex"}
          </span>
        </label>
      </div>

      {/* Firewall preserved informational notice (R7) */}
      <div className="px-3 py-2 rounded-lg border border-zinc-200 dark:border-zinc-800 bg-zinc-50 dark:bg-zinc-950/40 text-xs text-zinc-600 dark:text-zinc-400">
        {dict.unFirewallNote}
      </div>

      {/* Stepper output / result */}
      {steps.length > 0 && (
        <div className="rounded-lg border border-zinc-200 dark:border-zinc-800 bg-zinc-50/70 dark:bg-zinc-950 text-zinc-700 dark:text-zinc-200 font-mono-tech text-[11px] p-2.5 max-h-24 overflow-y-auto space-y-0.5">
          {steps.map((s, idx) => (
            <div key={idx}>
              [{s.step}/{s.total_steps} {s.phase}] {s.message}
            </div>
          ))}
        </div>
      )}

      {error && (
        <div className="px-3 py-2 rounded-lg border border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 text-xs text-red-700 dark:text-red-300">
          <span className="font-mono-tech font-semibold">[{error.code}] </span>
          {error.message}
        </div>
      )}

      {result && !error && (
        <div className="px-3 py-2 rounded-lg border border-emerald-200 dark:border-emerald-900 bg-emerald-50 dark:bg-emerald-950/40 text-xs text-emerald-800 dark:text-emerald-300">
          {dict.unDone} — {result.firewall_notice}
        </div>
      )}

      <div className="flex items-center justify-between">
        <label className="flex items-center gap-2 text-xs text-zinc-600 dark:text-zinc-400 cursor-pointer">
          <input
            type="checkbox"
            checked={force}
            onChange={(e) => onToggleForce(e.target.checked)}
            className="accent-[#10A37F] rounded"
          />
          <span>{dict.unForce}</span>
        </label>

        <button
          type="button"
          disabled={busy || !platformSupported}
          onClick={onUninstall}
          className="px-5 py-2.5 rounded-lg bg-red-600 hover:bg-red-700 disabled:opacity-45 disabled:cursor-not-allowed text-white text-xs font-semibold flex items-center gap-2 shadow-sm cursor-pointer"
        >
          <IconClean className="w-4 h-4" />
          <span>{busy ? dict.btnWorking : dict.unStart}</span>
        </button>
      </div>
    </div>
  );
};

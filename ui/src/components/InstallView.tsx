import React from "react";
import { t } from "../i18n";
import {
  DeploymentStepEvent,
  HostStatus,
  InspectedPackage,
  InstallResult,
  Language,
  StructuredError,
} from "../types";
import { IconFolder, IconShieldAlert, IconShieldCheck } from "./Icons";

interface Props {
  lang: Language;
  host: HostStatus;
  pkg: InspectedPackage | null;
  dragActive: boolean;
  selectedDrive: string;
  onSelectDrive: (drive: string) => void;
  force: boolean;
  onToggleForce: (v: boolean) => void;
  skipProvision: boolean;
  onToggleSkipProvision: (v: boolean) => void;
  allowDowngrade: boolean;
  onToggleAllowDowngrade: (v: boolean) => void;
  onBrowse: () => void;
  onInstall: () => void;
  busy: boolean;
  steps: DeploymentStepEvent[];
  result: InstallResult | null;
  error: StructuredError | null;
  platformSupported: boolean;
}

const THREE_GIB = 3 * 1024 * 1024 * 1024;

function formatBytes(bytes: number): string {
  if (bytes >= 1024 * 1024 * 1024) {
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GiB`;
  }
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export const InstallView: React.FC<Props> = ({
  lang,
  host,
  pkg,
  dragActive,
  selectedDrive,
  onSelectDrive,
  force,
  onToggleForce,
  skipProvision,
  onToggleSkipProvision,
  allowDowngrade,
  onToggleAllowDowngrade,
  onBrowse,
  onInstall,
  busy,
  steps,
  result,
  error,
  platformSupported,
}) => {
  const dict = t(lang);
  const existing = host.installed_packages[0];
  const existingDrive = existing?.install_location?.slice(0, 3) ?? "C:\\";

  const stepLabels = [
    { num: 1, label: dict.stepPreflight },
    { num: 2, label: dict.stepVerify },
    { num: 3, label: dict.stepPlan },
    { num: 4, label: dict.stepSideload },
    { num: 5, label: dict.stepDeploy },
    { num: 6, label: dict.stepProvision },
  ];
  const currentStep = steps.length > 0 ? steps[steps.length - 1].step : 0;
  const lastEvent = steps.length > 0 ? steps[steps.length - 1] : null;

  const isDowngrade = pkg?.version_relation === "downgrade";
  const isMigrate =
    pkg?.version_relation === "same" &&
    selectedDrive &&
    existing &&
    !existingDrive.toUpperCase().startsWith(selectedDrive.slice(0, 2).toUpperCase());

  let ctaLabel: string = dict.btnInstall;
  if (busy) {
    ctaLabel = dict.btnWorking;
  } else if (pkg) {
    if (isMigrate) {
      ctaLabel = `${dict.btnMigrate} ${selectedDrive.slice(0, 2)}`;
    } else if (pkg.version_relation === "upgrade") {
      ctaLabel = dict.btnUpgrade;
    } else if (pkg.version_relation === "downgrade") {
      ctaLabel = dict.btnDowngrade;
    } else if (pkg.version_relation === "same" && force) {
      ctaLabel = dict.btnReinstall;
    }
  }

  const chosenDriveObj = host.drives.find((d) => d.root === selectedDrive);
  const lowSpace = chosenDriveObj ? chosenDriveObj.free_bytes < THREE_GIB : false;
  const canInstall =
    !busy &&
    !!pkg &&
    pkg.trusted &&
    !lowSpace &&
    (!isDowngrade || force || allowDowngrade) &&
    platformSupported;

  return (
    <div className="flex flex-col justify-between h-full gap-3.5">
      {/* Top 4 compact status pills */}
      <div className="grid grid-cols-4 gap-2">
        <div className="px-2.5 py-2 rounded-lg border border-zinc-200 dark:border-zinc-800 bg-zinc-50/80 dark:bg-zinc-950/40 flex items-center gap-2 min-w-0">
          <span
            className={`w-2 h-2 rounded-full shrink-0 ${
              host.os_build >= 19041 ? "bg-emerald-500" : "bg-amber-500"
            }`}
          />
          <span className="font-mono-tech text-[11px] text-zinc-700 dark:text-zinc-300 truncate">
            {dict.osBuild} {host.os_build || "N/A"} ({host.arch})
          </span>
        </div>

        <div className="px-2.5 py-2 rounded-lg border border-zinc-200 dark:border-zinc-800 bg-zinc-50/80 dark:bg-zinc-950/40 flex items-center gap-2 min-w-0">
          <span
            className={`w-2 h-2 rounded-full shrink-0 ${
              existing ? "bg-emerald-500" : "bg-zinc-400"
            }`}
          />
          <span className="font-mono-tech text-[11px] text-zinc-700 dark:text-zinc-300 truncate">
            {existing
              ? `${dict.installedPrefix} v${existing.version}`
              : dict.notInstalled}
          </span>
        </div>

        <div className="px-2.5 py-2 rounded-lg border border-zinc-200 dark:border-zinc-800 bg-zinc-50/80 dark:bg-zinc-950/40 flex items-center gap-2 min-w-0">
          <span
            className={`w-2 h-2 rounded-full shrink-0 ${
              host.sideloading_enabled ? "bg-emerald-500" : "bg-amber-500"
            }`}
          />
          <span className="text-[11px] text-zinc-700 dark:text-zinc-300 truncate">
            {host.sideloading_enabled ? dict.sideloadOn : dict.sideloadOff}
          </span>
        </div>

        <div className="px-2.5 py-2 rounded-lg border border-zinc-200 dark:border-zinc-800 bg-zinc-50/80 dark:bg-zinc-950/40 flex items-center gap-2 min-w-0">
          <span
            className={`w-2 h-2 rounded-full shrink-0 ${
              host.service_status.state === "Running"
                ? "bg-emerald-500"
                : host.service_status.query_code === 1060
                ? "bg-zinc-400"
                : "bg-amber-500"
            }`}
          />
          <span className="text-[11px] text-zinc-700 dark:text-zinc-300 truncate">
            {host.service_status.state === "Running"
              ? dict.serviceRunning
              : host.service_status.query_code === 1060
              ? dict.serviceNotFound
              : dict.serviceStopped}
          </span>
        </div>
      </div>

      {/* Dropzone & Verified Package Card */}
      <div
        className={`rounded-xl border-2 border-dashed p-4 transition-colors flex flex-col gap-3 ${
          dragActive
            ? "border-[#10A37F] bg-[#10A37F]/10"
            : "border-zinc-300 dark:border-zinc-700 bg-zinc-50/50 dark:bg-zinc-950/30 hover:border-[#10A37F]/60"
        }`}
      >
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-11 h-11 rounded-xl bg-[#10A37F]/10 border border-[#10A37F]/25 flex items-center justify-center shrink-0 text-[#10A37F]">
              <IconShieldCheck className="w-6 h-6" />
            </div>
            <div className="min-w-0">
              {pkg ? (
                <>
                  <div className="flex items-center gap-2 flex-wrap">
                    <h2 className="text-sm font-bold text-zinc-900 dark:text-zinc-100 font-mono-tech truncate">
                      {pkg.file_name}
                    </h2>
                    <span className="px-2 py-0.5 rounded-full text-[11px] font-mono-tech bg-zinc-200/80 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300">
                      {formatBytes(pkg.size_bytes)}
                    </span>
                    <span className="px-2 py-0.5 rounded-full text-[11px] font-mono-tech bg-zinc-200/80 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300">
                      v{pkg.manifest.version} ({pkg.manifest.processor_architecture})
                    </span>
                  </div>
                  <p className="text-[11px] text-zinc-500 dark:text-zinc-400 mt-0.5 font-mono-tech truncate">
                    {pkg.path}
                  </p>
                </>
              ) : (
                <>
                  <h2 className="text-sm font-semibold text-zinc-800 dark:text-zinc-200">
                    {dict.dropHereTitle}
                  </h2>
                  <p className="text-xs text-zinc-500 dark:text-zinc-400 mt-0.5">
                    {dict.dropHereSub}
                  </p>
                </>
              )}
            </div>
          </div>

          <button
            type="button"
            onClick={onBrowse}
            className="px-3 py-1.5 rounded-lg border border-zinc-200 dark:border-zinc-700 bg-white dark:bg-zinc-800 text-xs font-medium text-zinc-700 dark:text-zinc-200 hover:bg-zinc-100 dark:hover:bg-zinc-700 transition-colors flex items-center gap-1.5 shrink-0 cursor-pointer"
          >
            <IconFolder className="w-3.5 h-3.5" />
            <span>{dict.browse}</span>
          </button>
        </div>

        {pkg && (
          <div className="flex flex-wrap items-center justify-between gap-2 pt-2.5 border-t border-zinc-200/80 dark:border-zinc-800">
            <div className="flex items-center gap-2 flex-wrap">
              {pkg.trusted ? (
                <span className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-lg bg-emerald-50 dark:bg-emerald-950/40 border border-emerald-200 dark:border-emerald-800/60 text-xs font-medium text-emerald-800 dark:text-emerald-300">
                  <IconShieldCheck className="w-3.5 h-3.5" />
                  {dict.verifiedPublisher}
                </span>
              ) : (
                <span className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-lg bg-red-50 dark:bg-red-950/40 border border-red-200 dark:border-red-800/60 text-xs font-medium text-red-700 dark:text-red-300">
                  <IconShieldAlert className="w-3.5 h-3.5" />
                  {dict.untrustedPackage}: {pkg.trust_error?.message ?? pkg.signature.status}
                </span>
              )}

              {pkg.manifest.requires_service_privilege && (
                <span className="text-[11px] text-zinc-500 dark:text-zinc-400">
                  {dict.elevationNote}
                </span>
              )}
            </div>

            <span
              className={`px-2.5 py-1 rounded-full text-xs font-medium border ${
                pkg.version_relation === "downgrade"
                  ? "bg-amber-50 dark:bg-amber-950/40 border-amber-200 dark:border-amber-800/60 text-amber-800 dark:text-amber-300"
                  : pkg.version_relation === "upgrade"
                  ? "bg-emerald-50 dark:bg-emerald-950/40 border-emerald-200 dark:border-emerald-800/60 text-emerald-800 dark:text-emerald-300"
                  : "bg-zinc-100 dark:bg-zinc-800 border-zinc-200 dark:border-zinc-700 text-zinc-700 dark:text-zinc-300"
              }`}
            >
              {pkg.version_relation === "upgrade"
                ? `${dict.relUpgrade} (${pkg.existing_version} → ${pkg.manifest.version})`
                : pkg.version_relation === "downgrade"
                ? `${dict.relDowngrade} (${pkg.existing_version} → ${pkg.manifest.version})`
                : pkg.version_relation === "same"
                ? dict.relSame
                : dict.relFresh}
            </span>
          </div>
        )}
      </div>

      {/* Drive & Options Panel */}
      <div className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-zinc-50/70 dark:bg-zinc-950/30 p-3.5 space-y-3">
        <div className="flex items-center justify-between gap-4">
          <div className="text-xs font-semibold text-zinc-700 dark:text-zinc-300 shrink-0">
            {dict.targetDrive}
          </div>
          <div className="flex items-center gap-2 flex-wrap justify-end">
            {(host.drives.length > 0
              ? host.drives
              : [
                  {
                    letter: "C",
                    root: "C:\\",
                    volume_name: "System",
                    file_system: "NTFS",
                    is_fixed: true,
                    free_bytes: 20 * 1024 * 1024 * 1024,
                    total_bytes: 100 * 1024 * 1024 * 1024,
                  },
                ]
            ).map((d) => {
              const disabled = d.file_system.toUpperCase() !== "NTFS" || d.free_bytes < THREE_GIB;
              const active = selectedDrive === d.root;
              return (
                <button
                  key={d.root}
                  type="button"
                  disabled={disabled}
                  onClick={() => onSelectDrive(d.root)}
                  className={`px-2.5 py-1.5 rounded-lg border text-xs font-mono-tech transition-colors cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed ${
                    active
                      ? "border-[#10A37F] bg-[#10A37F]/10 text-[#10A37F] font-semibold"
                      : "border-zinc-200 dark:border-zinc-700 bg-white dark:bg-zinc-900 text-zinc-700 dark:text-zinc-300 hover:border-zinc-400"
                  }`}
                >
                  {d.letter}: ({formatBytes(d.free_bytes)} {dict.freeSpaceLabel})
                </button>
              );
            })}
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-5 pt-2 border-t border-zinc-200/70 dark:border-zinc-800 text-xs">
          <label className="flex items-center gap-2 text-zinc-700 dark:text-zinc-300 cursor-pointer">
            <input
              type="checkbox"
              checked={force}
              onChange={(e) => onToggleForce(e.target.checked)}
              className="accent-[#10A37F] rounded"
            />
            <span>{dict.forceReinstall}</span>
          </label>

          <label className="flex items-center gap-2 text-zinc-700 dark:text-zinc-300 cursor-pointer">
            <input
              type="checkbox"
              checked={skipProvision}
              onChange={(e) => onToggleSkipProvision(e.target.checked)}
              className="accent-[#10A37F] rounded"
            />
            <span>{dict.skipProvision}</span>
          </label>

          {isDowngrade && !force && (
            <label className="flex items-center gap-2 text-amber-700 dark:text-amber-300 font-medium cursor-pointer">
              <input
                type="checkbox"
                checked={allowDowngrade}
                onChange={(e) => onToggleAllowDowngrade(e.target.checked)}
                className="accent-amber-600 rounded"
              />
              <span>{dict.allowDowngrade}</span>
            </label>
          )}
        </div>
      </div>

      {/* 6-step deployment stepper + error/success + CTA */}
      <div className="space-y-3">
        <div className="grid grid-cols-6 gap-1.5">
          {stepLabels.map((s) => {
            const done = result ? true : currentStep > s.num;
            const active = !result && busy && currentStep === s.num;
            return (
              <div
                key={s.num}
                className={`px-2 py-1.5 rounded-lg border text-center transition-colors ${
                  done
                    ? "border-emerald-300 dark:border-emerald-800 bg-emerald-50/80 dark:bg-emerald-950/30 text-emerald-700 dark:text-emerald-300"
                    : active
                    ? "border-[#10A37F] bg-[#10A37F]/10 text-[#10A37F] font-semibold"
                    : "border-zinc-200 dark:border-zinc-800 bg-zinc-50/50 dark:bg-zinc-950/30 text-zinc-500 dark:text-zinc-400"
                }`}
              >
                <div className="font-mono-tech text-[10px]">0{s.num}</div>
                <div className="text-[11px] truncate">{s.label}</div>
              </div>
            );
          })}
        </div>

        {lastEvent && busy && (
          <div className="space-y-1">
            <div className="flex justify-between text-[11px] text-zinc-600 dark:text-zinc-400 font-mono-tech">
              <span className="truncate">{lastEvent.message}</span>
              <span>{lastEvent.progress_pct ?? 0}%</span>
            </div>
            <div className="h-1.5 rounded-full bg-zinc-200 dark:bg-zinc-800 overflow-hidden">
              <div
                className="h-full bg-[#10A37F] transition-all duration-200"
                style={{ width: `${lastEvent.progress_pct ?? 10}%` }}
              />
            </div>
          </div>
        )}

        {error && (
          <div className="px-3 py-2 rounded-lg border border-red-200 dark:border-red-900 bg-red-50 dark:bg-red-950/40 text-xs text-red-700 dark:text-red-300">
            <div className="font-semibold font-mono-tech">
              [{error.code}] {error.hresult ? `(${error.hresult}) ` : ""}
              {error.message}
            </div>
            {error.hint && <div className="mt-0.5 opacity-90">{error.hint}</div>}
          </div>
        )}

        {result && !error && (
          <div className="px-3 py-2 rounded-lg border border-emerald-200 dark:border-emerald-900 bg-emerald-50 dark:bg-emerald-950/40 text-xs text-emerald-800 dark:text-emerald-300 flex items-center justify-between">
            <span>
              {dict.installSuccess}: v{result.installed_version} ({result.action})
              {result.warning ? ` — ${result.warning}` : ""}
            </span>
            {result.target_drive && (
              <span className="font-mono-tech">{result.target_drive}</span>
            )}
          </div>
        )}

        <div className="flex items-center justify-between pt-1">
          <div className="text-[11px] text-zinc-500 dark:text-zinc-400 font-mono-tech truncate">
            {lowSpace ? dict.lowSpaceWarn : host.portable_paths.pkg_dir}
          </div>
          <button
            type="button"
            disabled={!canInstall}
            onClick={onInstall}
            className="px-5 py-2.5 rounded-lg bg-[#10A37F] hover:bg-[#0d8c6d] disabled:opacity-45 disabled:cursor-not-allowed text-white text-xs font-semibold shadow-sm transition-colors cursor-pointer"
          >
            {ctaLabel}
          </button>
        </div>
      </div>
    </div>
  );
};

import { useState } from "react";
import { t } from "../i18n";
import type {
  DeploymentStepEvent,
  Language,
  StructuredError,
  UninstallInventory,
  UninstallRequest,
  UninstallResult,
} from "../types";
import { ActionBar } from "./ActionBar";
import { CheckboxCard } from "./CheckboxCard";
import { AlertIcon, RefreshIcon, ShieldCheckIcon, TrashIcon } from "./Icons";
import { TaskProgressDrawer } from "./TaskProgressDrawer";

interface Props {
  inventory: UninstallInventory | null;
  inventoryLoading: boolean;
  inventoryError: StructuredError | null;
  lang: Language;
  busy: boolean;
  steps: DeploymentStepEvent[];
  result: UninstallResult | null;
  error: StructuredError | null;
  onRefresh: () => Promise<void>;
  onUninstall: (req: UninstallRequest) => Promise<void>;
}

export function UninstallView({
  inventory,
  inventoryLoading,
  inventoryError,
  lang,
  busy,
  steps,
  result,
  error,
  onRefresh,
  onUninstall,
}: Props) {
  const s = t(lang);
  const [force, setForce] = useState(true);
  const [removeUserData, setRemoveUserData] = useState(false);
  const [removeCliConfig, setRemoveCliConfig] = useState(false);

  const hasOptionalCleanup = removeUserData || removeCliConfig;

  const serviceActive =
    inventory !== null &&
    (inventory.service_status.exists || inventory.service_status.orphan_registry_present);
  const serviceRunning =
    serviceActive && inventory.service_status.state.toLowerCase() === "running";

  const msixCount = inventory?.installed_packages.length ?? 0;
  const msixVer = inventory?.installed_packages[0]?.version ?? "—";
  const processCount = inventory?.running_owned_pids.length ?? 0;

  const userDataTag = inventory?.user_data_dir ?? "%LOCALAPPDATA%\\OpenAI";
  const cliConfigTag = inventory?.cli_config_dir ?? "%USERPROFILE%\\.codex";

  const inventoryCards = [
    {
      label: s.invMsix,
      value: `${msixCount}${s.invMsixUnit ? ` ${s.invMsixUnit}` : ""}`,
      sub: msixCount > 0 ? `v${msixVer}` : "—",
      dotClass: msixCount > 0 ? "bg-[var(--accent)]" : "bg-[var(--ink-muted)]/40",
      valueClass: "text-[var(--ink-primary)]",
    },
    {
      label: s.invProvisioned,
      value: inventory?.provisioned_present ? s.invPresent : s.invAbsent,
      sub: s.invProvisionSub,
      dotClass: inventory?.provisioned_present ? "bg-[var(--accent)]" : "bg-[var(--ink-muted)]/40",
      valueClass: "text-[var(--ink-primary)]",
    },
    {
      label: s.invService,
      value: serviceActive ? inventory!.service_status.state : s.invAbsent,
      sub: s.invServiceSub,
      dotClass: serviceRunning
        ? "bg-[var(--status-success)]"
        : serviceActive
          ? "bg-[var(--status-warn)]"
          : "bg-[var(--ink-muted)]/40",
      valueClass: serviceRunning ? "text-[var(--status-success)]" : "text-[var(--ink-primary)]",
    },
    {
      label: s.invProcesses,
      value: `${processCount}${s.invProcessUnit ? ` ${s.invProcessUnit}` : ""}`,
      sub: processCount > 0 ? `PID ${inventory!.running_owned_pids.join(", ")}` : s.invProcessSub,
      dotClass: processCount > 0 ? "bg-[var(--accent)]" : "bg-[var(--ink-muted)]/40",
      valueClass: "text-[var(--ink-primary)]",
    },
  ];

  return (
    <div className="flex-1 min-h-0 flex flex-col overflow-hidden">
      <div className="flex-1 min-h-0 overflow-y-auto cw-scroll px-6 py-5 space-y-4">
        {/* Header */}
        <div className="flex items-start justify-between gap-3">
          <div>
            <h2 className="text-[18px] font-semibold tracking-tight text-[var(--ink-primary)]">
              {s.uninstallTitle}
            </h2>
            <p className="text-xs text-[var(--ink-muted)] mt-1">{s.uninstallDesc}</p>
          </div>
          <button
            type="button"
            disabled={busy || inventoryLoading}
            onClick={onRefresh}
            className="shrink-0 inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] hover:bg-[var(--surface-well)] text-xs font-medium text-[var(--ink-primary)] disabled:opacity-50 transition"
          >
            <RefreshIcon
              className={`w-3.5 h-3.5 text-[var(--ink-secondary)] ${inventoryLoading ? "animate-spin" : ""}`}
            />
            <span>{inventoryLoading ? s.uninstallRefreshing : s.uninstallRefresh}</span>
          </button>
        </div>

        {/* Section A: Inventory */}
        <section className="space-y-2">
          <div className="flex items-center justify-between text-[11px] text-[var(--ink-muted)]">
            <span className="font-semibold text-[var(--ink-secondary)]">
              {s.uninstallInventoryTitle}
            </span>
            <span>{s.uninstallInventoryLive}</span>
          </div>

          {inventoryError && (
            <div
              role="alert"
              className="rounded-xl border border-[var(--status-danger-border)] bg-[var(--status-danger-soft)] px-3.5 py-2.5 text-xs text-[var(--status-danger)] flex items-start gap-2"
            >
              <AlertIcon className="w-4 h-4 shrink-0 mt-0.5" />
              <div className="min-w-0 space-y-0.5">
                <div className="font-medium">{s.uninstallInventoryFailed}</div>
                <div className="font-mono-tabular text-[11px] break-all opacity-90">
                  {inventoryError.message}
                </div>
                {inventoryError.hint && (
                  <div className="text-[11px] opacity-85">{inventoryError.hint}</div>
                )}
              </div>
            </div>
          )}

          <div className="grid grid-cols-2 sm:grid-cols-4 gap-2.5">
            {inventoryCards.map((card) => (
              <div
                key={card.label}
                className="rounded-xl border border-[var(--border-hairline)] bg-[var(--surface-panel)] p-3 space-y-1.5"
              >
                <div className="flex items-center justify-between gap-1.5">
                  <span className="text-[11px] text-[var(--ink-muted)] truncate">{card.label}</span>
                  <span className={`w-1.5 h-1.5 rounded-full shrink-0 ${card.dotClass}`} />
                </div>
                <div className={`text-[14px] font-semibold font-mono-tabular truncate ${card.valueClass}`}>
                  {inventory ? card.value : "—"}
                </div>
                <div className="text-[11px] font-mono-tabular text-[var(--ink-muted)] truncate">
                  {inventory ? card.sub : inventoryLoading ? "…" : "—"}
                </div>
              </div>
            ))}
          </div>
        </section>

        {/* Section B: Process Handling & Separated Opt-in Sensitive Cleanup */}
        <section className="rounded-2xl border border-[var(--border-hairline)] bg-[var(--surface-panel)] overflow-hidden">
          <CheckboxCard
            variant="row"
            checked={force}
            disabled={busy}
            onChange={setForce}
            title={s.optForceKillTitle}
            description={s.optForceKillSub}
          />

          <div className="border-y border-[var(--border-hairline)] bg-[var(--surface-subtle)] px-4 py-1.5 text-[11px] font-medium text-[var(--ink-muted)]">
            {s.optOptionalDivider}
          </div>

          <div className="divide-y divide-[var(--border-hairline)]">
            <CheckboxCard
              variant="row"
              checked={removeUserData}
              disabled={busy}
              onChange={setRemoveUserData}
              title={s.optUserDataTitle}
              description={inventory && !inventory.user_data_exists ? s.optPathAbsent : undefined}
              trailingTag={userDataTag}
            />

            <CheckboxCard
              variant="row"
              checked={removeCliConfig}
              disabled={busy}
              onChange={setRemoveCliConfig}
              title={s.optCliConfigTitle}
              description={inventory && !inventory.cli_config_exists ? s.optPathAbsent : undefined}
              tone={removeCliConfig ? "warn" : "default"}
              badge={
                <span className="px-1.5 py-0.5 rounded bg-[var(--status-danger-soft)] text-[var(--status-danger)] text-[10px] font-semibold">
                  {s.optHighRiskBadge}
                </span>
              }
              trailingTag={cliConfigTag}
            />
          </div>
        </section>

        {/* Section C: Safety Boundary Notice */}
        <div className="rounded-xl border border-[var(--border-hairline)] bg-[var(--surface-well)]/75 px-3.5 py-2.5 text-xs text-[var(--ink-secondary)] flex items-center gap-2.5">
          <ShieldCheckIcon className="w-4 h-4 text-[var(--ink-muted)] shrink-0" />
          <span className="leading-snug">{s.uninstallSafetyBanner}</span>
        </div>
      </div>

      {/* Docked Collapsible Progress Drawer */}
      <TaskProgressDrawer
        lang={lang}
        busy={busy}
        steps={steps}
        error={error}
        successContent={
          result ? (
            <>
              <div className="font-semibold text-[var(--status-success)]">{s.uninstallSuccess}</div>
              <div className="font-mono-tabular text-[11px] text-[var(--ink-secondary)]">
                MSIX: {result.removed_packages.length} · Provisioned:{" "}
                {String(result.removed_provisioned)} · Service absent:{" "}
                {String(result.service_absent_verified)} · PIDs: {result.terminated_pids.length}
                {result.removed_user_data ? " · user data removed" : ""}
                {result.removed_cli_config ? " · ~/.codex removed" : ""}
              </div>
              <div className="text-[11px] text-[var(--ink-muted)]">{result.firewall_notice}</div>
            </>
          ) : null
        }
      />

      {/* Sticky Bottom Danger Action Bar */}
      <ActionBar
        summary={
          <span className="inline-flex items-center gap-1.5 truncate">
            <AlertIcon className="w-3.5 h-3.5 text-[var(--status-warn)] shrink-0" />
            <span className="truncate">
              {s.uninstallSummaryBase} ·{" "}
              <strong className="text-[var(--ink-primary)] font-medium">
                {hasOptionalCleanup ? s.uninstallSummaryCleanExtra : s.uninstallSummaryKeepAll}
              </strong>
            </span>
          </span>
        }
        actions={
          <button
            type="button"
            disabled={busy}
            onClick={() =>
              onUninstall({
                force,
                remove_user_data: removeUserData,
                remove_cli_config: removeCliConfig,
                clean_firewall: false,
              })
            }
            className="inline-flex items-center gap-2 px-4 py-2 rounded-xl text-xs font-semibold bg-[var(--status-danger)] hover:bg-[var(--status-danger-hover)] text-white disabled:opacity-45 disabled:cursor-not-allowed transition shadow-[0_1px_2px_rgba(0,0,0,0.08)]"
          >
            <TrashIcon className="w-4 h-4" />
            <span>{busy ? s.uninstallingBtn : s.uninstallBtn}</span>
          </button>
        }
      />
    </div>
  );
}

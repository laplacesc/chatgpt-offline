import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { relationLabel, t } from "../i18n";
import {
  formatBytes,
  type DeploymentStepEvent,
  type HostStatus,
  type InspectedPackage,
  type InstallRequest,
  type InstallResult,
  type Language,
  type StructuredError,
} from "../types";
import { ActionBar } from "./ActionBar";
import { CheckboxCard } from "./CheckboxCard";
import {
  AlertIcon,
  DriveIcon,
  FileTextIcon,
  PackageIcon,
  RocketIcon,
  ShieldCheckIcon,
} from "./Icons";
import { TaskProgressDrawer } from "./TaskProgressDrawer";

interface Props {
  host: HostStatus;
  lang: Language;
  selectedPkg: InspectedPackage | null;
  detectError: string | null;
  selectedDrive: string;
  onDriveChange: (drive: string) => void;
  onInspectPackage: (path: string) => Promise<void>;
  onInstall: (req: InstallRequest) => Promise<void>;
  busy: boolean;
  steps: DeploymentStepEvent[];
  installResult: InstallResult | null;
  installError: StructuredError | null;
}

const THREE_GIB = 3 * 1024 * 1024 * 1024;

export function InstallView({
  host,
  lang,
  selectedPkg,
  detectError,
  selectedDrive,
  onDriveChange,
  onInspectPackage,
  onInstall,
  busy,
  steps,
  installResult,
  installError,
}: Props) {
  const s = t(lang);
  const [force, setForce] = useState(false);
  const [skipProvision, setSkipProvision] = useState(false);
  const [allowDowngrade, setAllowDowngrade] = useState(false);

  const pickFile = async () => {
    const file = await open({
      multiple: false,
      filters: [{ name: "MSIX Package", extensions: ["msix", "msixbundle"] }],
    });
    if (typeof file === "string") {
      await onInspectPackage(file);
    }
  };

  const fixedDrives = host.drives.filter((d) => d.is_fixed);
  const installedLocation = host.installed_packages[0]?.install_location ?? null;
  const installedDriveLetter =
    installedLocation && /^[A-Za-z]:/.test(installedLocation)
      ? installedLocation[0].toUpperCase()
      : null;

  const isDowngradeBlocked = selectedPkg?.relation === "downgrade" && !allowDowngrade;
  const targetDrive = selectedDrive
    ? fixedDrives.find((d) => selectedDrive.toUpperCase().startsWith(d.letter.toUpperCase()))
    : undefined;
  const driveIssue = !targetDrive
    ? s.driveUnavailable
    : targetDrive.file_system.toUpperCase() !== "NTFS"
      ? s.driveNonNtfs
      : targetDrive.free_bytes < THREE_GIB
        ? s.driveLow
        : null;
  const canInstall =
    !busy &&
    selectedPkg !== null &&
    selectedPkg.trusted &&
    !isDowngradeBlocked &&
    driveIssue === null;

  const isMigrate =
    selectedPkg?.relation === "same" &&
    targetDrive !== undefined &&
    installedDriveLetter !== null &&
    targetDrive.letter.toUpperCase() !== installedDriveLetter;

  const actionLabel = busy
    ? s.installingBtn
    : !selectedPkg
      ? s.installBtn
      : isMigrate
        ? `${s.migrateBtn} ${targetDrive.root}`
        : selectedPkg.relation === "upgrade"
          ? s.upgradeBtn
          : selectedPkg.relation === "downgrade"
            ? s.downgradeBtn
            : selectedPkg.relation === "same" && force
              ? s.reinstallBtn
              : s.installBtn;

  const relationText = selectedPkg
    ? selectedPkg.installed_version &&
      (selectedPkg.relation === "upgrade" || selectedPkg.relation === "downgrade")
      ? `${relationLabel(selectedPkg.relation, lang)} (${selectedPkg.installed_version} → ${selectedPkg.manifest.version})`
      : relationLabel(selectedPkg.relation, lang)
    : "";

  const actionSummary = !selectedPkg ? (
    <span>{s.summaryNoPkg}</span>
  ) : !selectedPkg.trusted ? (
    <span className="text-[var(--status-danger)] font-medium">{s.summaryUntrusted}</span>
  ) : isDowngradeBlocked ? (
    <span className="text-[var(--status-warn)] font-medium">{s.summaryDowngradeBlocked}</span>
  ) : driveIssue ? (
    <span className="text-[var(--status-warn)] font-medium truncate">
      {s.summaryDriveBlocked}{" "}
      <strong className="font-mono-tabular">{selectedDrive || "—"}</strong>
      {" · "}
      {driveIssue}
    </span>
  ) : (
    <span className="truncate">
      {s.summaryTarget}:{" "}
      <strong className="font-mono-tabular text-[var(--ink-primary)]">{selectedDrive}</strong>
      {" · "}
      {relationLabel(selectedPkg.relation, lang)}{" "}
      <strong className="font-mono-tabular text-[var(--ink-primary)]">
        {selectedPkg.manifest.version}
      </strong>
      {selectedPkg.manifest.requires_service_elevation && !host.is_elevated && (
        <>
          {" · "}
          <span>{s.summaryNeedsAdmin}</span>
        </>
      )}
    </span>
  );

  return (
    <div className="flex-1 min-h-0 flex flex-col overflow-hidden">
      {/* Main Scrollable Workspace */}
      <div className="flex-1 min-h-0 overflow-y-auto cw-scroll px-6 py-5 space-y-5">
        {host.servicing_status.pending_reboot && (
          <div className="rounded-xl border border-[var(--status-warn-border)] bg-[var(--status-warn-soft)] px-4 py-2.5 text-xs text-[var(--status-warn)] flex items-center gap-2.5">
            <AlertIcon className="w-4 h-4 shrink-0" />
            <span>{s.servicingPending}</span>
          </div>
        )}

        {/* Section A: Offline Package */}
        <section className="space-y-2.5">
          <div className="flex items-center justify-between gap-3">
            <div className="flex items-baseline gap-2.5 min-w-0">
              <h2 className="text-[14px] font-semibold text-[var(--ink-primary)] shrink-0">
                {s.pkgCardTitle}
              </h2>
              <span className="text-xs text-[var(--ink-muted)] truncate">{s.pkgDropHint}</span>
            </div>
            <button
              type="button"
              disabled={busy}
              onClick={pickFile}
              className="shrink-0 inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] hover:bg-[var(--surface-well)] text-xs font-medium text-[var(--ink-primary)] disabled:opacity-50 transition"
            >
              <FileTextIcon className="w-3.5 h-3.5 text-[var(--ink-secondary)]" />
              <span>{s.pkgPickBtn}</span>
            </button>
          </div>

          {selectedPkg ? (
            <div className="rounded-2xl border border-dashed border-[var(--border-strong)] bg-[var(--surface-panel)] p-4 space-y-3.5">
              <div className="flex items-start gap-3">
                <div className="w-9 h-9 rounded-xl bg-[var(--accent-soft)] text-[var(--accent)] flex items-center justify-center shrink-0 mt-0.5">
                  <PackageIcon className="w-5 h-5" />
                </div>

                <div className="min-w-0 flex-1 space-y-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="text-[15px] font-semibold text-[var(--ink-primary)]">
                      {selectedPkg.manifest.display_name || selectedPkg.manifest.name}
                    </span>

                    <span
                      className={`inline-flex items-center px-2 py-0.5 rounded-full text-[11px] font-medium font-mono-tabular ${
                        selectedPkg.relation === "downgrade"
                          ? "bg-[var(--status-warn-soft)] text-[var(--status-warn)]"
                          : "bg-[var(--accent-soft)] text-[var(--accent)]"
                      }`}
                    >
                      {relationText}
                    </span>

                    <span
                      className={`inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[11px] font-medium ${
                        selectedPkg.trusted
                          ? "bg-[var(--status-success-soft)] text-[var(--status-success)]"
                          : "bg-[var(--status-danger-soft)] text-[var(--status-danger)]"
                      }`}
                    >
                      {selectedPkg.trusted ? (
                        <ShieldCheckIcon className="w-3.5 h-3.5" />
                      ) : (
                        <AlertIcon className="w-3.5 h-3.5" />
                      )}
                      <span>{selectedPkg.trusted ? s.pkgTrustValid : s.pkgTrustInvalid}</span>
                    </span>
                  </div>

                  <div className="text-xs font-mono-tabular text-[var(--ink-muted)] truncate select-text" title={selectedPkg.path}>
                    {selectedPkg.path} · {formatBytes(selectedPkg.size_bytes)}
                  </div>
                </div>
              </div>

              {/* 3-Column Metadata Tiles */}
              <div className="grid grid-cols-3 gap-2.5">
                <div className="rounded-xl bg-[var(--surface-well)]/75 border border-[var(--border-hairline)]/70 px-3 py-2">
                  <div className="text-[11px] text-[var(--ink-muted)]">{s.pkgVersion}</div>
                  <div className="text-xs font-mono-tabular font-semibold text-[var(--ink-primary)] mt-0.5 truncate">
                    {selectedPkg.manifest.version} ({selectedPkg.manifest.architecture})
                  </div>
                </div>

                <div className="rounded-xl bg-[var(--surface-well)]/75 border border-[var(--border-hairline)]/70 px-3 py-2">
                  <div className="text-[11px] text-[var(--ink-muted)]">{s.pkgInstalled}</div>
                  <div className="text-xs font-mono-tabular font-semibold text-[var(--ink-primary)] mt-0.5 truncate">
                    {selectedPkg.installed_version ?? s.pkgNotInstalled}
                  </div>
                </div>

                <div className="rounded-xl bg-[var(--surface-well)]/75 border border-[var(--border-hairline)]/70 px-3 py-2">
                  <div className="text-[11px] text-[var(--ink-muted)]">{s.pkgServiceReq}</div>
                  <div
                    className={`text-xs font-medium mt-0.5 truncate ${
                      selectedPkg.manifest.requires_service_elevation
                        ? "text-[var(--accent)]"
                        : "text-[var(--ink-secondary)]"
                    }`}
                  >
                    {selectedPkg.manifest.requires_service_elevation
                      ? s.pkgServiceNote
                      : s.pkgServiceNone}
                  </div>
                </div>
              </div>

              {selectedPkg.trust_error && (
                <div className="rounded-xl border border-[var(--status-danger-border)] bg-[var(--status-danger-soft)] px-3 py-2 text-xs text-[var(--status-danger)] flex items-start gap-2">
                  <AlertIcon className="w-4 h-4 shrink-0 mt-0.5" />
                  <span className="break-words">{selectedPkg.trust_error}</span>
                </div>
              )}
            </div>
          ) : (
            <div className="rounded-2xl border border-dashed border-[var(--border-strong)] bg-[var(--surface-panel)] px-6 py-8 text-center space-y-2">
              <div className="w-10 h-10 rounded-xl bg-[var(--surface-well)] text-[var(--ink-muted)] mx-auto flex items-center justify-center">
                <PackageIcon className="w-5 h-5" />
              </div>
              <div className="text-xs font-medium text-[var(--ink-secondary)]">
                {detectError ? `${s.pkgNone} — ${detectError}` : s.pkgNone}
              </div>
              <div className="text-[11px] text-[var(--ink-muted)]">{s.pkgDropHint}</div>
            </div>
          )}
        </section>

        {/* Section B: Target Drive Cards */}
        <section className="space-y-2.5">
          <h2 className="text-[14px] font-semibold text-[var(--ink-primary)]">{s.driveTitle}</h2>
          {fixedDrives.length === 0 ? (
            <div className="rounded-xl border border-[var(--border-hairline)] bg-[var(--surface-panel)] px-4 py-3 text-xs text-[var(--ink-muted)]">
              {s.driveNone}
            </div>
          ) : (
            <div className="grid grid-cols-2 lg:grid-cols-3 gap-3">
              {fixedDrives.map((d) => {
                const isNtfs = d.file_system.toUpperCase() === "NTFS";
                const hasSpace = d.free_bytes >= THREE_GIB;
                const disabled = !isNtfs || !hasSpace || busy;
                const active = targetDrive?.root === d.root;
                const isInstalledHere =
                  installedDriveLetter !== null &&
                  d.letter.toUpperCase() === installedDriveLetter;
                const usedPct =
                  d.total_bytes > 0
                    ? Math.min(100, Math.max(2, ((d.total_bytes - d.free_bytes) / d.total_bytes) * 100))
                    : 0;

                return (
                  <button
                    key={d.root}
                    type="button"
                    disabled={disabled}
                    onClick={() => onDriveChange(d.root)}
                    className={`text-left rounded-xl border p-3.5 space-y-2.5 transition ${
                      active
                        ? "border-[var(--accent)] bg-[var(--accent-soft)] ring-1 ring-[var(--accent)]/25"
                        : "border-[var(--border-hairline)] bg-[var(--surface-panel)] hover:border-[var(--border-strong)]"
                    } disabled:opacity-50 disabled:cursor-not-allowed`}
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span className="inline-flex items-center gap-1.5 text-[13px] font-semibold text-[var(--ink-primary)] min-w-0 truncate">
                        <DriveIcon
                          className={`w-4 h-4 shrink-0 ${
                            active ? "text-[var(--accent)]" : "text-[var(--ink-muted)]"
                          }`}
                        />
                        <span className="truncate">
                          {d.root} {d.volume_name ? `(${d.volume_name})` : ""}
                        </span>
                      </span>

                      <div className="flex items-center gap-1 shrink-0">
                        {isInstalledHere && (
                          <span className="px-1.5 py-0.5 rounded bg-[var(--accent)]/15 text-[var(--accent)] text-[10px] font-medium whitespace-nowrap">
                            {s.driveInstalledHere}
                          </span>
                        )}
                        <span className="px-1.5 py-0.5 rounded border border-[var(--border-hairline)] bg-[var(--surface-panel)] text-[10px] font-mono-tabular text-[var(--ink-muted)]">
                          {d.file_system}
                        </span>
                      </div>
                    </div>

                    {/* Usage Bar */}
                    <div className="h-1.5 rounded-full bg-[var(--surface-well)] overflow-hidden">
                      <div
                        className={`h-full rounded-full transition-all ${
                          active ? "bg-[var(--accent)]" : "bg-[var(--ink-secondary)]/70"
                        }`}
                        style={{ width: `${usedPct.toFixed(1)}%` }}
                      />
                    </div>

                    <div className="flex items-center justify-between gap-2 text-[11px] font-mono-tabular">
                      <span className="text-[var(--ink-secondary)]">
                        {formatBytes(d.free_bytes)} {s.driveFree} / {formatBytes(d.total_bytes)}
                      </span>
                      {!isNtfs && (
                        <span className="text-[var(--status-danger)] font-sans font-medium">
                          {s.driveNonNtfs}
                        </span>
                      )}
                      {isNtfs && !hasSpace && (
                        <span className="text-[var(--status-warn)] font-sans font-medium">
                          {s.driveLow}
                        </span>
                      )}
                    </div>
                  </button>
                );
              })}
            </div>
          )}
        </section>

        {/* Section C: Deployment Options */}
        <section className="space-y-2.5">
          <h2 className="text-[14px] font-semibold text-[var(--ink-primary)]">
            {s.deployOptionsTitle}
          </h2>
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-2.5">
            <CheckboxCard
              checked={force}
              disabled={busy}
              onChange={setForce}
              title={s.optForce}
            />
            <CheckboxCard
              checked={skipProvision}
              disabled={busy}
              onChange={setSkipProvision}
              title={s.optSkipProvision}
            />
          </div>

          {selectedPkg?.relation === "downgrade" && (
            <CheckboxCard
              checked={allowDowngrade}
              disabled={busy}
              onChange={setAllowDowngrade}
              title={s.optAllowDowngrade}
              tone="warn"
            />
          )}
        </section>
      </div>

      {/* Docked Collapsible 6-Step Progress Drawer */}
      <TaskProgressDrawer
        lang={lang}
        busy={busy}
        steps={steps}
        stepLabels={s.installStepLabels}
        error={installError}
        successContent={
          installResult ? (
            <>
              <div className="font-semibold text-[var(--status-success)]">
                {s.installSuccess} — ChatGPT v{installResult.installed_version} ({installResult.action})
              </div>
              {installResult.install_location && (
                <div className="font-mono-tabular text-[11px] text-[var(--ink-secondary)] break-all select-text">
                  {installResult.install_location}
                </div>
              )}
              {installResult.warning && (
                <div className="text-[var(--status-warn)]">{installResult.warning}</div>
              )}
            </>
          ) : null
        }
      />

      {/* Sticky Bottom Action Bar */}
      <ActionBar
        summary={actionSummary}
        actions={
          <button
            type="button"
            disabled={!canInstall}
            onClick={() =>
              selectedPkg &&
              onInstall({
                package_path: selectedPkg.path,
                install_drive: selectedDrive || null,
                force,
                skip_provision: skipProvision,
                allow_downgrade: allowDowngrade,
              })
            }
            className="inline-flex items-center gap-2 px-4 py-2 rounded-xl text-xs font-semibold bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-[var(--on-accent)] disabled:opacity-45 disabled:cursor-not-allowed transition shadow-[0_1px_2px_rgba(0,0,0,0.08)]"
          >
            <RocketIcon className="w-4 h-4" />
            <span>{actionLabel}</span>
          </button>
        }
      />
    </div>
  );
}

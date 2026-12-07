import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { openPath } from "@tauri-apps/plugin-opener";
import { DownloadView } from "./components/DownloadView";
import {
  AlertIcon,
  DownloadIcon,
  FolderIcon,
  IconBrand,
  InstallIcon,
  LogsIcon,
  MonitorIcon,
  MoonIcon,
  PackageIcon,
  RefreshIcon,
  SunIcon,
  TrashIcon,
} from "./components/Icons";
import { InstallView } from "./components/InstallView";
import { LogsView } from "./components/LogsView";
import { UninstallView } from "./components/UninstallView";
import { t } from "./i18n";
import * as ipc from "./ipc";
import {
  parseStructuredError,
  type AppBootstrap,
  type DeploymentStepEvent,
  type DownloadProgressEvent,
  type DownloadRequest,
  type DownloadResult,
  type DriveInfo,
  type InspectedPackage,
  type InstallRequest,
  type InstallResult,
  type LogFileEntry,
  type NavTab,
  type PortableConfig,
  type StructuredError,
  type ThemeMode,
  type UninstallInventory,
  type UninstallRequest,
  type UninstallResult,
} from "./types";

const THREE_GIB = 3 * 1024 * 1024 * 1024;

function compactOsLabel(caption: string, build: number, arch: string): string {
  const short = caption
    .replace(/^Microsoft\s+/i, "")
    .replace(/^Windows\s+/i, "Win")
    .trim();
  return `${short || "Windows"} (${build}) · ${arch}`;
}

/** Saved drive if still installable, else the first installable fixed drive, else none (never invented). */
function pickDefaultDrive(saved: string | null, drives: DriveInfo[]): string {
  const usable = drives.filter(
    (d) => d.is_fixed && d.file_system.toUpperCase() === "NTFS" && d.free_bytes >= THREE_GIB,
  );
  return (usable.find((d) => d.root === saved) ?? usable[0])?.root ?? "";
}

export function App() {
  const [bootstrap, setBootstrap] = useState<AppBootstrap | null>(null);
  const [bootstrapError, setBootstrapError] = useState<StructuredError | null>(null);
  const [config, setConfig] = useState<PortableConfig>({
    language: "zh-CN",
    theme: "system",
    default_drive: null,
    last_download_arch: null,
  });
  const [tab, setTab] = useState<NavTab>("install");
  const [selectedPkg, setSelectedPkg] = useState<InspectedPackage | null>(null);
  const [detectError, setDetectError] = useState<string | null>(null);
  const [selectedDrive, setSelectedDrive] = useState<string>("");
  const [dragOver, setDragOver] = useState(false);

  const [installBusy, setInstallBusy] = useState(false);
  const [installSteps, setInstallSteps] = useState<DeploymentStepEvent[]>([]);
  const [installResult, setInstallResult] = useState<InstallResult | null>(null);
  const [installError, setInstallError] = useState<StructuredError | null>(null);

  const [downloadBusy, setDownloadBusy] = useState(false);
  const [downloadProgress, setDownloadProgress] = useState<DownloadProgressEvent | null>(null);
  const [downloadResult, setDownloadResult] = useState<DownloadResult | null>(null);
  const [downloadError, setDownloadError] = useState<StructuredError | null>(null);

  const [inventory, setInventory] = useState<UninstallInventory | null>(null);
  const [inventoryLoading, setInventoryLoading] = useState(false);
  const [inventoryError, setInventoryError] = useState<StructuredError | null>(null);
  const [uninstallBusy, setUninstallBusy] = useState(false);
  const [uninstallSteps, setUninstallSteps] = useState<DeploymentStepEvent[]>([]);
  const [uninstallResult, setUninstallResult] = useState<UninstallResult | null>(null);
  const [uninstallError, setUninstallError] = useState<StructuredError | null>(null);

  const [logs, setLogs] = useState<LogFileEntry[]>([]);
  const [selectedLogName, setSelectedLogName] = useState<string | null>(null);
  const [selectedLogContent, setSelectedLogContent] = useState<string>("");

  const activeDeployOpRef = useRef<"install" | "uninstall" | null>(null);

  const lang = config.language;
  const s = t(lang);

  /** Re-reads host state; the package and drive selection are only seeded on `initial`. */
  const loadBootstrap = useCallback(async (initial: boolean) => {
    const data = await ipc.getBootstrap();
    setBootstrap(data);
    setConfig(data.config);
    if (initial) {
      setSelectedPkg(data.detected_package);
      setSelectedDrive(pickDefaultDrive(data.config.default_drive, data.host.drives));
    }
  }, []);

  const startApp = useCallback(async () => {
    setBootstrapError(null);
    try {
      await loadBootstrap(true);
    } catch (err) {
      setBootstrapError(parseStructuredError(err));
    }
  }, [loadBootstrap]);

  const refreshInventory = useCallback(async () => {
    setInventoryLoading(true);
    setInventoryError(null);
    try {
      setInventory(await ipc.getUninstallInventory());
    } catch (err) {
      setInventoryError(parseStructuredError(err));
    } finally {
      setInventoryLoading(false);
    }
  }, []);

  const refreshLogs = useCallback(async () => {
    let entries: LogFileEntry[];
    try {
      entries = await ipc.listLogs();
    } catch {
      entries = [];
    }
    setLogs(entries);
    if (entries.length === 0) {
      setSelectedLogName(null);
      setSelectedLogContent("");
      return;
    }
    const target =
      selectedLogName && entries.some((e) => e.file_name === selectedLogName)
        ? selectedLogName
        : entries[0].file_name;
    setSelectedLogName(target);
    try {
      setSelectedLogContent(await ipc.readLog(target));
    } catch {
      setSelectedLogContent("");
    }
  }, [selectedLogName]);

  useEffect(() => {
    startApp();
  }, [startApp]);

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  useEffect(() => {
    const root = document.documentElement;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => root.classList.toggle("dark", config.theme === "dark" || (config.theme === "system" && mq.matches));
    apply();
    if (config.theme !== "system") return;
    mq.addEventListener("change", apply);
    return () => mq.removeEventListener("change", apply);
  }, [config.theme]);

  useEffect(() => {
    // Outside the Tauri webview (plain browser preview) there is nothing to listen to;
    // the bootstrap error panel explains the failure.
    if (!("__TAURI_INTERNALS__" in window)) return;

    const unlistenDeploy = listen<DeploymentStepEvent>("deploy://progress", (event) => {
      const op = activeDeployOpRef.current;
      if (op === "install") {
        setInstallSteps((prev) => [...prev, event.payload]);
      } else if (op === "uninstall") {
        setUninstallSteps((prev) => [...prev, event.payload]);
      }
    });
    const unlistenDownload = listen<ipc.WireDownloadProgress>("download://progress", (event) => {
      setDownloadProgress(ipc.toDownloadProgress(event.payload));
    });
    const unlistenDrop = getCurrentWebview().onDragDropEvent(async (event) => {
      const payload = event.payload;
      if (payload.type === "enter" || payload.type === "over") {
        setDragOver(true);
      } else if (payload.type === "leave") {
        setDragOver(false);
      } else if (payload.type === "drop") {
        setDragOver(false);
        const target = payload.paths.find((p) => /\.(msix|msixbundle)$/i.test(p));
        if (target) {
          setTab("install");
          await inspectAndSelect(target);
        }
      }
    });
    return () => {
      unlistenDeploy.then((fn) => fn());
      unlistenDownload.then((fn) => fn());
      unlistenDrop.then((fn) => fn());
    };
  }, []);

  const saveConfig = async (next: PortableConfig) => {
    setConfig(next);
    try {
      await ipc.updateConfig(next);
    } catch {
      // Persisting preferences is best effort; the GUI keeps working with in-memory settings.
    }
  };

  const inspectAndSelect = async (path: string) => {
    try {
      setSelectedPkg(await ipc.inspectPackage(path));
      setDetectError(null);
    } catch (err) {
      setDetectError(parseStructuredError(err).message);
    }
  };

  const handleInstall = async (req: InstallRequest) => {
    activeDeployOpRef.current = "install";
    setInstallBusy(true);
    setInstallSteps([]);
    setInstallResult(null);
    setInstallError(null);
    try {
      if (req.install_drive && req.install_drive !== config.default_drive) {
        await saveConfig({ ...config, default_drive: req.install_drive });
      }
      setInstallResult(await ipc.startInstall(req));
      await loadBootstrap(false);
      // The installed version changed; refresh the relation shown for the selected package.
      await inspectAndSelect(req.package_path);
    } catch (err) {
      setInstallError(parseStructuredError(err));
    } finally {
      activeDeployOpRef.current = null;
      setInstallBusy(false);
    }
  };

  const handleDownload = async (req: DownloadRequest) => {
    setDownloadBusy(true);
    setDownloadProgress(null);
    setDownloadResult(null);
    setDownloadError(null);
    try {
      if (req.arch !== config.last_download_arch) {
        await saveConfig({ ...config, last_download_arch: req.arch });
      }
      setDownloadResult(await ipc.startDownload(req));
      await loadBootstrap(false);
    } catch (err) {
      setDownloadError(parseStructuredError(err));
    } finally {
      setDownloadBusy(false);
    }
  };

  const handleGoToInstall = async () => {
    if (downloadResult) {
      await inspectAndSelect(downloadResult.msix_path);
    }
    setTab("install");
  };

  const handleUninstall = async (req: UninstallRequest) => {
    activeDeployOpRef.current = "uninstall";
    setUninstallBusy(true);
    setUninstallSteps([]);
    setUninstallResult(null);
    setUninstallError(null);
    try {
      setUninstallResult(await ipc.startUninstall(req));
      await refreshInventory();
      await loadBootstrap(false);
    } catch (err) {
      setUninstallError(parseStructuredError(err));
    } finally {
      activeDeployOpRef.current = null;
      setUninstallBusy(false);
    }
  };

  const handleSelectLog = async (name: string) => {
    setSelectedLogName(name);
    try {
      setSelectedLogContent(await ipc.readLog(name));
    } catch {
      setSelectedLogContent("");
    }
  };

  if (!bootstrap) {
    if (bootstrapError) {
      return (
        <div className="h-screen flex items-center justify-center bg-[var(--surface-canvas)] px-6">
          <div
            role="alert"
            className="w-full max-w-lg rounded-2xl border border-[var(--status-danger-border)] bg-[var(--surface-panel)] p-5 space-y-3"
          >
            <div className="flex items-center gap-2 text-sm font-semibold text-[var(--status-danger)]">
              <AlertIcon className="w-4 h-4 shrink-0" />
              <span>{s.bootFailedTitle}</span>
            </div>
            <div className="font-mono-tabular text-xs text-[var(--ink-secondary)] break-all select-text">
              [{bootstrapError.code}] {bootstrapError.message}
            </div>
            {bootstrapError.hint && (
              <div className="text-xs text-[var(--ink-muted)]">{bootstrapError.hint}</div>
            )}
            <button
              type="button"
              onClick={startApp}
              className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] hover:bg-[var(--surface-well)] text-xs font-medium text-[var(--ink-primary)] transition"
            >
              <RefreshIcon className="w-3.5 h-3.5 text-[var(--ink-secondary)]" />
              <span>{s.bootRetry}</span>
            </button>
          </div>
        </div>
      );
    }
    return (
      <div className="h-screen flex items-center justify-center bg-[var(--surface-canvas)] text-sm text-[var(--ink-muted)] gap-2.5">
        <IconBrand className="w-6 h-6" />
        <span>{s.bootLoading}</span>
      </div>
    );
  }

  const { host } = bootstrap;
  const installedVer = host.installed_packages[0]?.version ?? null;
  const osShort = compactOsLabel(host.os_caption, host.os_build, host.arch);

  const navItems = [
    { id: "install" as const, label: s.navInstall, icon: InstallIcon, busy: installBusy },
    { id: "download" as const, label: s.navDownload, icon: DownloadIcon, busy: downloadBusy },
    { id: "uninstall" as const, label: s.navUninstall, icon: TrashIcon, busy: uninstallBusy },
    { id: "logs" as const, label: s.navLogs, icon: LogsIcon, busy: false },
  ];

  const themeOptions: { id: ThemeMode; label: string; icon: typeof MonitorIcon }[] = [
    { id: "system", label: s.themeSystem, icon: MonitorIcon },
    { id: "light", label: s.themeLight, icon: SunIcon },
    { id: "dark", label: s.themeDark, icon: MoonIcon },
  ];

  return (
    <div className="h-screen overflow-hidden flex flex-col bg-[var(--surface-canvas)] text-[var(--ink-primary)] select-none">
      {/* Global 52px Top Status Bar */}
      <header className="h-[52px] shrink-0 border-b border-[var(--border-hairline)] bg-[var(--surface-panel)] px-4 flex items-center justify-between gap-3">
        {/* Brand */}
        <div className="flex items-center gap-2.5 shrink-0">
          <IconBrand className="w-7 h-7 shrink-0" />
          <div className="flex items-baseline gap-2">
            <h1 className="text-[14px] font-semibold tracking-tight text-[var(--ink-primary)] whitespace-nowrap">
              {s.appTitle}
            </h1>
            <span className="hidden min-[1200px]:inline text-[11px] text-[var(--ink-muted)] whitespace-nowrap">
              {s.appSubtitle}
            </span>
          </div>
        </div>

        {/* Host Status Telemetry Pills */}
        <div className="flex items-center gap-1.5 min-w-0 overflow-hidden">
          <span
            className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full border border-[var(--border-hairline)] bg-[var(--surface-well)] text-[11px] font-mono-tabular text-[var(--ink-secondary)] whitespace-nowrap shrink-0"
            title={installedVer ? `${s.installedBadgePrefix}${installedVer}` : s.uninstalledBadge}
          >
            <span
              className={`w-1.5 h-1.5 rounded-full shrink-0 ${
                installedVer ? "bg-[var(--status-success)]" : "bg-[var(--ink-muted)]/50"
              }`}
            />
            <span>{installedVer ? `${s.installedBadgePrefix}${installedVer}` : s.uninstalledBadge}</span>
          </span>

          <span
            className="inline-flex items-center px-2.5 py-1 rounded-full border border-[var(--border-hairline)] bg-[var(--surface-well)] text-[11px] font-mono-tabular text-[var(--ink-secondary)] truncate max-w-[205px]"
            title={`${host.os_caption} (Build ${host.os_build}) · ${host.arch}`}
          >
            {osShort}
          </span>

          <span
            className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full border border-[var(--border-hairline)] bg-[var(--surface-well)] text-[11px] text-[var(--ink-secondary)] whitespace-nowrap shrink-0"
            title={host.is_elevated ? s.adminElevated : s.adminStandard}
          >
            <span
              className={`w-1.5 h-1.5 rounded-full shrink-0 ${
                host.is_elevated ? "bg-[var(--status-success)]" : "bg-[var(--status-warn)]"
              }`}
            />
            <span>{host.is_elevated ? s.adminShortElevated : s.adminShortStandard}</span>
          </span>

          <span
            className="hidden min-[960px]:inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full border border-[var(--border-hairline)] bg-[var(--surface-well)] text-[11px] text-[var(--ink-secondary)] whitespace-nowrap shrink-0"
            title={host.sideloading_enabled ? s.sideloadOn : s.sideloadOff}
          >
            <span
              className={`w-1.5 h-1.5 rounded-full shrink-0 ${
                host.sideloading_enabled ? "bg-[var(--status-success)]" : "bg-[var(--status-warn)]"
              }`}
            />
            <span>{host.sideloading_enabled ? s.sideloadShortOn : s.sideloadShortOff}</span>
          </span>
        </div>

        {/* Language & Theme Controls */}
        <div className="flex items-center gap-2 shrink-0">
          <div
            role="group"
            aria-label="Language"
            className="inline-flex items-center rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-well)] p-0.5 text-[11px] font-medium"
          >
            {(["zh-CN", "en-US"] as const).map((code) => {
              const active = lang === code;
              return (
                <button
                  key={code}
                  type="button"
                  aria-pressed={active}
                  onClick={() => saveConfig({ ...config, language: code })}
                  className={`px-2 py-1 rounded-md whitespace-nowrap transition ${
                    active
                      ? "bg-[var(--surface-panel)] text-[var(--ink-primary)] shadow-[0_1px_2px_rgba(0,0,0,0.06)]"
                      : "text-[var(--ink-muted)] hover:text-[var(--ink-primary)]"
                  }`}
                >
                  {code === "zh-CN" ? "中文" : "EN"}
                </button>
              );
            })}
          </div>

          <div
            role="group"
            aria-label="Theme"
            className="inline-flex items-center rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-well)] p-0.5"
          >
            {themeOptions.map((opt) => {
              const Icon = opt.icon;
              const active = config.theme === opt.id;
              return (
                <button
                  key={opt.id}
                  type="button"
                  title={opt.label}
                  aria-label={opt.label}
                  aria-pressed={active}
                  onClick={() => saveConfig({ ...config, theme: opt.id })}
                  className={`p-1.5 rounded-md transition ${
                    active
                      ? "bg-[var(--surface-panel)] text-[var(--accent)] shadow-[0_1px_2px_rgba(0,0,0,0.06)]"
                      : "text-[var(--ink-muted)] hover:text-[var(--ink-primary)]"
                  }`}
                >
                  <Icon className="w-3.5 h-3.5" />
                </button>
              );
            })}
          </div>
        </div>
      </header>

      {!bootstrap.platform_supported && (
        <div className="shrink-0 px-4 py-1.5 border-b border-[var(--status-warn-border)] bg-[var(--status-warn-soft)] text-[11px] text-[var(--status-warn)]">
          {s.nonWindowsBanner}
        </div>
      )}

      {/* Main Split Body */}
      <div className="flex-1 min-h-0 flex overflow-hidden">
        {/* Left Navigation Rail (216px fixed) */}
        <aside className="w-[216px] shrink-0 border-r border-[var(--border-hairline)] bg-[var(--surface-canvas)] p-3 flex flex-col justify-between gap-3">
          <nav className="space-y-1" aria-label="Primary Navigation">
            {navItems.map((item) => {
              const Icon = item.icon;
              const active = tab === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => {
                    setTab(item.id);
                    if (item.id === "uninstall") refreshInventory();
                    if (item.id === "logs") refreshLogs();
                  }}
                  className={`relative w-full flex items-center justify-between gap-2.5 px-3 py-2.5 rounded-xl text-[13px] transition border ${
                    active
                      ? "bg-[var(--surface-panel)] text-[var(--accent)] font-semibold border-[var(--border-hairline)] shadow-[0_1px_2px_rgba(0,0,0,0.04)]"
                      : "bg-transparent text-[var(--ink-secondary)] font-medium border-transparent hover:bg-[var(--surface-well)]/75 hover:text-[var(--ink-primary)]"
                  }`}
                >
                  {active && (
                    <span className="absolute left-0 top-2 bottom-2 w-[3px] rounded-r-full bg-[var(--accent)]" />
                  )}
                  <span className="flex items-center gap-2.5 min-w-0">
                    <Icon className="w-4 h-4 shrink-0" />
                    <span className="truncate">{item.label}</span>
                  </span>
                  {item.busy && (
                    <span className="w-2 h-2 rounded-full bg-[var(--accent)] animate-pulse shrink-0" />
                  )}
                </button>
              );
            })}
          </nav>

          {/* Bottom Pinned Portable Mode Status Card */}
          <div className="rounded-xl border border-[var(--border-hairline)] bg-[var(--surface-panel)] p-3 space-y-2.5">
            <div className="flex items-center justify-between gap-2">
              <span className="inline-flex items-center gap-1.5 text-xs font-semibold text-[var(--ink-primary)]">
                <span
                  className={`w-1.5 h-1.5 rounded-full ${
                    host.portable_paths.read_only_mode
                      ? "bg-[var(--status-warn)]"
                      : "bg-[var(--status-success)]"
                  }`}
                />
                {s.portableTitle}
              </span>
              <span
                title={host.portable_paths.read_only_mode ? s.readOnlyTip : host.portable_paths.exe_dir}
                className={`px-1.5 py-0.5 rounded text-[10px] font-medium whitespace-nowrap ${
                  host.portable_paths.read_only_mode
                    ? "bg-[var(--status-warn-soft)] text-[var(--status-warn)]"
                    : "bg-[var(--status-success-soft)] text-[var(--status-success)]"
                }`}
              >
                {host.portable_paths.read_only_mode ? s.portableReadOnly : s.portableWritable}
              </span>
            </div>

            <div className="text-[11px] text-[var(--ink-muted)] leading-snug">
              {selectedPkg ? s.pkgReadyOne : s.pkgReadyNone}
            </div>

            {host.portable_paths.read_only_mode && (
              <div className="text-[10px] text-[var(--status-warn)] leading-snug">
                {s.readOnlyTip}
              </div>
            )}

            <button
              type="button"
              onClick={() => openPath(host.portable_paths.pkg_dir)}
              className="w-full inline-flex items-center justify-center gap-1.5 px-2.5 py-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-subtle)] hover:bg-[var(--surface-well)] text-xs font-medium text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] transition"
            >
              <FolderIcon className="w-3.5 h-3.5" />
              <span>{s.openDirBtn}</span>
            </button>
          </div>
        </aside>

        {/* Active View Workspace */}
        <main className="flex-1 min-w-0 min-h-0 flex flex-col overflow-hidden bg-[var(--surface-canvas)]">
          {tab === "install" && (
            <InstallView
              host={host}
              lang={lang}
              selectedPkg={selectedPkg}
              detectError={detectError}
              selectedDrive={selectedDrive}
              onDriveChange={setSelectedDrive}
              onInspectPackage={inspectAndSelect}
              onInstall={handleInstall}
              busy={installBusy}
              steps={installSteps}
              installResult={installResult}
              installError={installError}
            />
          )}
          {tab === "download" && (
            <DownloadView
              hostArch={host.arch}
              initialArch={config.last_download_arch}
              defaultOutDir={host.portable_paths.pkg_dir}
              lang={lang}
              busy={downloadBusy}
              progress={downloadProgress}
              result={downloadResult}
              error={downloadError}
              onStartDownload={handleDownload}
              onCancelDownload={ipc.cancelDownload}
              onGoToInstall={handleGoToInstall}
            />
          )}
          {tab === "uninstall" && (
            <UninstallView
              inventory={inventory}
              inventoryLoading={inventoryLoading}
              inventoryError={inventoryError}
              lang={lang}
              busy={uninstallBusy}
              steps={uninstallSteps}
              result={uninstallResult}
              error={uninstallError}
              onRefresh={refreshInventory}
              onUninstall={handleUninstall}
            />
          )}
          {tab === "logs" && (
            <LogsView
              lang={lang}
              host={host}
              logs={logs}
              selectedLogName={selectedLogName}
              selectedLogContent={selectedLogContent}
              onRefresh={refreshLogs}
              onSelectLog={handleSelectLog}
            />
          )}
        </main>
      </div>

      {/* Window-Wide Drag-and-Drop Hover Overlay */}
      {dragOver && (
        <div className="fixed inset-0 z-50 pointer-events-none bg-[var(--surface-canvas)]/85 backdrop-blur-[2px] p-6 flex items-center justify-center">
          <div className="w-full h-full rounded-2xl border-2 border-dashed border-[var(--accent)] bg-[var(--accent-soft)] flex flex-col items-center justify-center gap-3 text-center px-6">
            <div className="w-12 h-12 rounded-2xl bg-[var(--surface-panel)] border border-[var(--accent-border)] text-[var(--accent)] flex items-center justify-center shadow-xs">
              <PackageIcon className="w-6 h-6" />
            </div>
            <div className="text-base font-semibold text-[var(--ink-primary)]">
              {s.dropOverlayTitle}
            </div>
            <div className="text-xs text-[var(--ink-secondary)] max-w-md">{s.dropOverlaySub}</div>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;

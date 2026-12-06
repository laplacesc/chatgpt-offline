import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { openPath } from "@tauri-apps/plugin-opener";
import { t } from "./i18n";
import {
  BootstrapState,
  DeploymentStepEvent,
  DownloadProgressEvent,
  DownloadResult,
  InspectedPackage,
  InstallResult,
  Language,
  LogEntrySummary,
  NavTab,
  StructuredError,
  ThemeMode,
  UninstallInventory,
  UninstallResult,
} from "./types";
import {
  IconBrand,
  IconClean,
  IconDownload,
  IconInstall,
  IconMoon,
  IconSun,
  IconTerminal,
  IconTranslate,
} from "./components/Icons";
import { InstallView } from "./components/InstallView";
import { DownloadView } from "./components/DownloadView";
import { UninstallView } from "./components/UninstallView";
import { LogsView } from "./components/LogsView";

const isTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const MOCK_BOOTSTRAP: BootstrapState = {
  platform_supported: false,
  config: {
    language: "zh-CN",
    theme: "light",
    default_drive: "C:\\",
    last_download_arch: "x64",
  },
  local_package: null,
  host: {
    os_build: 22631,
    os_caption: "Preview Host",
    arch: "x64",
    is_elevated: false,
    current_user_sid: "S-1-5-21-PREVIEW",
    sideloading_enabled: true,
    installed_packages: [],
    provisioned_present: false,
    service_status: { exists: false, state: "NotFound", query_code: 1060 },
    drives: [
      {
        letter: "C",
        root: "C:\\",
        volume_name: "System",
        file_system: "NTFS",
        is_fixed: true,
        free_bytes: 42 * 1024 * 1024 * 1024,
        total_bytes: 256 * 1024 * 1024 * 1024,
      },
      {
        letter: "D",
        root: "D:\\",
        volume_name: "Data",
        file_system: "NTFS",
        is_fixed: true,
        free_bytes: 120 * 1024 * 1024 * 1024,
        total_bytes: 512 * 1024 * 1024 * 1024,
      },
    ],
    portable_paths: {
      exe_dir: ".",
      pkg_dir: "./pkg",
      log_dir: "./logs",
      config_path: "./config.json",
      read_only_mode: false,
    },
  },
};

function parseError(err: unknown): StructuredError {
  if (typeof err === "object" && err !== null && "code" in err && "message" in err) {
    return err as StructuredError;
  }
  return { code: "E_UNKNOWN", message: String(err) };
}

export function App() {
  const [bootstrap, setBootstrap] = useState<BootstrapState>(MOCK_BOOTSTRAP);
  const [tab, setTab] = useState<NavTab>("install");
  const [lang, setLang] = useState<Language>("zh-CN");
  const [theme, setTheme] = useState<ThemeMode>("light");
  const [systemDark, setSystemDark] = useState<boolean>(() =>
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-color-scheme: dark)").matches
  );
  const effectiveDark = theme === "dark" || (theme === "system" && systemDark);

  // Install state
  const [pkg, setPkg] = useState<InspectedPackage | null>(null);
  const [dragActive, setDragActive] = useState(false);
  const [selectedDrive, setSelectedDrive] = useState("C:\\");
  const [installForce, setInstallForce] = useState(false);
  const [skipProvision, setSkipProvision] = useState(false);
  const [allowDowngrade, setAllowDowngrade] = useState(false);
  const [installBusy, setInstallBusy] = useState(false);
  const [deploySteps, setDeploySteps] = useState<DeploymentStepEvent[]>([]);
  const [installResult, setInstallResult] = useState<InstallResult | null>(null);
  const [installError, setInstallError] = useState<StructuredError | null>(null);

  // Download state
  const [dlArch, setDlArch] = useState<"x64" | "arm64">("x64");
  const [dlOutDir, setDlOutDir] = useState("./pkg");
  const [dlForce, setDlForce] = useState(false);
  const [downloading, setDownloading] = useState(false);
  const [msixProgress, setMsixProgress] = useState<DownloadProgressEvent | null>(null);
  const [licenseProgress, setLicenseProgress] = useState<DownloadProgressEvent | null>(null);
  const [dlResult, setDlResult] = useState<DownloadResult | null>(null);
  const [dlError, setDlError] = useState<StructuredError | null>(null);

  // Uninstall state
  const [inventory, setInventory] = useState<UninstallInventory | null>(null);
  const [unForce, setUnForce] = useState(false);
  const [removeUserData, setRemoveUserData] = useState(false);
  const [removeCliConfig, setRemoveCliConfig] = useState(false);
  const [unBusy, setUnBusy] = useState(false);
  const [unSteps, setUnSteps] = useState<DeploymentStepEvent[]>([]);
  const [unResult, setUnResult] = useState<UninstallResult | null>(null);
  const [unError, setUnError] = useState<StructuredError | null>(null);

  // Logs state
  const [logs, setLogs] = useState<LogEntrySummary[]>([]);
  const [selectedLogPath, setSelectedLogPath] = useState<string | null>(null);
  const [selectedLogContent, setSelectedLogContent] = useState("");

  const refreshBootstrap = async () => {
    if (!isTauri()) return;
    try {
      const data = await invoke<BootstrapState>("get_app_bootstrap");
      setBootstrap(data);
      setLang(data.config.language);
      setTheme(data.config.theme);
      setPkg(data.local_package ?? null);
      setDlOutDir(data.host.portable_paths.pkg_dir);
      if (data.config.last_download_arch === "arm64" || data.host.arch === "arm64") {
        setDlArch("arm64");
      } else {
        setDlArch("x64");
      }
      if (data.config.default_drive) {
        setSelectedDrive(data.config.default_drive);
      } else if (data.host.drives.length > 0) {
        setSelectedDrive(data.host.drives[0].root);
      }
    } catch (e) {
      setInstallError(parseError(e));
    }
  };

  const refreshInventory = async () => {
    if (!isTauri()) return;
    try {
      const inv = await invoke<UninstallInventory>("get_uninstall_inventory");
      setInventory(inv);
    } catch {
      // ignore on unsupported host
    }
  };

  const refreshLogs = async () => {
    if (!isTauri()) return;
    try {
      const list = await invoke<LogEntrySummary[]>("list_logs");
      setLogs(list);
      if (list.length > 0) {
        const target = selectedLogPath && list.some((l) => l.path === selectedLogPath)
          ? selectedLogPath
          : list[0].path;
        setSelectedLogPath(target);
        const content = await invoke<string>("read_log", { path: target });
        setSelectedLogContent(content);
      } else {
        setSelectedLogPath(null);
        setSelectedLogContent("");
      }
    } catch {
      // ignore
    }
  };

  useEffect(() => {
    refreshBootstrap();
  }, []);

  useEffect(() => {
    if (typeof window === "undefined" || typeof window.matchMedia !== "function") return;
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    setSystemDark(media.matches);
    const onChange = (ev: MediaQueryListEvent) => setSystemDark(ev.matches);
    media.addEventListener("change", onChange);
    return () => media.removeEventListener("change", onChange);
  }, []);

  useEffect(() => {
    document.documentElement.classList.toggle("dark", effectiveDark);
  }, [effectiveDark]);

  useEffect(() => {
    if (!isTauri()) return;
    let unlistenDeploy: (() => void) | undefined;
    let unlistenDl: (() => void) | undefined;
    let unlistenDrop: (() => void) | undefined;

    (async () => {
      unlistenDeploy = await listen<DeploymentStepEvent>("deploy://progress", (ev) => {
        setDeploySteps((prev) => [...prev, ev.payload]);
        setUnSteps((prev) => [...prev, ev.payload]);
      });
      unlistenDl = await listen<DownloadProgressEvent>("download://progress", (ev) => {
        if (ev.payload.artifact.toLowerCase().includes("license")) {
          setLicenseProgress(ev.payload);
        } else {
          setMsixProgress(ev.payload);
        }
      });
      unlistenDrop = await getCurrentWebview().onDragDropEvent(async (ev) => {
        if (ev.payload.type === "over" || ev.payload.type === "enter") {
          setDragActive(true);
        } else if (ev.payload.type === "leave") {
          setDragActive(false);
        } else if (ev.payload.type === "drop") {
          setDragActive(false);
          const candidate = ev.payload.paths.find((p) =>
            /\.(msix|msixbundle)$/i.test(p)
          );
          if (candidate) {
            try {
              const inspected = await invoke<InspectedPackage>("inspect_package", {
                path: candidate,
              });
              setPkg(inspected);
              setInstallError(null);
              setTab("install");
            } catch (e) {
              setInstallError(parseError(e));
            }
          }
        }
      });
    })();

    return () => {
      unlistenDeploy?.();
      unlistenDl?.();
      unlistenDrop?.();
    };
  }, []);

  useEffect(() => {
    if (tab === "uninstall") refreshInventory();
    if (tab === "logs") refreshLogs();
  }, [tab]);

  const persistPrefs = async (nextLang: Language, nextTheme: ThemeMode) => {
    if (!isTauri()) return;
    try {
      await invoke("update_config", {
        language: nextLang,
        theme: nextTheme,
        defaultDrive: selectedDrive,
        lastDownloadArch: dlArch,
      });
    } catch {
      // non-fatal on read-only fallback
    }
  };

  const handleToggleLang = () => {
    const next: Language = lang === "zh-CN" ? "en-US" : "zh-CN";
    setLang(next);
    persistPrefs(next, theme);
  };

  const handleToggleTheme = () => {
    const next: ThemeMode = effectiveDark ? "light" : "dark";
    setTheme(next);
    persistPrefs(lang, next);
  };

  const handleBrowsePackage = async () => {
    if (!isTauri()) return;
    const picked = await openDialog({
      multiple: false,
      filters: [{ name: "MSIX Package", extensions: ["msix", "msixbundle"] }],
    });
    if (typeof picked === "string") {
      try {
        const inspected = await invoke<InspectedPackage>("inspect_package", { path: picked });
        setPkg(inspected);
        setInstallError(null);
      } catch (e) {
        setInstallError(parseError(e));
      }
    }
  };

  const handleInstall = async () => {
    if (!pkg || !isTauri()) return;
    setInstallBusy(true);
    setDeploySteps([]);
    setInstallResult(null);
    setInstallError(null);
    try {
      const res = await invoke<InstallResult>("start_install", {
        req: {
          package_path: pkg.path,
          install_drive: selectedDrive,
          force: installForce,
          skip_provision: skipProvision,
          allow_downgrade: allowDowngrade,
        },
      });
      setInstallResult(res);
      await refreshBootstrap();
    } catch (e) {
      setInstallError(parseError(e));
    } finally {
      setInstallBusy(false);
    }
  };

  const handleBrowseDownloadDir = async () => {
    if (!isTauri()) return;
    const picked = await openDialog({ directory: true, multiple: false });
    if (typeof picked === "string") {
      setDlOutDir(picked);
    }
  };

  const handleStartDownload = async () => {
    if (!isTauri()) return;
    setDownloading(true);
    setMsixProgress(null);
    setLicenseProgress(null);
    setDlResult(null);
    setDlError(null);
    try {
      const res = await invoke<DownloadResult>("start_download", {
        req: {
          arch: dlArch,
          out_dir: dlOutDir,
          force: dlForce,
        },
      });
      setDlResult(res);
      await refreshBootstrap();
    } catch (e) {
      setDlError(parseError(e));
    } finally {
      setDownloading(false);
    }
  };

  const handleCancelDownload = async () => {
    if (!isTauri()) return;
    await invoke("cancel_download");
  };

  const handleUseInInstall = async (msixPath: string) => {
    if (isTauri()) {
      try {
        const inspected = await invoke<InspectedPackage>("inspect_package", { path: msixPath });
        setPkg(inspected);
      } catch (e) {
        setInstallError(parseError(e));
      }
    }
    setTab("install");
  };

  const handleUninstall = async () => {
    if (!isTauri()) return;
    setUnBusy(true);
    setUnSteps([]);
    setUnResult(null);
    setUnError(null);
    try {
      const res = await invoke<UninstallResult>("start_uninstall", {
        req: {
          force: unForce,
          remove_user_data: removeUserData,
          remove_cli_config: removeCliConfig,
          clean_firewall: false,
        },
      });
      setUnResult(res);
      await refreshInventory();
      await refreshBootstrap();
    } catch (e) {
      setUnError(parseError(e));
    } finally {
      setUnBusy(false);
    }
  };

  const handleSelectLog = async (path: string) => {
    setSelectedLogPath(path);
    if (!isTauri()) return;
    try {
      const text = await invoke<string>("read_log", { path });
      setSelectedLogContent(text);
    } catch {
      // ignore
    }
  };

  const handleOpenLogsFolder = async () => {
    if (!isTauri()) return;
    try {
      await openPath(bootstrap.host.portable_paths.log_dir);
    } catch {
      // ignore
    }
  };

  const dict = t(lang);
  const navItems: { id: NavTab; label: string; icon: React.ReactNode }[] = [
    { id: "install", label: dict.navInstall, icon: <IconInstall /> },
    { id: "download", label: dict.navDownload, icon: <IconDownload /> },
    { id: "uninstall", label: dict.navUninstall, icon: <IconClean /> },
    { id: "logs", label: dict.navLogs, icon: <IconTerminal /> },
  ];

  return (
    <div className="h-screen w-screen flex bg-white dark:bg-zinc-900 text-zinc-900 dark:text-zinc-100 overflow-hidden">
      {/* Left 200px Sidebar */}
      <aside className="w-[200px] h-full p-3 flex flex-col justify-between bg-zinc-50 dark:bg-zinc-950/60 border-r border-zinc-200 dark:border-zinc-800 shrink-0">
        <div className="space-y-4">
          {/* Brand Header */}
          <div className="px-2 pt-1 pb-2 flex items-center gap-2.5">
            <div className="w-8 h-8 rounded-lg bg-[#10A37F]/12 border border-[#10A37F]/25 flex items-center justify-center text-[#10A37F] shrink-0">
              <IconBrand className="w-4 h-4" />
            </div>
            <div className="min-w-0">
              <div className="text-xs font-bold leading-tight truncate">{dict.appTitle}</div>
              <div className="flex items-center gap-1 mt-0.5">
                <span className="px-1.5 py-0.5 text-[10px] font-medium rounded bg-zinc-200/80 dark:bg-zinc-800 text-zinc-600 dark:text-zinc-300">
                  {dict.portableBadge}
                </span>
                {bootstrap.host.portable_paths.read_only_mode && (
                  <span className="px-1.5 py-0.5 text-[10px] font-medium rounded bg-amber-100 dark:bg-amber-950 text-amber-700 dark:text-amber-300">
                    RO
                  </span>
                )}
              </div>
            </div>
          </div>

          {/* 4 Navigation Tabs */}
          <nav className="space-y-1">
            {navItems.map((item) => {
              const active = tab === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => setTab(item.id)}
                  className={`w-full flex items-center gap-2.5 py-2 px-2.5 rounded-r-lg text-xs border-l-2 cursor-pointer focus:outline-none focus-visible:ring-2 focus-visible:ring-[#10A37F]/40 ${
                    active
                      ? "text-[#10A37F] font-semibold border-[#10A37F] bg-[#10A37F]/8 dark:bg-[#10A37F]/12"
                      : "text-zinc-600 dark:text-zinc-400 border-transparent hover:bg-zinc-200/60 dark:hover:bg-zinc-800/70 hover:text-zinc-900 dark:hover:text-zinc-100"
                  }`}
                >
                  {item.icon}
                  <span className="truncate">{item.label}</span>
                </button>
              );
            })}
          </nav>
        </div>

        {/* Footer Controls */}
        <div className="pt-2 border-t border-zinc-200/80 dark:border-zinc-800 space-y-1">
          <button
            type="button"
            onClick={handleToggleLang}
            className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg text-[11px] font-medium text-zinc-600 dark:text-zinc-400 hover:bg-zinc-200/60 dark:hover:bg-zinc-800/70 cursor-pointer"
          >
            <span className="flex items-center gap-2">
              <IconTranslate className="w-3.5 h-3.5" />
              <span>EN / 中文</span>
            </span>
            <span className="font-mono-tech text-[10px] px-1.5 py-0.5 rounded bg-zinc-200/70 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300">
              {lang === "zh-CN" ? "中文" : "EN"}
            </span>
          </button>

          <button
            type="button"
            onClick={handleToggleTheme}
            className="w-full flex items-center justify-between px-2.5 py-1.5 rounded-lg text-[11px] font-medium text-zinc-600 dark:text-zinc-400 hover:bg-zinc-200/60 dark:hover:bg-zinc-800/70 cursor-pointer"
          >
            <span className="flex items-center gap-2">
              {effectiveDark ? <IconSun className="w-3.5 h-3.5" /> : <IconMoon className="w-3.5 h-3.5" />}
              <span>{dict.themeToggle}</span>
            </span>
            <span className="font-mono-tech text-[10px] px-1.5 py-0.5 rounded bg-zinc-200/70 dark:bg-zinc-800 text-zinc-700 dark:text-zinc-300">
              {theme === "system" ? dict.themeSystem : effectiveDark ? dict.themeDark : dict.themeLight}
            </span>
          </button>
        </div>
      </aside>

      {/* Main Content */}
      <main className="flex-1 h-full flex flex-col p-5 min-w-0 overflow-hidden">
        {!bootstrap.platform_supported && (
          <div className="mb-3 px-3 py-1.5 rounded-lg border border-amber-200 dark:border-amber-900 bg-amber-50 dark:bg-amber-950/30 text-[11px] text-amber-800 dark:text-amber-300 shrink-0">
            {dict.nonWindowsBanner}
          </div>
        )}

        <div className="flex-1 min-h-0">
          {tab === "install" && (
            <InstallView
              lang={lang}
              host={bootstrap.host}
              pkg={pkg}
              dragActive={dragActive}
              selectedDrive={selectedDrive}
              onSelectDrive={setSelectedDrive}
              force={installForce}
              onToggleForce={setInstallForce}
              skipProvision={skipProvision}
              onToggleSkipProvision={setSkipProvision}
              allowDowngrade={allowDowngrade}
              onToggleAllowDowngrade={setAllowDowngrade}
              onBrowse={handleBrowsePackage}
              onInstall={handleInstall}
              busy={installBusy}
              steps={deploySteps}
              result={installResult}
              error={installError}
              platformSupported={bootstrap.platform_supported}
            />
          )}

          {tab === "download" && (
            <DownloadView
              lang={lang}
              arch={dlArch}
              onChangeArch={setDlArch}
              outDir={dlOutDir}
              onBrowseDir={handleBrowseDownloadDir}
              force={dlForce}
              onToggleForce={setDlForce}
              downloading={downloading}
              onStart={handleStartDownload}
              onCancel={handleCancelDownload}
              msixProgress={msixProgress}
              licenseProgress={licenseProgress}
              result={dlResult}
              error={dlError}
              onUseInInstall={handleUseInInstall}
            />
          )}

          {tab === "uninstall" && (
            <UninstallView
              lang={lang}
              inventory={inventory}
              force={unForce}
              onToggleForce={setUnForce}
              removeUserData={removeUserData}
              onToggleRemoveUserData={setRemoveUserData}
              removeCliConfig={removeCliConfig}
              onToggleRemoveCliConfig={setRemoveCliConfig}
              busy={unBusy}
              steps={unSteps}
              result={unResult}
              error={unError}
              onRefresh={refreshInventory}
              onUninstall={handleUninstall}
              platformSupported={bootstrap.platform_supported}
            />
          )}

          {tab === "logs" && (
            <LogsView
              lang={lang}
              paths={bootstrap.host.portable_paths}
              logs={logs}
              selectedPath={selectedLogPath}
              selectedContent={selectedLogContent}
              onSelectLog={handleSelectLog}
              onRefreshLogs={refreshLogs}
              onOpenFolder={handleOpenLogsFolder}
            />
          )}
        </div>
      </main>
    </div>
  );
}

export default App;

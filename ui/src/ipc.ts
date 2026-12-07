// IPC adapter: the only place that knows the backend wire shapes
// (src-tauri/src/commands.rs and crates/chatgpt-core). Components consume the
// view-model types from `types.ts`; every gap between the two is noted here.
//
// Gaps relative to the claude-desktop-offline UI these components were ported from:
// - No Squirrel status, user SID, env-var inventory or `clean_env_vars` request:
//   the corresponding cards and options are not rendered.
// - The backend reports `processor_architecture` / `requires_service_privilege`
//   on the manifest and `version_relation` / `existing_version` on the package;
//   they are renamed below.
// - `trust_error` arrives as a StructuredError; the view shows its message.
// - Download progress carries `artifact` + `stage` instead of a phase and has no
//   resolved version (the version is only known from the final DownloadResult).
// - The backend reads the UI language from config.json, so no request takes `lang`.
// - The backend additionally returns `license_path` in DownloadResult and
//   `user_data_dir` / `cli_config_dir` in the uninstall inventory; both are shown.

import { invoke } from "@tauri-apps/api/core";
import type {
  AppBootstrap,
  DownloadPhase,
  DownloadProgressEvent,
  DownloadRequest,
  DownloadResult,
  HostStatus,
  InspectedPackage,
  InstallRequest,
  InstallResult,
  LogFileEntry,
  PortableConfig,
  StructuredError,
  UninstallInventory,
  UninstallRequest,
  UninstallResult,
  VersionRelation,
} from "./types";

interface WireManifest {
  name: string;
  version: string;
  processor_architecture: string;
  display_name: string | null;
  requires_service_privilege: boolean;
}

interface WireInspectedPackage {
  path: string;
  size_bytes: number;
  manifest: WireManifest;
  trusted: boolean;
  trust_error: StructuredError | null;
  /** Always one of the VersionRelation values (commands.rs `inspect_package_impl`). */
  version_relation: string;
  existing_version: string | null;
}

interface WireBootstrap {
  host: HostStatus;
  config: PortableConfig;
  local_package: WireInspectedPackage | null;
  platform_supported: boolean;
}

export interface WireDownloadProgress {
  /** `ChatGPT-<arch>.msix` or `ChatGPT-License.xml`. */
  artifact: string;
  downloaded_bytes: number;
  total_bytes: number | null;
  speed_bytes_per_sec: number;
  /** `transfer` while streaming, `verify` while checking the staged MSIX. */
  stage: string;
}

function toInspectedPackage(pkg: WireInspectedPackage): InspectedPackage {
  return {
    path: pkg.path,
    size_bytes: pkg.size_bytes,
    manifest: {
      name: pkg.manifest.name,
      version: pkg.manifest.version,
      architecture: pkg.manifest.processor_architecture,
      display_name: pkg.manifest.display_name,
      requires_service_elevation: pkg.manifest.requires_service_privilege,
    },
    trusted: pkg.trusted,
    trust_error: pkg.trust_error?.message ?? null,
    relation: pkg.version_relation as VersionRelation,
    installed_version: pkg.existing_version,
  };
}

export function toDownloadProgress(ev: WireDownloadProgress): DownloadProgressEvent {
  const phase: DownloadPhase = ev.artifact.toLowerCase().endsWith(".xml")
    ? "license"
    : ev.stage === "verify"
      ? "verify"
      : "msix";
  return {
    file: ev.artifact,
    phase,
    downloaded_bytes: ev.downloaded_bytes,
    total_bytes: ev.total_bytes,
    speed_bytes_per_sec: ev.speed_bytes_per_sec,
  };
}

export async function getBootstrap(): Promise<AppBootstrap> {
  const data = await invoke<WireBootstrap>("get_app_bootstrap");
  return {
    host: data.host,
    config: data.config,
    detected_package: data.local_package ? toInspectedPackage(data.local_package) : null,
    platform_supported: data.platform_supported,
  };
}

export async function inspectPackage(path: string): Promise<InspectedPackage> {
  return toInspectedPackage(await invoke<WireInspectedPackage>("inspect_package", { path }));
}

export async function updateConfig(config: PortableConfig): Promise<void> {
  await invoke("update_config", {
    language: config.language,
    theme: config.theme,
    defaultDrive: config.default_drive,
    lastDownloadArch: config.last_download_arch,
  });
}

export function startInstall(req: InstallRequest): Promise<InstallResult> {
  return invoke<InstallResult>("start_install", { req });
}

export function startDownload(req: DownloadRequest): Promise<DownloadResult> {
  return invoke<DownloadResult>("start_download", { req });
}

export function cancelDownload(): Promise<void> {
  return invoke<void>("cancel_download");
}

export function getUninstallInventory(): Promise<UninstallInventory> {
  return invoke<UninstallInventory>("get_uninstall_inventory");
}

export function startUninstall(req: UninstallRequest): Promise<UninstallResult> {
  return invoke<UninstallResult>("start_uninstall", { req });
}

export function listLogs(): Promise<LogFileEntry[]> {
  return invoke<LogFileEntry[]>("list_logs");
}

/** `name` is a bare file name from `list_logs`; the backend resolves it inside `log/`. */
export function readLog(name: string): Promise<string> {
  return invoke<string>("read_log", { name });
}

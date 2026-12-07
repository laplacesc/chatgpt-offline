// View-model types consumed by the components. Shapes that differ from the
// backend wire format are produced by the adapter in `ipc.ts`.

export type Language = "zh-CN" | "en-US";
export type ThemeMode = "system" | "light" | "dark";
export type NavTab = "install" | "download" | "uninstall" | "logs";

export interface PortablePaths {
  exe_dir: string;
  pkg_dir: string;
  log_dir: string;
  read_only_mode: boolean;
}

export interface PortableConfig {
  language: Language;
  theme: ThemeMode;
  default_drive: string | null;
  last_download_arch: string | null;
}

export interface DriveInfo {
  letter: string;
  root: string;
  volume_name: string;
  file_system: string;
  is_fixed: boolean;
  free_bytes: number;
  total_bytes: number;
}

export interface InstalledPackage {
  full_name: string;
  version: string;
  install_location: string | null;
}

export interface ServiceStatus {
  exists: boolean;
  state: string;
  query_code: number;
  orphan_registry_present: boolean;
}

export interface ServicingStatus {
  pending_reboot: boolean;
  reasons: string[];
}

export interface HostStatus {
  os_build: number;
  os_caption: string;
  arch: string;
  is_elevated: boolean;
  sideloading_enabled: boolean;
  drives: DriveInfo[];
  installed_packages: InstalledPackage[];
  provisioned_present: boolean;
  service_status: ServiceStatus;
  servicing_status: ServicingStatus;
  portable_paths: PortablePaths;
}

export interface MsixManifestInfo {
  name: string;
  version: string;
  architecture: string;
  display_name: string | null;
  requires_service_elevation: boolean;
}

export type VersionRelation = "fresh" | "upgrade" | "same" | "downgrade";

export interface InspectedPackage {
  path: string;
  size_bytes: number;
  manifest: MsixManifestInfo;
  trusted: boolean;
  trust_error: string | null;
  relation: VersionRelation;
  installed_version: string | null;
}

export interface AppBootstrap {
  host: HostStatus;
  config: PortableConfig;
  detected_package: InspectedPackage | null;
  platform_supported: boolean;
}

export interface InstallRequest {
  package_path: string;
  install_drive: string | null;
  force: boolean;
  skip_provision: boolean;
  allow_downgrade: boolean;
}

export interface InstallResult {
  action: string;
  installed_version: string;
  install_location: string | null;
  warning: string | null;
}

export interface DeploymentStepEvent {
  step: number;
  total_steps: number;
  message: string;
  progress_pct: number | null;
}

/** `msix`: package transfer, `verify`: manifest + signature check, `license`: license XML transfer. */
export type DownloadPhase = "msix" | "verify" | "license";

export interface DownloadProgressEvent {
  file: string;
  phase: DownloadPhase;
  downloaded_bytes: number;
  total_bytes: number | null;
  speed_bytes_per_sec: number;
}

export interface DownloadRequest {
  arch: string;
  out_dir: string;
  force: boolean;
}

export interface DownloadResult {
  msix_path: string;
  license_path: string;
  arch: string;
  version: string;
  size_bytes: number;
  reused: boolean;
}

export interface UninstallInventory {
  installed_packages: InstalledPackage[];
  provisioned_present: boolean;
  service_status: ServiceStatus;
  running_owned_pids: number[];
  user_data_dir: string | null;
  user_data_exists: boolean;
  cli_config_dir: string | null;
  cli_config_exists: boolean;
}

export interface UninstallRequest {
  force: boolean;
  remove_user_data: boolean;
  remove_cli_config: boolean;
  clean_firewall: boolean;
}

export interface UninstallResult {
  removed_packages: string[];
  removed_provisioned: boolean;
  service_absent_verified: boolean;
  terminated_pids: number[];
  removed_user_data: boolean;
  removed_cli_config: boolean;
  firewall_notice: string;
}

export interface LogFileEntry {
  file_name: string;
  size_bytes: number;
  modified_epoch_secs: number;
}

export interface StructuredError {
  code: string;
  message: string;
  hint: string | null;
  hresult: string | null;
}

export function parseStructuredError(err: unknown): StructuredError {
  if (typeof err === "object" && err !== null) {
    const rec = err as Record<string, unknown>;
    if (typeof rec.code === "string" && typeof rec.message === "string") {
      return {
        code: rec.code,
        message: rec.message,
        hint: typeof rec.hint === "string" ? rec.hint : null,
        hresult: typeof rec.hresult === "string" ? rec.hresult : null,
      };
    }
  }
  return {
    code: "E_UNKNOWN",
    message: err instanceof Error ? err.message : String(err),
    hint: null,
    hresult: null,
  };
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let val = bytes / 1024;
  let i = 0;
  while (val >= 1024 && i < units.length - 1) {
    val /= 1024;
    i++;
  }
  return `${val.toFixed(val >= 100 ? 0 : 2)} ${units[i]}`;
}

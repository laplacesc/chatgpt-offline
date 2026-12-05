export type Language = "zh-CN" | "en-US";
export type ThemeMode = "system" | "light" | "dark";
export type NavTab = "install" | "download" | "uninstall" | "logs";

export interface StructuredError {
  code: string;
  message: string;
  hresult?: string | null;
  hint?: string | null;
}

export interface PortablePaths {
  exe_dir: string;
  pkg_dir: string;
  log_dir: string;
  config_path: string;
  read_only_mode: boolean;
}

export interface PortableConfig {
  language: Language;
  theme: ThemeMode;
  default_drive?: string | null;
  last_download_arch?: string | null;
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
  name: string;
  family_name: string;
  full_name: string;
  version: string;
  publisher: string;
  install_location?: string | null;
}

export interface ServiceStatus {
  exists: boolean;
  state: string;
  query_code: number;
}

export interface HostStatus {
  os_build: number;
  os_caption: string;
  arch: string;
  is_elevated: boolean;
  current_user_sid: string;
  sideloading_enabled: boolean;
  installed_packages: InstalledPackage[];
  provisioned_present: boolean;
  service_status: ServiceStatus;
  drives: DriveInfo[];
  portable_paths: PortablePaths;
}

export interface MsixManifestInfo {
  name: string;
  publisher: string;
  version: string;
  processor_architecture: string;
  display_name?: string | null;
  requires_service_privilege: boolean;
}

export interface SignatureInfo {
  valid: boolean;
  status: string;
  signer_subject?: string | null;
  reason?: string | null;
}

export interface InspectedPackage {
  path: string;
  file_name: string;
  size_bytes: number;
  manifest: MsixManifestInfo;
  signature: SignatureInfo;
  trusted: boolean;
  trust_error?: StructuredError | null;
  version_relation: "fresh" | "upgrade" | "same" | "downgrade" | string;
  existing_version?: string | null;
  existing_drive?: string | null;
}

export interface BootstrapState {
  host: HostStatus;
  config: PortableConfig;
  local_package?: InspectedPackage | null;
  platform_supported: boolean;
}

export interface DeploymentStepEvent {
  step: number;
  total_steps: number;
  phase: string;
  message: string;
  progress_pct?: number | null;
  level: string;
}

export interface InstallRequest {
  package_path: string;
  install_drive?: string | null;
  force: boolean;
  skip_provision: boolean;
  allow_downgrade: boolean;
}

export interface InstallResult {
  action: string;
  installed_version: string;
  target_drive?: string | null;
  install_location?: string | null;
  provisioned: boolean;
  warning?: string | null;
  log_path?: string | null;
}

export interface DownloadProgressEvent {
  artifact: string;
  downloaded_bytes: number;
  total_bytes?: number | null;
  speed_bytes_per_sec: number;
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
  user_data_dir?: string | null;
  user_data_exists: boolean;
  cli_config_dir?: string | null;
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
  service_query_code: number;
  terminated_pids: number[];
  removed_user_data: boolean;
  removed_cli_config: boolean;
  firewall_notice: string;
  log_path?: string | null;
}

export interface LogEntrySummary {
  file_name: string;
  path: string;
  size_bytes: number;
  modified_epoch_secs: number;
}

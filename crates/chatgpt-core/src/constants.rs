pub const APP_PACKAGE_NAME: &str = "OpenAI.Codex";
pub const APP_FAMILY_NAME: &str = "OpenAI.Codex_2p2nqsd0c76g0";
pub const APP_DISPLAY_NAME: &str = "ChatGPT";
pub const APP_PUBLISHER: &str = "CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B";
pub const APP_SERVICE_NAME: &str = "CodexSandboxService.OpenAI.Codex";
pub const APP_SANDBOX_EXE_HINT: &str = "CodexSandbox";

pub const MIN_OS_BUILD: u32 = 19041;
pub const REQUIRED_FREE_BYTES: u64 = 3 * 1024 * 1024 * 1024;
pub const MIN_MSIX_SIZE_BYTES: u64 = 100 * 1024 * 1024;

pub const MSIX_X64_URL: &str = "https://persistent.oaistatic.com/codex-app-prod/ChatGPT-x64.msix";
pub const MSIX_ARM64_URL: &str = "https://persistent.oaistatic.com/codex-app-prod/ChatGPT-arm64.msix";
pub const LICENSE_URL: &str = "https://persistent.oaistatic.com/codex-app-prod/ChatGPT-License.xml";
pub const WEBVIEW2_EVERGREEN_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";

pub const PIPE_PREFIX: &str = r"\\.\pipe\chatgpt-offline-";

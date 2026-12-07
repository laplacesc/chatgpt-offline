use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Language {
    #[serde(rename = "zh-CN")]
    #[default]
    ZhCn,
    #[serde(rename = "en-US")]
    EnUs,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsgKey {
    FirewallPreserved,
    Webview2MissingTitle,
    Webview2MissingBody,
}

pub fn msg(lang: Language, key: MsgKey) -> &'static str {
    match (lang, key) {
        (Language::ZhCn, MsgKey::FirewallPreserved) => {
            "系统防火墙规则由 Windows 自动管理或用户手动配置，本工具不会主动删除防火墙规则。"
        }
        (Language::EnUs, MsgKey::FirewallPreserved) => {
            "Firewall rules are preserved by policy unless managed externally."
        }
        (Language::ZhCn, MsgKey::Webview2MissingTitle) => "ChatGPT Offline — 缺少 WebView2 Runtime",
        (Language::EnUs, MsgKey::Webview2MissingTitle) => "ChatGPT Offline — WebView2 Runtime Required",
        (Language::ZhCn, MsgKey::Webview2MissingBody) => {
            "当前 Windows 系统未安装 Microsoft Edge WebView2 Runtime，无法启动图形界面。\n\n\
            1. 请在联网设备下载离线安装包：\nhttps://go.microsoft.com/fwlink/p/?LinkId=2124703\n\n\
            2. 或者直接通过命令行模式运行本便携程序（无需 WebView2）：\nChatGPT-Offline.exe install --help"
        }
        (Language::EnUs, MsgKey::Webview2MissingBody) => {
            "Microsoft Edge WebView2 Runtime was not detected on this Windows host.\n\n\
            1. Download the offline WebView2 Evergreen Standalone Installer:\nhttps://go.microsoft.com/fwlink/p/?LinkId=2124703\n\n\
            2. Or run this portable executable in headless CLI mode without WebView2:\nChatGPT-Offline.exe install --help"
        }
    }
}

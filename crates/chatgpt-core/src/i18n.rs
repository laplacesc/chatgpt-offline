use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Language {
    #[serde(rename = "zh-CN")]
    #[default]
    ZhCn,
    #[serde(rename = "en-US")]
    EnUs,
}

impl Language {
    pub fn from_tag(tag: &str) -> Self {
        let lower = tag.trim().to_ascii_lowercase();
        if lower.starts_with("en") {
            Self::EnUs
        } else {
            Self::ZhCn
        }
    }

    pub fn as_tag(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en-US",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

pub fn msg(lang: Language, key: &str) -> &'static str {
    match (lang, key) {
        (Language::ZhCn, "read_only_notice") => {
            "当前运行目录不可写，日志和配置将自动保存至系统临时目录。"
        }
        (Language::EnUs, "read_only_notice") => {
            "Current executable directory is read-only; logs and config are redirected to temp storage."
        }
        (Language::ZhCn, "firewall_preserved") => {
            "系统防火墙规则由 Windows 自动管理或用户手动配置，本工具不会主动删除防火墙规则。"
        }
        (Language::EnUs, "firewall_preserved") => {
            "Firewall rules are preserved by policy unless managed externally."
        }
        (Language::ZhCn, "webview2_missing_title") => "缺少 Microsoft Edge WebView2 运行时",
        (Language::EnUs, "webview2_missing_title") => "Microsoft Edge WebView2 Runtime Missing",
        (Language::ZhCn, "webview2_missing_body") => {
            "图形界面需要 Microsoft Edge WebView2 Runtime。\n\n你可以：\n1. 从微软官网下载安装 Evergreen 安装包：\n   https://go.microsoft.com/fwlink/p/?LinkId=2124703\n2. 或直接在终端中使用静默命令行模式：\n   ChatGPT-Offline.exe install / download / uninstall / status"
        }
        (Language::EnUs, "webview2_missing_body") => {
            "The GUI requires Microsoft Edge WebView2 Runtime.\n\nOptions:\n1. Install the Evergreen runtime:\n   https://go.microsoft.com/fwlink/p/?LinkId=2124703\n2. Or use headless CLI commands directly:\n   ChatGPT-Offline.exe install / download / uninstall / status"
        }
        _ => "",
    }
}

import { useMemo, useState } from "react";
import { openPath } from "@tauri-apps/plugin-opener";
import { t } from "../i18n";
import { formatBytes, type HostStatus, type Language, type LogFileEntry } from "../types";
import { CheckIcon, CopyIcon, FolderIcon, RefreshIcon, SearchIcon } from "./Icons";

interface Props {
  lang: Language;
  host: HostStatus;
  logs: LogFileEntry[];
  selectedLogName: string | null;
  selectedLogContent: string;
  onRefresh: () => Promise<void>;
  onSelectLog: (name: string) => Promise<void>;
}

type LogLevelFilter = "ALL" | "INFO" | "WARN" | "ERROR";
type ParsedLevel = "INFO" | "WARN" | "ERROR" | "OTHER";

interface ParsedLogLine {
  lineNo: number;
  raw: string;
  level: ParsedLevel;
  /** `[timestamp] `, `LEVEL`, ` message` when the line matches the RunLogger format. */
  parts: [string, string, string] | null;
}

// RunLogger writes `[{ts}] [{LEVEL}] {msg}` (crates/chatgpt-core/src/portable.rs).
const LOG_LINE_RE = /^(\[[^\]]+\]\s+)\[(INFO|WARN|WARNING|ERROR|ERR|FATAL)\](\s+.*)$/;

function parseLogLine(raw: string, lineNo: number): ParsedLogLine {
  const match = LOG_LINE_RE.exec(raw);
  if (!match) return { lineNo, raw, level: "OTHER", parts: null };
  const [, prefix, word, rest] = match;
  const level: ParsedLevel =
    word === "INFO" ? "INFO" : word.startsWith("WARN") ? "WARN" : "ERROR";
  return { lineNo, raw, level, parts: [prefix, word, rest] };
}

function inferLogTag(fileName: string, lang: Language): { label: string; className: string } {
  const s = t(lang);
  const lower = fileName.toLowerCase();
  if (lower.startsWith("uninstall")) {
    return {
      label: s.logsTagUninstall,
      className: "bg-[var(--status-danger-soft)] text-[var(--status-danger)]",
    };
  }
  if (lower.startsWith("download")) {
    return {
      label: s.logsTagDownload,
      className: "bg-[var(--status-success-soft)] text-[var(--status-success)]",
    };
  }
  if (lower.startsWith("install")) {
    return {
      label: s.logsTagInstall,
      className: "bg-[var(--accent-soft)] text-[var(--accent)]",
    };
  }
  return {
    label: s.logsTagOther,
    className: "bg-[var(--surface-well)] text-[var(--ink-muted)]",
  };
}

export function LogsView({
  lang,
  host,
  logs,
  selectedLogName,
  selectedLogContent,
  onRefresh,
  onSelectLog,
}: Props) {
  const s = t(lang);
  const [copiedDiag, setCopiedDiag] = useState(false);
  const [copiedLog, setCopiedLog] = useState(false);
  const [fileQuery, setFileQuery] = useState("");
  const [levelFilter, setLevelFilter] = useState<LogLevelFilter>("ALL");
  const [wordWrap, setWordWrap] = useState(true);
  const [contentQuery, setContentQuery] = useState("");

  const filteredLogs = useMemo(() => {
    const q = fileQuery.trim().toLowerCase();
    if (!q) return logs;
    return logs.filter((entry) => entry.file_name.toLowerCase().includes(q));
  }, [logs, fileQuery]);

  const parsedLines = useMemo<ParsedLogLine[]>(() => {
    if (!selectedLogContent) return [];
    return selectedLogContent.split(/\r?\n/).map((raw, i) => parseLogLine(raw, i + 1));
  }, [selectedLogContent]);

  const visibleLines = useMemo(() => {
    const q = contentQuery.trim().toLowerCase();
    if (levelFilter === "ALL" && !q) return parsedLines;
    return parsedLines.filter(
      (line) =>
        (levelFilter === "ALL" || line.level === levelFilter) &&
        (!q || line.raw.toLowerCase().includes(q)),
    );
  }, [parsedLines, levelFilter, contentQuery]);

  const handleCopyDiagnostic = async () => {
    const installed = host.installed_packages
      .map((p) => `${p.full_name} v${p.version} (${p.install_location ?? "unknown"})`)
      .join("; ");
    const summary = [
      `OS: ${host.os_caption} (Build ${host.os_build}) [${host.arch}]`,
      `Elevated: ${host.is_elevated} | Sideloading: ${host.sideloading_enabled}`,
      `Portable: ${host.portable_paths.exe_dir} (read_only=${host.portable_paths.read_only_mode})`,
      `Installed MSIX: ${installed || "none"}`,
      `Provisioned: ${host.provisioned_present}`,
      `CodexSandboxService: exists=${host.service_status.exists} state=${host.service_status.state} code=${host.service_status.query_code} orphan_reg=${host.service_status.orphan_registry_present}`,
      `Pending Reboot: ${host.servicing_status.pending_reboot} (${host.servicing_status.reasons.join(", ")})`,
      selectedLogName ? `Active Log (${selectedLogName}):\n${selectedLogContent.slice(-4000)}` : "",
    ]
      .filter(Boolean)
      .join("\n");

    try {
      await navigator.clipboard.writeText(summary);
      setCopiedDiag(true);
      setTimeout(() => setCopiedDiag(false), 1800);
    } catch {
      // Clipboard API unavailable in restricted context
    }
  };

  const handleCopyContent = async () => {
    if (!selectedLogContent) return;
    try {
      await navigator.clipboard.writeText(selectedLogContent);
      setCopiedLog(true);
      setTimeout(() => setCopiedLog(false), 1600);
    } catch {
      // ignore
    }
  };

  const renderLogLine = (line: ParsedLogLine) => {
    if (!line.parts) {
      return <span className="text-[var(--ink-primary)]">{line.raw || " "}</span>;
    }
    const [prefix, levelWord, rest] = line.parts;
    const levelClass =
      line.level === "ERROR"
        ? "text-[var(--status-danger)] font-semibold"
        : line.level === "WARN"
          ? "text-[var(--status-warn)] font-semibold"
          : "text-[var(--status-success)] font-semibold";
    return (
      <>
        <span className="text-[var(--ink-muted)]">{prefix}</span>
        <span className={levelClass}>[{levelWord}]</span>
        <span className="text-[var(--ink-primary)]">{rest}</span>
      </>
    );
  };

  const filterButtons: { id: LogLevelFilter; label: string }[] = [
    { id: "ALL", label: s.logsLevelAll },
    { id: "INFO", label: "INFO" },
    { id: "WARN", label: "WARN" },
    { id: "ERROR", label: "ERROR" },
  ];

  return (
    <div className="flex-1 min-h-0 flex flex-col px-6 py-4 gap-3 overflow-hidden">
      {/* Top Action Toolbar */}
      <div className="shrink-0 flex flex-wrap items-center justify-between gap-2">
        <h2 className="text-[18px] font-semibold tracking-tight text-[var(--ink-primary)]">
          {s.logsTitle}
        </h2>

        <div className="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onClick={handleCopyDiagnostic}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--accent-border)] bg-[var(--accent-soft)] hover:bg-[var(--accent)]/18 text-xs font-medium text-[var(--accent)] transition whitespace-nowrap"
          >
            {copiedDiag ? <CheckIcon className="w-3.5 h-3.5" /> : <CopyIcon className="w-3.5 h-3.5" />}
            <span>{copiedDiag ? s.logsCopiedDiag : s.logsCopyDiag}</span>
          </button>

          <button
            type="button"
            onClick={() => openPath(host.portable_paths.pkg_dir)}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] hover:bg-[var(--surface-well)] text-xs font-medium text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] transition whitespace-nowrap"
          >
            <FolderIcon className="w-3.5 h-3.5" />
            <span>{s.openPkgDir}</span>
          </button>

          <button
            type="button"
            onClick={() => openPath(host.portable_paths.log_dir)}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] hover:bg-[var(--surface-well)] text-xs font-medium text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] transition whitespace-nowrap"
          >
            <FolderIcon className="w-3.5 h-3.5" />
            <span>{s.logsOpenDir}</span>
          </button>

          <button
            type="button"
            onClick={onRefresh}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] hover:bg-[var(--surface-well)] text-xs font-medium text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] transition whitespace-nowrap"
          >
            <RefreshIcon className="w-3.5 h-3.5" />
            <span>{s.logsRefresh}</span>
          </button>
        </div>
      </div>

      {/* Full-Height Split Workbench */}
      <div className="flex-1 min-h-0 flex rounded-2xl border border-[var(--border-hairline)] bg-[var(--surface-panel)] overflow-hidden">
        {/* Left File List Pane */}
        <div className="w-[252px] shrink-0 border-r border-[var(--border-hairline)] bg-[var(--surface-subtle)] flex flex-col min-h-0">
          <div className="p-2.5 border-b border-[var(--border-hairline)] shrink-0">
            <div className="relative flex items-center">
              <SearchIcon className="w-3.5 h-3.5 text-[var(--ink-muted)] absolute left-2.5 pointer-events-none" />
              <input
                type="text"
                value={fileQuery}
                onChange={(e) => setFileQuery(e.target.value)}
                placeholder={s.logsFilterPlaceholder}
                className="w-full pl-8 pr-2.5 py-1.5 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] text-xs text-[var(--ink-primary)] placeholder:text-[var(--ink-muted)] focus:outline-none focus:border-[var(--accent)]"
              />
            </div>
          </div>

          <div className="flex-1 min-h-0 overflow-y-auto cw-scroll p-2 space-y-1">
            {filteredLogs.length === 0 ? (
              <div className="p-5 text-center text-xs text-[var(--ink-muted)]">{s.logsEmpty}</div>
            ) : (
              filteredLogs.map((entry) => {
                const active = selectedLogName === entry.file_name;
                const tag = inferLogTag(entry.file_name, lang);
                return (
                  <button
                    key={entry.file_name}
                    type="button"
                    onClick={() => onSelectLog(entry.file_name)}
                    className={`relative w-full text-left rounded-xl px-3 py-2.5 transition border ${
                      active
                        ? "bg-[var(--accent-soft)] border-[var(--accent-border)]"
                        : "bg-transparent border-transparent hover:bg-[var(--surface-panel)]"
                    }`}
                  >
                    {active && (
                      <span className="absolute left-0 top-2 bottom-2 w-[3px] rounded-r-full bg-[var(--accent)]" />
                    )}
                    <div className="flex items-center justify-between gap-1.5">
                      <span
                        className={`font-mono-tabular text-xs truncate ${
                          active
                            ? "text-[var(--accent)] font-semibold"
                            : "text-[var(--ink-primary)] font-medium"
                        }`}
                        title={entry.file_name}
                      >
                        {entry.file_name}
                      </span>
                      <span
                        className={`shrink-0 px-1.5 py-0.5 rounded text-[10px] font-medium whitespace-nowrap ${tag.className}`}
                      >
                        {tag.label}
                      </span>
                    </div>
                    <div className="text-[11px] font-mono-tabular text-[var(--ink-muted)] mt-1">
                      {formatBytes(entry.size_bytes)} ·{" "}
                      {new Date(entry.modified_epoch_secs * 1000).toLocaleTimeString([], {
                        hour: "2-digit",
                        minute: "2-digit",
                        second: "2-digit",
                      })}
                    </div>
                  </button>
                );
              })
            )}
          </div>
        </div>

        {/* Right Log Viewer Pane */}
        <div className="flex-1 min-w-0 flex flex-col min-h-0 bg-[var(--surface-panel)]">
          {/* Sub-header */}
          <div className="shrink-0 px-3.5 py-2 border-b border-[var(--border-hairline)] bg-[var(--surface-subtle)] flex items-center justify-between gap-3">
            <div
              className="font-mono-tabular text-xs font-semibold text-[var(--ink-primary)] truncate min-w-0 flex-1"
              title={selectedLogName ?? undefined}
            >
              {selectedLogName ?? "—"}
            </div>

            <div className="shrink-0 flex items-center gap-2">
              <div className="relative flex items-center w-[168px] shrink-0">
                <SearchIcon className="w-3 h-3 text-[var(--ink-muted)] absolute left-2 pointer-events-none" />
                <input
                  type="search"
                  value={contentQuery}
                  onChange={(e) => setContentQuery(e.target.value)}
                  placeholder={s.logsSearchPlaceholder}
                  aria-label={s.logsSearchPlaceholder}
                  disabled={!selectedLogName}
                  className="w-full pl-6 pr-2 py-1 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] text-[11px] text-[var(--ink-primary)] placeholder:text-[var(--ink-muted)] focus:outline-none focus:border-[var(--accent)] disabled:opacity-45"
                />
              </div>

              {/* Non-wrapping Level Filter Pills */}
              <div
                role="group"
                aria-label="Log Level Filter"
                className="inline-flex items-center rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-well)] p-0.5 shrink-0"
              >
                {filterButtons.map((btn) => {
                  const active = levelFilter === btn.id;
                  return (
                    <button
                      key={btn.id}
                      type="button"
                      aria-pressed={active}
                      onClick={() => setLevelFilter(btn.id)}
                      className={`px-2 py-0.5 rounded-md text-[11px] font-medium whitespace-nowrap shrink-0 transition ${
                        active
                          ? "bg-[var(--surface-panel)] text-[var(--ink-primary)] shadow-[0_1px_2px_rgba(0,0,0,0.05)]"
                          : "text-[var(--ink-muted)] hover:text-[var(--ink-primary)]"
                      }`}
                    >
                      {btn.label}
                    </button>
                  );
                })}
              </div>

              <label className="inline-flex items-center gap-1.5 text-[11px] text-[var(--ink-secondary)] cursor-pointer whitespace-nowrap shrink-0">
                <input
                  type="checkbox"
                  checked={wordWrap}
                  onChange={(e) => setWordWrap(e.target.checked)}
                  className="cw-checkbox"
                />
                <span>{s.logsWordWrap}</span>
              </label>
              <button
                type="button"
                disabled={!selectedLogContent}
                onClick={handleCopyContent}
                className="inline-flex items-center gap-1 px-2.5 py-1 rounded-lg border border-[var(--border-hairline)] bg-[var(--surface-panel)] hover:bg-[var(--surface-well)] text-[11px] font-medium text-[var(--ink-secondary)] hover:text-[var(--ink-primary)] disabled:opacity-45 transition whitespace-nowrap shrink-0"
              >
                {copiedLog ? <CheckIcon className="w-3 h-3" /> : <CopyIcon className="w-3 h-3" />}
                <span>{copiedLog ? s.logsCopiedContent : s.logsCopyContent}</span>
              </button>
            </div>
          </div>

          {/* Monospace Line-Numbered Log Output */}
          <div className="flex-1 min-h-0 overflow-auto cw-scroll px-3 py-2.5 font-mono-tabular text-[12px] leading-[1.65] select-text">
            {!selectedLogName ? (
              <div className="h-full flex items-center justify-center text-xs font-sans text-[var(--ink-muted)]">
                {s.logsSelectHint}
              </div>
            ) : visibleLines.length === 0 ? (
              <div className="h-full flex items-center justify-center text-xs font-sans text-[var(--ink-muted)]">
                {s.logsNoMatch}
              </div>
            ) : (
              <div className={wordWrap ? "w-full" : "min-w-max"}>
                {visibleLines.map((line) => (
                  <div
                    key={line.lineNo}
                    className="flex items-start hover:bg-[var(--surface-subtle)] rounded px-1"
                  >
                    <span className="w-8 shrink-0 text-right pr-3 select-none text-[11px] text-[var(--ink-muted)]/60">
                      {line.lineNo}
                    </span>
                    <span
                      className={
                        wordWrap ? "whitespace-pre-wrap break-all flex-1" : "whitespace-pre flex-1"
                      }
                    >
                      {renderLogLine(line)}
                    </span>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}

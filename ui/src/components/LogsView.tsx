import React, { useMemo, useState } from "react";
import { t } from "../i18n";
import { Language, LogEntrySummary, PortablePaths } from "../types";
import { IconFolder, IconRefresh } from "./Icons";

interface Props {
  lang: Language;
  paths: PortablePaths;
  logs: LogEntrySummary[];
  selectedPath: string | null;
  selectedContent: string;
  onSelectLog: (path: string) => void;
  onRefreshLogs: () => void;
  onOpenFolder: () => void;
}

export const LogsView: React.FC<Props> = ({
  lang,
  paths,
  logs,
  selectedPath,
  selectedContent,
  onSelectLog,
  onRefreshLogs,
  onOpenFolder,
}) => {
  const dict = t(lang);
  const [levelFilter, setLevelFilter] = useState<"ALL" | "INFO" | "WARN" | "ERROR">("ALL");
  const [query, setQuery] = useState("");
  const [copied, setCopied] = useState(false);

  const filteredLines = useMemo(() => {
    return selectedContent
      .split(/\r?\n/)
      .filter((line) => {
        if (!line) return false;
        if (levelFilter !== "ALL" && !line.includes(`[${levelFilter}]`)) return false;
        if (query && !line.toLowerCase().includes(query.toLowerCase())) return false;
        return true;
      });
  }, [selectedContent, levelFilter, query]);

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(filteredLines.join("\n"));
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      // ignore clipboard unavailability
    }
  };

  return (
    <div className="flex flex-col h-full gap-3">
      {/* Portable Context Banner */}
      <div className="rounded-xl border border-zinc-200 dark:border-zinc-800 bg-zinc-50/80 dark:bg-zinc-950/40 p-3 flex items-center justify-between gap-3">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <span className="text-xs font-bold text-zinc-900 dark:text-zinc-100">
              {dict.logsPortableBanner}
            </span>
            {paths.read_only_mode && (
              <span className="px-2 py-0.5 rounded text-[10px] font-medium bg-amber-100 dark:bg-amber-950 text-amber-800 dark:text-amber-300">
                {dict.readOnlyBadge}
              </span>
            )}
          </div>
          <div className="font-mono-tech text-[11px] text-zinc-500 dark:text-zinc-400 truncate mt-0.5">
            {paths.read_only_mode ? `${dict.logsReadOnlyDesc} ` : ""}
            {paths.log_dir}
          </div>
        </div>

        <div className="flex items-center gap-1.5 shrink-0">
          <button
            type="button"
            onClick={onRefreshLogs}
            className="px-2.5 py-1.5 rounded-lg border border-zinc-200 dark:border-zinc-700 bg-white dark:bg-zinc-800 text-xs font-medium text-zinc-700 dark:text-zinc-200 hover:bg-zinc-100 dark:hover:bg-zinc-700 flex items-center gap-1 cursor-pointer"
          >
            <IconRefresh className="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            onClick={onOpenFolder}
            className="px-3 py-1.5 rounded-lg border border-zinc-200 dark:border-zinc-700 bg-white dark:bg-zinc-800 text-xs font-medium text-zinc-700 dark:text-zinc-200 hover:bg-zinc-100 dark:hover:bg-zinc-700 flex items-center gap-1.5 cursor-pointer"
          >
            <IconFolder className="w-3.5 h-3.5" />
            <span>{dict.logsOpenFolder}</span>
          </button>
        </div>
      </div>

      {/* Master-Detail Log Viewer */}
      <div className="flex-1 min-h-0 grid grid-cols-12 gap-3">
        {/* Left: File list */}
        <div className="col-span-4 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-zinc-50/50 dark:bg-zinc-950/30 overflow-y-auto p-2 space-y-1">
          {logs.length === 0 ? (
            <div className="text-xs text-zinc-400 text-center py-8">{dict.logsEmpty}</div>
          ) : (
            logs.map((item) => {
              const active = selectedPath === item.path;
              return (
                <button
                  key={item.path}
                  type="button"
                  onClick={() => onSelectLog(item.path)}
                  className={`w-full text-left px-2.5 py-2 rounded-lg text-xs transition-colors cursor-pointer ${
                    active
                      ? "bg-[#10A37F]/10 border border-[#10A37F]/30 text-[#10A37F] font-semibold"
                      : "hover:bg-zinc-200/60 dark:hover:bg-zinc-800/70 text-zinc-700 dark:text-zinc-300"
                  }`}
                >
                  <div className="font-mono-tech truncate text-[11px]">{item.file_name}</div>
                  <div className="font-mono-tech text-[10px] text-zinc-400 mt-0.5">
                    {(item.size_bytes / 1024).toFixed(1)} KB
                  </div>
                </button>
              );
            })
          )}
        </div>

        {/* Right: Content & filters */}
        <div className="col-span-8 rounded-xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-950 text-zinc-800 dark:text-zinc-100 flex flex-col min-h-0 overflow-hidden">
          <div className="px-3 py-2 border-b border-zinc-200 dark:border-zinc-800 flex items-center justify-between gap-2 bg-zinc-50/90 dark:bg-zinc-900/80">
            <div className="flex items-center gap-1">
              {(["ALL", "INFO", "WARN", "ERROR"] as const).map((lvl) => (
                <button
                  key={lvl}
                  type="button"
                  onClick={() => setLevelFilter(lvl)}
                  className={`px-2 py-0.5 rounded text-[10px] font-mono-tech cursor-pointer ${
                    levelFilter === lvl
                      ? "bg-[#10A37F] text-white"
                      : "text-zinc-600 dark:text-zinc-400 hover:text-zinc-900 dark:hover:text-zinc-200"
                  }`}
                >
                  {lvl === "ALL" ? dict.logsFilterAll : lvl}
                </button>
              ))}
            </div>
            <div className="flex items-center gap-2">
              <input
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder={dict.logsSearch}
                className="px-2 py-0.5 rounded bg-white dark:bg-zinc-800 border border-zinc-200 dark:border-zinc-700 text-[11px] text-zinc-800 dark:text-zinc-200 placeholder-zinc-400 dark:placeholder-zinc-500 w-36 focus:outline-none focus:border-[#10A37F]"
              />
              <button
                type="button"
                onClick={handleCopy}
                className="px-2 py-0.5 rounded border border-zinc-200 dark:border-zinc-700 bg-white dark:bg-zinc-800 hover:bg-zinc-100 dark:hover:bg-zinc-700 text-[11px] text-zinc-700 dark:text-zinc-300 cursor-pointer"
              >
                {copied ? dict.logsCopied : dict.logsCopy}
              </button>
            </div>
          </div>

          <div className="flex-1 overflow-y-auto p-3 font-mono-tech text-[11px] leading-relaxed space-y-0.5 select-text">
            {filteredLines.length === 0 ? (
              <div className="text-zinc-400 dark:text-zinc-500">{dict.logsEmpty}</div>
            ) : (
              filteredLines.map((line, idx) => (
                <div
                  key={idx}
                  className={
                    line.includes("[ERROR]")
                      ? "text-red-600 dark:text-red-400"
                      : line.includes("[WARN]")
                      ? "text-amber-700 dark:text-amber-300"
                      : "text-zinc-700 dark:text-zinc-300"
                  }
                >
                  {line}
                </div>
              ))
            )}
          </div>
        </div>
      </div>
    </div>
  );
};

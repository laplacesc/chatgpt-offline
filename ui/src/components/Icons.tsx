import { useId } from "react";

/** Brand mark: the app icon geometry (src-tauri/icons/source/app-icon-small.svg) scaled to 24 units. */
export function IconBrand({ className = "w-6 h-6" }: { className?: string }) {
  const tileId = useId();
  return (
    <svg viewBox="0 0 24 24" fill="none" className={className} aria-hidden="true">
      <defs>
        <linearGradient id={tileId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#10A37F" />
          <stop offset="1" stopColor="#0D8A6A" />
        </linearGradient>
      </defs>
      <rect width="24" height="24" rx="5.3" fill={`url(#${tileId})`} />
      <g
        stroke="#FFFFFF"
        strokeWidth="2.4"
        strokeLinecap="round"
        strokeLinejoin="round"
        transform="translate(12 12)"
      >
        <polygon points="0,-6.48 5.62,-3.24 5.62,3.24 0,6.48 -5.62,3.24 -5.62,-3.24" />
        <path d="M0 0L-5.62 -3.24M0 0L5.62 -3.24M0 0V6.48" />
      </g>
    </svg>
  );
}

export function InstallIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M10 3v9m0 0l-3.5-3.5M10 12l3.5-3.5M4 15.5h12" />
    </svg>
  );
}

export function DownloadIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M10 3a7 7 0 100 14 7 7 0 000-14zm0 3.5v6m0 0l-2.5-2.5M10 12.5l2.5-2.5" />
    </svg>
  );
}

export function TrashIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M4.5 6h11M8 6V4.2h4V6m-5.5 0l.7 9.8a1 1 0 001 .9h3.6a1 1 0 001-.9L13.5 6" />
    </svg>
  );
}

export function LogsIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M5 4.5h10a1 1 0 011 1v9a1 1 0 01-1 1H5a1 1 0 01-1-1v-9a1 1 0 011-1zm2.5 3.5h5m-5 3h5m-5 3h3" />
    </svg>
  );
}

export function ShieldCheckIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M10 2.5l6 2.5v4.5c0 4-2.5 6.8-6 8-3.5-1.2-6-4-6-8V5l6-2.5z" />
      <path strokeLinecap="round" strokeLinejoin="round" d="M7.5 10l1.8 1.8L13 8" />
    </svg>
  );
}

export function AlertIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M10 3.2L2.8 16h14.4L10 3.2zM10 8.2v3.6m0 2.2h.01" />
    </svg>
  );
}

export function PackageIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M10 2.8l6.2 3.4v7.6L10 17.2l-6.2-3.4V6.2L10 2.8z" />
      <path strokeLinecap="round" strokeLinejoin="round" d="M3.8 6.2L10 9.6l6.2-3.4M10 9.6v7.6" />
    </svg>
  );
}

export function DriveIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className={className} aria-hidden="true">
      <rect x="3" y="4.5" width="14" height="11" rx="2" />
      <path strokeLinecap="round" d="M3 11.5h14M13.5 13.5h1" />
    </svg>
  );
}

export function FolderIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M3 5.5A1.5 1.5 0 014.5 4H8l1.6 1.8h5.9A1.5 1.5 0 0117 7.3v7.2a1.5 1.5 0 01-1.5 1.5h-11A1.5 1.5 0 013 14.5v-9z" />
    </svg>
  );
}

export function RefreshIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M16 10a6 6 0 11-1.5-4m0 0V3.5m0 2.5H12" />
    </svg>
  );
}

export function CopyIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className={className} aria-hidden="true">
      <rect x="7" y="7" width="9" height="9" rx="1.5" />
      <path strokeLinecap="round" strokeLinejoin="round" d="M13 7V5.5A1.5 1.5 0 0011.5 4h-6A1.5 1.5 0 004 5.5v6A1.5 1.5 0 005.5 13H7" />
    </svg>
  );
}

export function CheckIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="2" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M4.5 10.5l3.5 3.5 7.5-8" />
    </svg>
  );
}

export function SearchIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <circle cx="9" cy="9" r="5.2" />
      <path strokeLinecap="round" d="M13 13l3.5 3.5" />
    </svg>
  );
}

export function ChevronDownIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.8" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M5.5 7.5L10 12l4.5-4.5" />
    </svg>
  );
}

export function ArrowRightIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.8" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M4.5 10h11m0 0l-4-4m4 4l-4 4" />
    </svg>
  );
}

export function RocketIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M11.5 14.5L5.5 8.5c2.2-3.5 6.2-5 10.5-4.8.2 4.3-1.3 8.3-4.5 10.8z" />
      <path strokeLinecap="round" strokeLinejoin="round" d="M6.5 13.5L4 16m3.5-5.5l-3 .5-1.5 2 2.5.5m5.5-1l-.5 3-2 1.5-.5-2.5" />
    </svg>
  );
}

export function SunIcon({ className = "w-3.5 h-3.5" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <circle cx="10" cy="10" r="3.5" />
      <path strokeLinecap="round" d="M10 2.5v2m0 11v2m7.5-7.5h-2m-11 0h-2m12.8-5.3l-1.4 1.4m-8.8 8.8l-1.4 1.4m11.6 0l-1.4-1.4m-8.8-8.8L4.7 4.7" />
    </svg>
  );
}

export function MoonIcon({ className = "w-3.5 h-3.5" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M15.8 11.7A6.2 6.2 0 018.3 4.2a6.4 6.4 0 107.5 7.5z" />
    </svg>
  );
}

export function MonitorIcon({ className = "w-3.5 h-3.5" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.7" className={className} aria-hidden="true">
      <rect x="3" y="4" width="14" height="9.5" rx="1.5" />
      <path strokeLinecap="round" d="M7 16.5h6M10 13.5v3" />
    </svg>
  );
}

export function SlidersIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className={className} aria-hidden="true">
      <path strokeLinecap="round" d="M4 6h12M4 10h12M4 14h12" />
      <circle cx="7.5" cy="6" r="1.5" fill="var(--surface-panel)" />
      <circle cx="12.5" cy="10" r="1.5" fill="var(--surface-panel)" />
      <circle cx="8.5" cy="14" r="1.5" fill="var(--surface-panel)" />
    </svg>
  );
}

export function FileTextIcon({ className = "w-4 h-4" }: { className?: string }) {
  return (
    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className={className} aria-hidden="true">
      <path strokeLinecap="round" strokeLinejoin="round" d="M6 3h5.5L15 6.5V16a1 1 0 01-1 1H6a1 1 0 01-1-1V4a1 1 0 011-1z" />
      <path strokeLinecap="round" strokeLinejoin="round" d="M11.5 3v3.5H15M7.5 10h5m-5 3h3.5" />
    </svg>
  );
}

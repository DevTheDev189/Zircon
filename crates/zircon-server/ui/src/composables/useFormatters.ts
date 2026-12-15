import type { ServerInstance } from '../types';

export function formatBytes(bytes?: number | null): string {
  if (bytes == null || isNaN(bytes) || bytes <= 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.min(sizes.length - 1, Math.floor(Math.log(bytes) / Math.log(k)));
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(1))} ${sizes[i]}`;
}

export function formatDate(ts?: number | string | null): string {
  if (ts === null || ts === undefined || ts === '' || ts === 0) return '—';
  const d = typeof ts === 'number'
    ? new Date(ts < 1e12 ? ts * 1000 : ts)
    : new Date(ts);
  if (isNaN(d.getTime())) return '—';
  return d.toLocaleString();
}

export function formatUptime(seconds?: number | null): string {
  if (seconds == null || isNaN(seconds) || seconds <= 0) return '—';
  const d = Math.floor(seconds / 86400);
  const h = Math.floor((seconds % 86400) / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  if (d > 0) return `${d}d ${h}h ${m}m`;
  if (h > 0) return `${h}h ${m}m`;
  return `${m}m`;
}

export function formatIdleTime(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  const m = Math.floor(s / 60);
  const remain = s % 60;
  return `${m}m ${remain < 10 ? '0' : ''}${remain}s`;
}

export function isFallingAsleep(inst: ServerInstance | null | undefined, activeTab: string, selectedId?: string): boolean {
  if (!inst) return false;
  if (activeTab === 'world' && selectedId === inst.id) return false;
  if (inst.stoppingReason === 'idle') return true;
  if (
    inst.running &&
    !inst.stopping &&
    (inst.playerCount ?? 0) === 0 &&
    typeof inst.idleRemainingSeconds === 'number' &&
    inst.idleRemainingSeconds <= 0
  ) {
    return true;
  }
  return false;
}

export function isStopping(
  inst: ServerInstance | null | undefined,
  actionLoading: Record<string, string | boolean>,
  activeTab: string,
  selectedId?: string
): boolean {
  if (!inst) return false;
  return Boolean(
    inst.stopping ||
      actionLoading[inst.id] === 'manual' ||
      actionLoading[inst.id] === 'stopping' ||
      isFallingAsleep(inst, activeTab, selectedId)
  );
}

export function isShuttingDown(
  inst: ServerInstance | null | undefined,
  actionLoading: Record<string, string | boolean>,
  activeTab: string,
  selectedId?: string
): boolean {
  if (!inst) return false;
  return isStopping(inst, actionLoading, activeTab, selectedId) && !isFallingAsleep(inst, activeTab, selectedId);
}

export function buildSvgSpline(
  dataPoints: Array<number | null | undefined>,
  width = 600,
  height = 160,
  maxVal = 100,
  minVal = 0,
  isArea = false,
  padBottom = 8,
  padTop = 8
): string {
  if (!dataPoints || !dataPoints.length) {
    return isArea ? `M 0,${height} L ${width},${height} Z` : `M 0,${height} L ${width},${height}`;
  }
  const usableHeight = height - padTop - padBottom;
  const range = maxVal - minVal || 1;
  const pts = dataPoints.map((v, i) => {
    const val = typeof v === 'number' ? v : v != null ? Number(v) : 0;
    const clamped = Math.max(minVal, Math.min(maxVal, val));
    const x = dataPoints.length > 1 ? (i / (dataPoints.length - 1)) * width : width;
    const y = padTop + usableHeight - ((clamped - minVal) / range) * usableHeight;
    return { x, y };
  });

  if (pts.length === 1) {
    return isArea
      ? `M 0,${pts[0].y.toFixed(1)} L ${width},${pts[0].y.toFixed(1)} V ${height} H 0 Z`
      : `M 0,${pts[0].y.toFixed(1)} L ${width},${pts[0].y.toFixed(1)}`;
  }

  let d = `M ${pts[0].x.toFixed(1)},${pts[0].y.toFixed(1)}`;
  for (let i = 0; i < pts.length - 1; i++) {
    const p0 = pts[i === 0 ? i : i - 1];
    const p1 = pts[i];
    const p2 = pts[i + 1];
    const p3 = pts[i + 2 < pts.length ? i + 2 : i + 1];

    const cp1x = p1.x + (p2.x - p0.x) / 6;
    const cp1y = p1.y + (p2.y - p0.y) / 6;
    const cp2x = p2.x - (p3.x - p1.x) / 6;
    const cp2y = p2.y - (p3.y - p1.y) / 6;

    d += ` C ${cp1x.toFixed(1)},${cp1y.toFixed(1)} ${cp2x.toFixed(1)},${cp2y.toFixed(1)} ${p2.x.toFixed(1)},${p2.y.toFixed(1)}`;
  }

  if (isArea) {
    d += ` V ${height} H ${pts[0].x.toFixed(1)} Z`;
  }
  return d;
}

export function getTpsInfo(tps?: number | null, isOffline = false) {
  if (isOffline || tps == null || typeof tps !== 'number' || isNaN(tps) || tps <= 0) {
    return {
      status: 'offline',
      label: 'Offline',
      stroke: '#64748b',
      text: 'text-slate-400',
      badgeBg: 'bg-slate-800/80',
      badgeBorder: 'border-slate-700/60',
      percent: 0,
      ringOffset: 251.32,
    };
  }
  const val = Math.max(0, Math.min(20, tps));
  const circ = 251.32;
  const ringOffset = circ - (val / 20) * circ;
  if (tps >= 19.5) {
    return {
      status: 'optimal',
      label: 'Optimal (20 TPS)',
      stroke: '#4ade80',
      text: 'text-emerald-400',
      badgeBg: 'bg-emerald-500/15',
      badgeBorder: 'border-emerald-500/30',
      percent: (tps / 20) * 100,
      ringOffset,
    };
  }
  if (tps >= 15.0) {
    return {
      status: 'moderate',
      label: 'Moderate Load',
      stroke: '#fbbf24',
      text: 'text-amber-400',
      badgeBg: 'bg-amber-500/15',
      badgeBorder: 'border-amber-500/30',
      percent: (tps / 20) * 100,
      ringOffset,
    };
  }
  return {
    status: 'critical',
    label: 'Severe Tick Bottleneck',
    stroke: '#f87171',
    text: 'text-rose-400',
    badgeBg: 'bg-rose-500/15',
    badgeBorder: 'border-rose-500/30',
    percent: (tps / 20) * 100,
    ringOffset,
  };
}

export function getMsptInfo(mspt?: number | null) {
  if (mspt == null || typeof mspt !== 'number' || isNaN(mspt)) {
    return { label: '—', text: 'text-slate-400', sub: 'No telemetry active' };
  }
  if (mspt <= 30.0) {
    return { label: `${mspt.toFixed(1)} ms`, text: 'text-emerald-400', sub: 'Optimal tick headroom (< 30ms)' };
  }
  if (mspt <= 50.0) {
    return { label: `${mspt.toFixed(1)} ms`, text: 'text-amber-400', sub: 'Acceptable tick headroom (30–50ms)' };
  }
  return { label: `${mspt.toFixed(1)} ms`, text: 'text-rose-400', sub: 'Tick stuttering / lag (> 50ms)' };
}

function isPrivateOrLoopbackHost(hostname: string): boolean {
  const h = hostname.trim().toLowerCase();
  return (
    !h ||
    h === 'localhost' ||
    h === '127.0.0.1' ||
    h === '::1' ||
    h === '[::1]' ||
    h.startsWith('10.') ||
    h.startsWith('192.168.') ||
    /^172\.(1[6-9]|2\d|3[0-1])\./.test(h)
  );
}

export function resolveInstanceConnectionUrl(
  publicAddress?: string | null,
  slug?: string | null,
  wanIp?: string | null,
  publicPort?: number | null,
  fallbackLabel = 'your-server-ip'
): string {
  const cleanAddr = (publicAddress || '').trim();
  const port = publicPort && publicPort > 0 && publicPort !== 25565 ? `:${publicPort}` : '';
  let host = cleanAddr;
  if (!host) {
    const winHost = typeof window !== 'undefined' ? window.location.hostname : '';
    if (winHost && !isPrivateOrLoopbackHost(winHost)) {
      host = `${winHost}${port}`;
    } else if (wanIp && wanIp.trim()) {
      host = `${wanIp.trim()}${port}`;
    } else {
      host = fallbackLabel;
    }
  }
  const cleanSlug = (slug || '').trim();
  return cleanSlug ? `${host}/${cleanSlug}` : host;
}

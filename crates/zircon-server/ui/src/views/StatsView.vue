<script setup lang="ts">
import { computed, ref } from 'vue';
import { ZBadge, ZButton, ZCard } from '@zircon/ui';
import type { ServerInstance, SystemStats } from '../types';
import {
  buildSvgSpline,
  formatBytes,
  formatUptime,
  getMsptInfo,
  getTpsInfo,
} from '../composables/useFormatters';

const props = defineProps<{
  selectedInstance: ServerInstance | null;
  systemStats: SystemStats;
}>();

const emit = defineEmits<{
  (e: 'refresh'): void;
}>();

const chartTooltip = ref<{
  visible: boolean;
  x: number;
  y: number;
  time: string;
  systemCpu: number;
  processCpu: number;
  usedMemory: string;
  maxMemory: string;
  tps: string;
  mspt: string;
}>({
  visible: false,
  x: 0,
  y: 0,
  time: '',
  systemCpu: 0,
  processCpu: 0,
  usedMemory: '0 B',
  maxMemory: '0 B',
  tps: '0.0',
  mspt: '—',
});

const isRunning = computed(() => Boolean(props.selectedInstance?.running));
const tpsInfo = computed(() => getTpsInfo(props.systemStats.tps, !isRunning.value));
const msptInfo = computed(() => getMsptInfo(isRunning.value ? props.systemStats.mspt : null));

const hostMemUsed = computed(() => props.systemStats.hostUsedMemoryBytes ?? 0);
const hostMemTotal = computed(() => props.systemStats.hostTotalMemoryBytes ?? 0);
const hostMemPct = computed(() =>
  hostMemTotal.value > 0 ? Math.min(100, Math.round((hostMemUsed.value / hostMemTotal.value) * 100)) : 0
);

const procMemUsed = computed(() => props.systemStats.usedMemoryBytes ?? 0);
const procMemMax = computed(() => props.systemStats.maxMemoryBytes ?? 0);
const procMemPct = computed(() =>
  procMemMax.value > 0 ? Math.min(100, Math.round((procMemUsed.value / procMemMax.value) * 100)) : 0
);

const diskUsed = computed(() => props.systemStats.diskUsedBytes ?? 0);
const diskTotal = computed(() => props.systemStats.diskTotalBytes ?? 0);
const diskPct = computed(() =>
  diskTotal.value > 0 ? Math.min(100, Math.round((diskUsed.value / diskTotal.value) * 100)) : 0
);

const cpuPoints = computed(() => {
  const hist = props.systemStats.history || [];
  if (!hist.length) return [props.systemStats.systemCpuLoad ?? 0, props.systemStats.systemCpuLoad ?? 0];
  return hist.map((p) => p.systemCpuLoad ?? 0);
});

const tpsPoints = computed(() => {
  if (!isRunning.value) return new Array(20).fill(0);
  const hist = props.systemStats.tpsHistory;
  if (!hist || !hist.length) return new Array(20).fill(props.systemStats.tps ?? 0);
  return hist;
});

function handleChartHover(event: MouseEvent) {
  const svg = event.currentTarget as SVGSVGElement;
  const rect = svg.getBoundingClientRect();
  const history = props.systemStats.history || [];
  if (!history.length || rect.width <= 0) return;

  const mouseX = Math.max(0, Math.min(rect.width, event.clientX - rect.left));
  const idx = Math.min(history.length - 1, Math.max(0, Math.round((mouseX / rect.width) * (history.length - 1))));
  const point = history[idx];
  if (!point) return;

  chartTooltip.value = {
    visible: true,
    x: event.clientX - rect.left,
    y: event.clientY - rect.top,
    time: point.timestamp ? new Date(point.timestamp).toLocaleTimeString() : `Sample ${idx + 1}`,
    systemCpu: Math.round(point.systemCpuLoad ?? 0),
    processCpu: Math.round(point.processCpuLoad ?? 0),
    usedMemory: formatBytes(point.usedMemoryBytes),
    maxMemory: formatBytes(point.maxMemoryBytes),
    tps: point.tps != null ? point.tps.toFixed(1) : '0.0',
    mspt: point.mspt != null ? `${point.mspt.toFixed(1)} ms` : '—',
  };
}
</script>

<template>
  <div class="z-view-stage flex flex-col gap-5">
    <div class="z-piece-top flex items-center justify-between gap-3">
      <div>
        <h2 class="text-xl font-extrabold text-white tracking-tight">System Telemetry & Metrics</h2>
        <p class="text-xs text-slate-400 mt-0.5">
          Live host metrics & tick performance for
          <span class="text-white font-semibold">{{ selectedInstance?.name || 'Active Server' }}</span>
        </p>
      </div>
      <ZButton variant="ghost" size="sm" @click="emit('refresh')">Refresh</ZButton>
    </div>

    <div class="z-piece-left grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
      <ZCard class="p-4 flex flex-col gap-2">
        <div class="flex items-center justify-between">
          <span class="text-xs font-semibold text-slate-400 uppercase tracking-wider">CPU Load</span>
          <ZBadge tone="accent">{{ Math.round(systemStats.systemCpuLoad ?? 0) }}%</ZBadge>
        </div>
        <div class="text-2xl font-extrabold text-white tabular-nums">
          {{ (systemStats.systemCpuLoad ?? 0).toFixed(1) }}%
        </div>
        <div class="text-xs text-slate-400 tabular-nums">
          Java Process: {{ (systemStats.processCpuLoad ?? 0).toFixed(1) }}%
        </div>
      </ZCard>

      <ZCard class="p-4 flex flex-col gap-2">
        <div class="flex items-center justify-between">
          <span class="text-xs font-semibold text-slate-400 uppercase tracking-wider">Host OS RAM</span>
          <span class="text-xs font-bold text-[var(--color-accent)] tabular-nums">{{ hostMemPct }}%</span>
        </div>
        <div class="text-lg font-extrabold text-white tabular-nums">
          {{ hostMemTotal > 0 ? `${formatBytes(hostMemUsed)} / ${formatBytes(hostMemTotal)}` : 'Telemetry warming…' }}
        </div>
        <div class="h-1.5 rounded-full bg-white/10 overflow-hidden">
          <div class="h-full rounded-full bg-[var(--color-accent)] transition-all duration-300" :style="{ width: `${hostMemPct}%` }" />
        </div>
      </ZCard>

      <ZCard class="p-4 flex flex-col gap-2">
        <div class="flex items-center justify-between">
          <span class="text-xs font-semibold text-slate-400 uppercase tracking-wider">Java Process RSS</span>
          <span class="text-xs font-bold text-[var(--color-accent)] tabular-nums">{{ procMemPct }}%</span>
        </div>
        <div class="text-lg font-extrabold text-white tabular-nums">
          {{ procMemMax > 0 ? `${formatBytes(procMemUsed)} / ${formatBytes(procMemMax)}` : isRunning ? formatBytes(procMemUsed) : 'Instance Offline' }}
        </div>
        <div class="h-1.5 rounded-full bg-white/10 overflow-hidden">
          <div class="h-full rounded-full bg-[var(--color-accent)] transition-all duration-300" :style="{ width: `${procMemPct}%` }" />
        </div>
      </ZCard>

      <ZCard class="p-4 flex flex-col gap-2">
        <div class="flex items-center justify-between">
          <span class="text-xs font-semibold text-slate-400 uppercase tracking-wider">NVMe Storage</span>
          <span class="text-xs font-bold text-slate-300 tabular-nums">Uptime {{ formatUptime(systemStats.uptimeSeconds) }}</span>
        </div>
        <div class="text-lg font-extrabold text-white tabular-nums">
          {{ diskTotal > 0 ? `${formatBytes(diskUsed)} / ${formatBytes(diskTotal)}` : '—' }}
        </div>
        <div class="h-1.5 rounded-full bg-white/10 overflow-hidden">
          <div class="h-full rounded-full bg-[var(--color-accent)] transition-all duration-300" :style="{ width: `${diskPct}%` }" />
        </div>
      </ZCard>
    </div>

    <div class="z-piece-bottom grid grid-cols-1 lg:grid-cols-3 gap-4">
      <ZCard class="p-5 flex flex-col items-center justify-center gap-3">
        <div class="relative w-28 h-28 flex items-center justify-center">
          <svg class="w-28 h-28 -rotate-90" viewBox="0 0 100 100">
            <circle cx="50" cy="50" r="40" fill="none" stroke="rgba(255,255,255,0.08)" stroke-width="8" />
            <circle
              cx="50"
              cy="50"
              r="40"
              fill="none"
              :stroke="tpsInfo.stroke"
              stroke-width="8"
              stroke-linecap="round"
              stroke-dasharray="251.32"
              :stroke-dashoffset="tpsInfo.ringOffset"
              class="transition-all duration-500"
            />
          </svg>
          <div class="absolute inset-0 flex flex-col items-center justify-center">
            <span class="text-2xl font-extrabold text-white tabular-nums">
              {{ isRunning && systemStats.tps ? systemStats.tps.toFixed(1) : '0.0' }}
            </span>
            <span class="text-[10px] uppercase tracking-widest text-slate-400 font-bold">TPS</span>
          </div>
        </div>
        <div class="text-center">
          <div class="text-xs font-bold" :class="tpsInfo.text">{{ tpsInfo.label }}</div>
          <div class="text-xs text-slate-400 mt-1 tabular-nums">
            MSPT: <span :class="msptInfo.text" class="font-semibold">{{ msptInfo.label }}</span>
            <span v-if="systemStats.pingLatencyMs != null"> • Ping: {{ systemStats.pingLatencyMs }} ms</span>
          </div>
        </div>
      </ZCard>

      <ZCard class="lg:col-span-2 p-5 flex flex-col gap-3 relative">
        <div class="flex items-center justify-between">
          <h3 class="text-sm font-bold text-white">CPU & Tick History</h3>
          <span class="text-xs text-slate-400">Hover chart for sample details</span>
        </div>
        <div class="relative w-full h-44">
          <svg
            class="w-full h-full overflow-visible"
            viewBox="0 0 600 160"
            preserveAspectRatio="none"
            @mousemove="handleChartHover"
            @mouseleave="chartTooltip.visible = false"
          >
            <defs>
              <linearGradient id="zCpuArea" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stop-color="var(--color-accent)" stop-opacity="0.35" />
                <stop offset="100%" stop-color="var(--color-accent)" stop-opacity="0.0" />
              </linearGradient>
            </defs>
            <path :d="buildSvgSpline(cpuPoints, 600, 160, 100, 0, true)" fill="url(#zCpuArea)" />
            <path
              :d="buildSvgSpline(cpuPoints, 600, 160, 100, 0, false)"
              fill="none"
              stroke="var(--color-accent)"
              stroke-width="2.5"
            />
            <path
              :d="buildSvgSpline(tpsPoints, 600, 160, 20, 0, false)"
              fill="none"
              stroke="#4ade80"
              stroke-width="1.75"
              stroke-dasharray="4 4"
            />
          </svg>
          <div
            v-if="chartTooltip.visible"
            class="z-popover-glass pointer-events-none absolute z-20 rounded-xl px-3 py-2 text-xs text-slate-200 tabular-nums"
            :style="{ left: `${Math.min(chartTooltip.x + 12, 360)}px`, top: `${Math.max(8, chartTooltip.y - 40)}px` }"
          >
            <div class="font-bold text-white">{{ chartTooltip.time }}</div>
            <div>CPU: {{ chartTooltip.systemCpu }}% (Proc {{ chartTooltip.processCpu }}%)</div>
            <div>RAM: {{ chartTooltip.usedMemory }} / {{ chartTooltip.maxMemory }}</div>
            <div>TPS: {{ chartTooltip.tps }} • MSPT: {{ chartTooltip.mspt }}</div>
          </div>
        </div>
      </ZCard>
    </div>
  </div>
</template>

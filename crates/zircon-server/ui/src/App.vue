<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { ZAmbientCanvas, ZBadge, ZButton, ZDiscordPill, ZDrawer, ZirkyAvatar, ZirkyChatWidget, type ZirkyWidgetResult } from '@zircon/ui';
import type { CrashAnalysis, ServerInstance, SystemStats, TabId } from './types';
import { useApi } from './composables/useApi';
import { useConsole } from './composables/useConsole';
import {
  formatBytes,
  formatIdleTime,
  isFallingAsleep,
  isShuttingDown,
  isStopping,
  resolveInstanceConnectionUrl,
} from './composables/useFormatters';
import { showAlert } from './composables/useAlerts';

import AlertDialog from './components/AlertDialog.vue';
import AppSettingsModal from './components/AppSettingsModal.vue';
import CreateServerModal from './components/CreateServerModal.vue';
import CrashModal from './components/CrashModal.vue';
import EulaModal from './components/EulaModal.vue';

import LoginView from './views/LoginView.vue';
import StatsView from './views/StatsView.vue';
import ConsoleView from './views/ConsoleView.vue';
import ModsView from './views/ModsView.vue';
import FilesView from './views/FilesView.vue';
import PlayersView from './views/PlayersView.vue';
import BackupsView from './views/BackupsView.vue';
import WorldView from './views/WorldView.vue';
import SettingsView from './views/SettingsView.vue';

const { authenticated, sessionRestoring, currentUser, api, restoreSession, logout } = useApi();
const { connectConsole, disconnectConsole, setOnCrashDetected } = useConsole();

const instances = ref<ServerInstance[]>([]);
const selectedInstanceId = ref<string | null>(null);
const activeTab = ref<TabId>('mods');
const systemStats = ref<SystemStats>({});
const actionLoading = ref<Record<string, string | boolean>>({});

const mobileDrawerOpen = ref(false);
const showCreateModal = ref(false);
const showAppSettingsModal = ref(false);
const appSettingsInitialTab = ref<'account' | 'appearance' | 'system' | 'zirky' | 'users'>('account');
const zirkyFocusSection = ref<'provider' | 'disable' | 'update' | null>(null);

const updateAvailable = ref(false);
const updateVersion = ref('');
const updateBannerDismissed = ref(false);
const UPDATE_CHECK_INTERVAL_MS = 24 * 60 * 60 * 1000;
let updateCheckTimer: number | null = null;

async function checkServerUpdate(force = false) {
  if (!authenticated.value) return;
  try {
    const lastStr = localStorage.getItem('zircon.lastUpdateCheckAt');
    const lastMs = lastStr ? Number(lastStr) : 0;
    if (!force && lastMs && Date.now() - lastMs < UPDATE_CHECK_INTERVAL_MS) {
      return;
    }
    const res = await api<{
      currentVersion?: string;
      updateAvailable?: boolean;
      manifest?: { version?: string } | null;
    }>('/api/system/update/check');
    localStorage.setItem('zircon.lastUpdateCheckAt', String(Date.now()));
    if (res.updateAvailable && res.manifest?.version) {
      updateAvailable.value = true;
      updateVersion.value = res.manifest.version;
      const dismissedVer = localStorage.getItem('zircon.dismissedUpdateVer');
      if (dismissedVer === res.manifest.version) {
        updateBannerDismissed.value = true;
      }
    }
  } catch {
    /* ignore background check failures */
  }
}

function dismissUpdateBanner() {
  updateBannerDismissed.value = true;
  if (updateVersion.value) {
    try {
      localStorage.setItem('zircon.dismissedUpdateVer', updateVersion.value);
    } catch {
      /* ignore */
    }
  }
}

function openUpdateSettings() {
  appSettingsInitialTab.value = 'system';
  zirkyFocusSection.value = 'update';
  showAppSettingsModal.value = true;
}

function toggleMobileZirky() {
  window.dispatchEvent(new Event('zircon:zirky-toggle'));
}

function readZirkyPrefs(): { enabled: boolean; configured: boolean } {
  try {
    const raw = localStorage.getItem('zircon.zirkySettings');
    if (!raw) return { enabled: true, configured: false };
    const parsed = JSON.parse(raw) as { enabled?: boolean; provider?: string; apiKey?: string };
    const enabled = parsed.enabled !== false;
    const configured =
      parsed.provider === 'ollama' ||
      parsed.provider === 'lmstudio' ||
      Boolean(parsed.apiKey && parsed.apiKey.trim());
    return { enabled, configured };
  } catch {
    return { enabled: true, configured: false };
  }
}

const initialZirky = readZirkyPrefs();
const zirkyEnabled = ref(initialZirky.enabled);
const zirkyConfigured = ref(initialZirky.configured);

function syncZirkyPrefs() {
  const prefs = readZirkyPrefs();
  zirkyEnabled.value = prefs.enabled;
  zirkyConfigured.value = prefs.configured;
}

function openZirkySettings(focus: 'provider' | 'disable') {
  appSettingsInitialTab.value = 'zirky';
  zirkyFocusSection.value = focus;
  showAppSettingsModal.value = true;
}

function openUserSettings() {
  appSettingsInitialTab.value = 'account';
  zirkyFocusSection.value = null;
  showAppSettingsModal.value = true;
}
const adminAvatarUrl = ref<string>(
  typeof localStorage !== 'undefined' ? localStorage.getItem('zircon.adminAvatar') || '' : ''
);
function refreshAdminAvatar() {
  adminAvatarUrl.value =
    typeof localStorage !== 'undefined' ? localStorage.getItem('zircon.adminAvatar') || '' : '';
}
const showCrashModal = ref(false);
const showEulaModal = ref(false);
const eulaInstance = ref<ServerInstance | null>(null);
const crashAnalysis = ref<CrashAnalysis | null>(null);

let pollTimer: number | null = null;
let idleTicker: number | null = null;

const selectedInstance = computed<ServerInstance | null>(() => {
  if (!instances.value.length) return null;
  return instances.value.find((i) => i.id === selectedInstanceId.value) || instances.value[0];
});

const serverTabs: Array<{ id: TabId; label: string }> = [
  { id: 'mods', label: 'Mods & Packs' },
  { id: 'files', label: 'Files' },
  { id: 'console', label: 'Console' },
  { id: 'players', label: 'Players' },
  { id: 'backups', label: 'Backups' },
  { id: 'world', label: 'World' },
  { id: 'settings', label: 'Settings' },
];

const diskUsed = computed(() => systemStats.value.diskUsedBytes ?? 0);
const diskTotal = computed(() => systemStats.value.diskTotalBytes ?? 0);
const diskPct = computed(() =>
  diskTotal.value > 0 ? Math.min(100, Math.round((diskUsed.value / diskTotal.value) * 100)) : 0
);
const appVersion = computed(() => (systemStats.value as { version?: string }).version || '0.9.7');

function isInstanceSleeping(inst: ServerInstance): boolean {
  return (
    !inst.running &&
    !inst.booting &&
    !inst.stopping &&
    Boolean(inst.wakeable || inst.lastShutdownReason === 'idle_shutdown')
  );
}

function instanceStatusLabel(inst: ServerInstance): string {
  if (isFallingAsleep(inst, activeTab.value, selectedInstance.value?.id) || isInstanceSleeping(inst)) return 'sleeping';
  if (isShuttingDown(inst, actionLoading.value, activeTab.value, selectedInstance.value?.id)) return 'stopping';
  if (inst.booting || actionLoading.value[inst.id] === 'starting') return 'booting';
  if (inst.running) return 'online';
  return 'offline';
}

function instanceStatusTone(inst: ServerInstance): 'success' | 'warning' | 'danger' | 'neutral' {
  if (isInstanceSleeping(inst)) return 'warning';
  if (isStopping(inst, actionLoading.value, activeTab.value, selectedInstance.value?.id)) return 'warning';
  if (inst.booting || actionLoading.value[inst.id] === 'starting') return 'warning';
  if (inst.running) return 'success';
  if (inst.crashed) return 'danger';
  return 'neutral';
}

async function handleZirkyServerChat(
  history: Array<{ role: 'user' | 'assistant'; content: string }>
): Promise<ZirkyWidgetResult> {
  const last = (history[history.length - 1]?.content || '').trim();
  const lower = last.toLowerCase();
  const instId = selectedInstance.value?.id;

  let toolName = 'get_server_status';
  let args: Record<string, unknown> = instId ? { instance_id: instId } : {};

  if (lower.startsWith('{')) {
    const parsed = JSON.parse(last);
    toolName = parsed.name;
    args = parsed.arguments || {};
  } else if (lower.includes('crash') || lower.includes('error') || lower.includes('fix')) {
    toolName = 'get_crash_summary';
  } else if (lower.includes('mod')) {
    toolName = 'list_instance_mods';
  } else if (lower.includes('player') || lower.includes('op') || lower.includes('whitelist')) {
    toolName = 'list_players';
  } else if (lower.includes('log') || lower.includes('console')) {
    toolName = 'read_console_logs';
  } else if (lower.includes('file') || lower.includes('config')) {
    toolName = 'list_files';
  } else if (lower.includes('rollback') || lower.includes('undo')) {
    toolName = 'rollback_last_change';
  } else if (lower.includes('list') && lower.includes('server')) {
    toolName = 'list_instances';
    args = {};
  } else if (lower.includes('start') || lower.includes('wake')) {
    toolName = 'start_server';
  } else if (lower.includes('stop')) {
    toolName = 'stop_server';
  } else if (lower.includes('view-distance') || lower.includes('view distance')) {
    const m = lower.match(/\d+/);
    if (m && instId) {
      toolName = 'update_server_properties';
      args = { instance_id: instId, updates: { 'view-distance': Number(m[0]) } };
    }
  }

  const res = await api<{ success: boolean; content?: Record<string, unknown>; error?: string }>('/api/mcp', {
    method: 'POST',
    body: JSON.stringify({ name: toolName, arguments: args }),
  });

  let reply = res.error || 'MCP tool call failed.';
  if (res.success) {
    if (toolName === 'get_crash_summary' && res.content?.report) {
      const r = res.content.report as {
        category?: string;
        summary?: string;
        offendingMods?: string[];
        crashFile?: string;
      };
      const modsLine = r.offendingMods?.length
        ? `\nSuspected mods: ${r.offendingMods.join(', ')}`
        : '';
      const fileLine = r.crashFile ? `\nSource: ${r.crashFile}` : '';
      reply = `${r.category || 'Crash Report'}: ${r.summary || 'Crash detected.'}${modsLine}${fileLine}`;
    } else {
      reply = JSON.stringify(res.content, null, 2);
    }
  }

  return {
    reply,
    toolEvents: [
      {
        tool: toolName,
        success: Boolean(res.success),
        summary: res.success ? 'Completed via /api/mcp' : res.error || 'Error',
      },
    ],
  };
}

function instanceConnectionUrl(inst: ServerInstance): string {
  return resolveInstanceConnectionUrl(
    inst.publicAddress,
    inst.slug || inst.subdomain || '',
    systemStats.value.wanIp,
    systemStats.value.publicPort,
    typeof window !== 'undefined' ? window.location.host : 'localhost'
  );
}

async function copyConnectionUrl(inst: ServerInstance) {
  const url = instanceConnectionUrl(inst);
  try {
    if (navigator.clipboard) {
      await navigator.clipboard.writeText(url);
      await showAlert(`Copied connection address:\n${url}`);
    }
  } catch {
    await showAlert(url);
  }
}

async function loadInstances() {
  try {
    const data = await api<{ instances?: ServerInstance[] } | ServerInstance[]>('/api/instances');
    const rawList = Array.isArray(data) ? data : data.instances || [];
    const allowed = currentUser.value.role !== 'owner' ? currentUser.value.allowedInstances : null;
    const list = allowed ? rawList.filter((i) => allowed.includes(i.id)) : rawList;
    instances.value = list;
    if (list.length && (!selectedInstanceId.value || !list.some((i) => i.id === selectedInstanceId.value))) {
      selectedInstanceId.value = list[0].id;
    }
  } catch {
    /* ignore */
  }
}

async function loadStats() {
  try {
    const instId = selectedInstance.value?.id;
    const query = instId ? `?instanceId=${encodeURIComponent(instId)}` : '';
    systemStats.value = await api<SystemStats>(`/api/stats${query}`);
  } catch {
    /* ignore */
  }
}

async function fetchCrashAnalysis(instanceId = selectedInstance.value?.id) {
  if (!instanceId) {
    crashAnalysis.value = null;
    return;
  }
  const inst = instances.value.find((i) => i.id === instanceId);
  if (inst?.running || inst?.booting) {
    crashAnalysis.value = null;
    return;
  }
  try {
    const res = await api<CrashAnalysis | null>(`/api/instances/${instanceId}/crash-analysis`);
    crashAnalysis.value = res && res.isCrash ? res : null;
  } catch {
    crashAnalysis.value = null;
  }
}

async function startInstance(inst: ServerInstance) {
  crashAnalysis.value = null;
  actionLoading.value[inst.id] = 'starting';
  try {
    await api(`/api/instances/${inst.id}/start`, { method: 'POST' });
    await loadInstances();
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e);
    if (msg.toLowerCase().includes('eula')) {
      eulaInstance.value = inst;
      showEulaModal.value = true;
    } else {
      await showAlert(`Failed to start ${inst.name}: ${msg}`);
    }
  } finally {
    delete actionLoading.value[inst.id];
  }
}

async function stopInstance(inst: ServerInstance) {
  actionLoading.value[inst.id] = 'stopping';
  try {
    await api(`/api/instances/${inst.id}/stop`, { method: 'POST' });
    await loadInstances();
  } catch (e) {
    await showAlert(`Failed to stop ${inst.name}: ${e instanceof Error ? e.message : e}`);
  } finally {
    delete actionLoading.value[inst.id];
  }
}

async function restartInstance(inst: ServerInstance) {
  actionLoading.value[inst.id] = 'starting';
  try {
    await api(`/api/instances/${inst.id}/restart`, { method: 'POST' });
    await loadInstances();
  } catch (e) {
    await showAlert(`Failed to restart ${inst.name}: ${e instanceof Error ? e.message : e}`);
  } finally {
    delete actionLoading.value[inst.id];
  }
}

function selectInstance(id: string) {
  selectedInstanceId.value = id;
  mobileDrawerOpen.value = false;
  if (activeTab.value === 'stats') {
    activeTab.value = 'mods';
  }
  if (activeTab.value === 'console') {
    connectConsole(id);
  }
  void loadStats();
  void fetchCrashAnalysis(id);
}

function startPolling() {
  stopPolling();
  pollTimer = window.setInterval(async () => {
    if (!authenticated.value || document.hidden) return;
    await loadInstances();
    await loadStats();
  }, 5000);

  idleTicker = window.setInterval(() => {
    if (!authenticated.value) return;
    for (const inst of instances.value) {
      if (activeTab.value === 'world' && selectedInstance.value?.id === inst.id) continue;
      if (
        inst.running &&
        !inst.stopping &&
        (inst.playerCount ?? 0) === 0 &&
        typeof inst.idleRemainingSeconds === 'number' &&
        inst.idleRemainingSeconds > 0
      ) {
        inst.idleRemainingSeconds -= 1;
      }
    }
  }, 1000);
}

function stopPolling() {
  if (pollTimer !== null) {
    clearInterval(pollTimer);
    pollTimer = null;
  }
  if (idleTicker !== null) {
    clearInterval(idleTicker);
    idleTicker = null;
  }
  if (updateCheckTimer !== null) {
    clearInterval(updateCheckTimer);
    updateCheckTimer = null;
  }
}

let loginBootstrapped = false;

async function handleLoggedIn() {
  loginBootstrapped = true;
  await loadInstances();
  await loadStats();
  startPolling();
  void checkServerUpdate(false);
  if (updateCheckTimer === null) {
    updateCheckTimer = window.setInterval(() => {
      void checkServerUpdate(true);
    }, UPDATE_CHECK_INTERVAL_MS);
  }
}

async function handleLogout() {
  loginBootstrapped = false;
  stopPolling();
  disconnectConsole();
  await logout();
}

watch(authenticated, (isAuth) => {
  if (isAuth && !loginBootstrapped) {
    void handleLoggedIn();
  } else if (!isAuth) {
    loginBootstrapped = false;
  }
});

watch(activeTab, (tab) => {
  if (tab === 'console') {
    connectConsole(selectedInstance.value?.id ?? null);
  }
  if (tab === 'stats' || tab === 'settings') {
    void loadStats();
  }
});

watch(
  () => selectedInstance.value?.id,
  (id) => {
    if (id && activeTab.value === 'console') {
      connectConsole(id);
    }
    if (id) {
      void fetchCrashAnalysis(id);
      void loadStats();
    }
  }
);

onMounted(async () => {
  setOnCrashDetected(() => {
    void fetchCrashAnalysis();
  });
  const ok = await restoreSession();
  if (ok && !loginBootstrapped) {
    await handleLoggedIn();
  }
});

onUnmounted(() => {
  stopPolling();
  disconnectConsole();
});
</script>

<template>
  <div class="relative h-full w-full flex flex-col bg-bg text-text overflow-hidden">
    <ZAmbientCanvas />
    <AlertDialog />

    <CreateServerModal
      :open="showCreateModal"
      :instances="instances"
      @close="showCreateModal = false"
      @created="loadInstances().then(() => { if ($event) selectInstance($event); })"
    />
    <CrashModal
      :open="showCrashModal"
      :instance-id="selectedInstance?.id ?? null"
      :analysis="crashAnalysis"
      @close="showCrashModal = false"
      @fixed="loadInstances(); fetchCrashAnalysis()"
    />
    <EulaModal
      :open="showEulaModal"
      :instance="eulaInstance"
      @close="showEulaModal = false"
      @accepted="eulaInstance && startInstance(eulaInstance)"
    />
    <AppSettingsModal
      :open="showAppSettingsModal"
      :initial-tab="appSettingsInitialTab"
      :focus-section="zirkyFocusSection"
      :instances="instances"
      @close="showAppSettingsModal = false; zirkyFocusSection = null; refreshAdminAvatar(); syncZirkyPrefs()"
      @zirky-updated="syncZirkyPrefs"
    />

    <!-- Session Restore Splash -->
    <div v-if="sessionRestoring" class="relative z-10 flex-1 flex items-center justify-center">
      <div class="flex flex-col items-center gap-3">
        <img src="/zircon-icon.svg" alt="Zircon" class="w-12 h-12 animate-pulse" />
        <span class="text-xs font-semibold text-slate-400 tracking-widest uppercase">Connecting…</span>
      </div>
    </div>

    <!-- Login View -->
    <LoginView v-else-if="!authenticated" @logged-in="handleLoggedIn" />

    <!-- Authenticated Dashboard Shell -->
    <div v-else class="z-workspace-shell relative z-10 flex flex-1 min-h-0">
      <!-- Desktop Persistent Sidebar (md and up) -->
      <aside class="hidden md:flex w-64 min-w-[16rem] flex-col border-r border-white/10 bg-sidebar/60 backdrop-blur-2xl">
        <div class="px-4 pt-4 pb-3 flex items-center justify-between">
          <div>
            <img
              src="/zircon-title.svg"
              alt="Zircon"
              class="h-8 w-auto select-none drop-shadow-[0_0_12px_var(--color-accent-glow)]"
              draggable="false"
            />
            <div class="text-slate-500 text-[9px] tracking-[0.22em] font-bold mt-1 uppercase font-mono">
              SERVER MANAGER · v{{ appVersion }}
            </div>
          </div>
        </div>

        <!-- Global System Stats Button -->
        <div class="px-3 pb-3">
          <button
            type="button"
            class="w-full flex items-center gap-2.5 px-3 py-2.5 rounded-xl text-xs font-bold transition-all"
            :class="activeTab === 'stats' ? 'z-nav-active text-white' : 'z-card text-slate-300 hover:border-[var(--color-accent-border)]'"
            @click="activeTab = 'stats'"
          >
            <svg class="w-4 h-4 text-[var(--color-accent)] shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <path d="M3 3v18h18" />
              <path d="M18 17V9" />
              <path d="M13 17V5" />
              <path d="M8 17v-3" />
            </svg>
            <span>System Stats</span>
          </button>
        </div>

        <div class="px-3 pb-1.5 text-[10px] font-bold uppercase tracking-widest text-slate-500">
          Server Instances ({{ instances.length }})
        </div>

        <!-- Instance Cards with 1-Click Start / Wake / Stop -->
        <nav class="flex-1 overflow-y-auto px-3 flex flex-col gap-2 pb-3">
          <div
            v-for="inst in instances"
            :key="inst.id"
            class="rounded-xl p-2.5 flex flex-col gap-2 transition-all cursor-pointer"
            :class="
              selectedInstance?.id === inst.id && activeTab !== 'stats'
                ? 'z-nav-active text-white'
                : 'z-card hover:border-[var(--color-accent-border)]'
            "
            @click="selectInstance(inst.id)"
          >
            <div class="flex items-center justify-between gap-2">
              <span class="text-xs font-bold text-white truncate">{{ inst.name }}</span>
              <ZBadge :tone="instanceStatusTone(inst)">{{ instanceStatusLabel(inst) }}</ZBadge>
            </div>

            <div class="flex items-center justify-between text-[10px] text-slate-400 tabular-nums">
              <span class="uppercase font-semibold">
                {{ inst.loaderType || inst.modLoader?.type || 'vanilla' }} {{ inst.mcVersion || inst.minecraftVersion }}
              </span>
              <span>
                {{ inst.ramAuto ? 'Auto RAM' : `${inst.ramGB ?? 4} GB` }} • {{ inst.playerCount ?? 0 }}/{{ inst.maxPlayers ?? 20 }}
              </span>
            </div>

            <button
              type="button"
              class="w-full px-2 py-1 rounded-lg bg-black/25 border border-white/10 hover:border-[var(--color-accent-border)] text-[10px] font-mono text-slate-300 flex items-center justify-between gap-1.5 transition-colors"
              title="Copy connection URL"
              @click.stop="copyConnectionUrl(inst)"
            >
              <span class="truncate">{{ instanceConnectionUrl(inst) }}</span>
              <span class="text-[var(--color-accent)] shrink-0 font-sans font-bold">Copy</span>
            </button>

            <div
              v-if="inst.running && (inst.playerCount ?? 0) === 0 && typeof inst.idleRemainingSeconds === 'number' && inst.idleRemainingSeconds > 0"
              class="text-[10px] text-amber-300/90 tabular-nums"
            >
              Idle sleep in {{ formatIdleTime(inst.idleRemainingSeconds) }}
            </div>

            <div class="flex items-center gap-1.5" @click.stop>
              <ZButton
                v-if="(!inst.running && !inst.booting) || inst.crashed || (selectedInstance?.id === inst.id && Boolean(crashAnalysis?.isCrash))"
                variant="primary"
                size="sm"
                class="flex-1 z-btn-accent"
                :loading="actionLoading[inst.id] === 'starting'"
                @click="startInstance(inst)"
              >
                {{ isInstanceSleeping(inst) ? 'Wake' : 'Start' }}
              </ZButton>
              <ZButton
                v-else
                variant="danger"
                size="sm"
                class="flex-1"
                :loading="actionLoading[inst.id] === 'stopping'"
                @click="stopInstance(inst)"
              >
                Stop Server
              </ZButton>
              <ZButton
                variant="ghost"
                size="sm"
                class="px-2.5 shrink-0"
                title="Restart Server"
                aria-label="Restart Server"
                :disabled="!inst.running || actionLoading[inst.id] === 'starting' || actionLoading[inst.id] === 'stopping'"
                :loading="inst.running && actionLoading[inst.id] === 'starting'"
                @click="restartInstance(inst)"
              >
                <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
                  <path d="M21 12a9 9 0 1 1-2.64-6.36" />
                  <polyline points="21 3 21 9 15 9" />
                </svg>
              </ZButton>
            </div>
          </div>
        </nav>

        <!-- Create / Import + NVMe Storage Bar + Admin Footer -->
        <div class="p-3 border-t border-white/10 flex flex-col gap-2.5">
          <ZButton variant="ghost" size="sm" class="w-full" @click="showCreateModal = true">
            + Create / Import Server
          </ZButton>

          <div v-if="diskTotal > 0" class="flex flex-col gap-1">
            <div class="flex items-center justify-between text-[10px] text-slate-400 tabular-nums">
              <span>NVMe Storage</span>
              <span>{{ formatBytes(diskUsed) }} / {{ formatBytes(diskTotal) }}</span>
            </div>
            <div class="h-1.5 rounded-full bg-white/10 overflow-hidden">
              <div class="h-full rounded-full bg-[var(--color-accent)] transition-all" :style="{ width: `${diskPct}%` }" />
            </div>
          </div>

          <div class="flex items-center justify-between gap-2 pt-1 border-t border-white/10">
            <button
              type="button"
              class="flex items-center gap-2 min-w-0 text-left hover:text-white transition-colors"
              @click="openUserSettings"
            >
              <img
                v-if="adminAvatarUrl"
                :src="adminAvatarUrl"
                alt="User"
                class="w-7 h-7 rounded-lg object-cover border border-[var(--color-accent-border)] shrink-0"
              />
              <div v-else class="w-7 h-7 rounded-lg bg-[var(--color-accent-focus)] border border-[var(--color-accent-border)] flex items-center justify-center text-[11px] font-bold text-[var(--color-accent)] uppercase shrink-0">
                {{ currentUser.username.slice(0, 2) }}
              </div>
              <div class="min-w-0">
                <div class="text-xs font-bold text-white truncate">{{ currentUser.username }}</div>
                <div class="text-[10px] text-slate-400">User &amp; App Settings</div>
              </div>
            </button>
            <ZButton variant="ghost" size="sm" @click="handleLogout">Sign Out</ZButton>
          </div>
        </div>
      </aside>

      <!-- Mobile Collapsible Instance Drawer (< md) -->
      <ZDrawer :open="mobileDrawerOpen" title="Server Instances" @close="mobileDrawerOpen = false">
        <div class="flex flex-col gap-2.5 h-full">
          <ZButton
            variant="ghost"
            size="sm"
            class="w-full justify-start"
            @click="mobileDrawerOpen = false; activeTab = 'stats'"
          >
            System Stats
          </ZButton>
          <ZButton
            variant="primary"
            class="w-full z-btn-accent"
            @click="mobileDrawerOpen = false; showCreateModal = true"
          >
            + Create / Import Server
          </ZButton>
          <div class="flex-1 overflow-y-auto flex flex-col gap-2">
            <div
              v-for="inst in instances"
              :key="inst.id"
              class="rounded-xl p-3 flex flex-col gap-2"
              :class="selectedInstance?.id === inst.id ? 'z-nav-active text-white' : 'z-well text-slate-300'"
              @click="selectInstance(inst.id)"
            >
              <div class="flex items-center justify-between gap-2">
                <span class="text-xs font-bold truncate">{{ inst.name }}</span>
                <ZBadge :tone="instanceStatusTone(inst)">{{ instanceStatusLabel(inst) }}</ZBadge>
              </div>
              <span class="text-[11px] text-slate-400">{{ inst.loaderType }} {{ inst.mcVersion }}</span>
            </div>
          </div>
          <div class="pt-3 border-t border-white/10 flex items-center justify-between">
            <ZButton variant="ghost" size="sm" @click="mobileDrawerOpen = false; showAppSettingsModal = true">
              App Settings
            </ZButton>
            <ZButton variant="danger" size="sm" @click="handleLogout">Sign Out</ZButton>
          </div>
        </div>
      </ZDrawer>

      <!-- Main Workspace -->
      <div class="flex-1 flex flex-col min-w-0 min-h-0">
        <!-- Top Header Bar -->
        <header class="shrink-0 border-b border-white/10 bg-sidebar/40 backdrop-blur-xl px-4 py-2.5 flex items-center justify-between gap-3">
          <div class="flex items-center gap-2 min-w-0">
            <!-- Mobile Hamburger + Active Instance Pill -->
            <button
              type="button"
              class="md:hidden min-h-[40px] px-2.5 rounded-xl bg-white/5 border border-white/10 text-slate-200 flex items-center gap-2"
              @click="mobileDrawerOpen = true"
            >
              <span>☰</span>
              <span class="text-xs font-bold truncate max-w-[140px]">{{ selectedInstance?.name || 'Servers' }}</span>
            </button>

            <!-- Consolidated Desktop Tab Bar -->
            <nav class="hidden md:flex items-center gap-1 flex-wrap">
              <button
                v-for="tab in serverTabs"
                :key="tab.id"
                type="button"
                class="px-3 py-1.5 rounded-lg text-xs font-bold transition-all"
                :class="
                  activeTab === tab.id
                    ? 'z-segmented-pill active'
                    : 'text-slate-400 hover:text-white hover:bg-white/5'
                "
                @click="activeTab = tab.id"
              >
                {{ tab.label }}
              </button>
            </nav>
          </div>

          <!-- Active Instance Context, Quick Power & Mobile Zirky -->
          <div class="flex items-center gap-2 shrink-0">
            <ZDiscordPill />
            <span v-if="selectedInstance && (selectedInstance.slug || selectedInstance.subdomain)" class="hidden lg:inline text-xs font-mono text-slate-400">
              /{{ selectedInstance.slug || selectedInstance.subdomain }}
            </span>
            <ZButton
              v-if="selectedInstance?.running"
              variant="ghost"
              size="sm"
              :loading="actionLoading[selectedInstance.id] === 'starting'"
              @click="restartInstance(selectedInstance)"
            >
              Restart
            </ZButton>
            <button
              v-if="zirkyEnabled"
              type="button"
              class="md:hidden min-h-[40px] px-2.5 rounded-xl bg-white/5 border border-[var(--color-accent-border)] flex items-center gap-1.5"
              title="Toggle Zirky AI"
              @click="toggleMobileZirky"
            >
              <ZirkyAvatar :state="crashAnalysis || selectedInstance?.crashed ? 'alert' : 'idle'" :size="28" />
            </button>
          </div>
        </header>

        <!-- 24h Update Available Notification Banner -->
        <div
          v-if="updateAvailable && !updateBannerDismissed"
          class="mx-4 mt-3 px-4 py-2.5 rounded-xl border border-[var(--color-accent-border)] bg-[var(--color-accent-focus)] flex flex-wrap items-center justify-between gap-3"
        >
          <div class="text-xs text-slate-200">
            <strong class="text-white">Zircon Server v{{ updateVersion }}</strong>
            is available (running v{{ appVersion }}).
          </div>
          <div class="flex items-center gap-2">
            <ZButton variant="primary" size="sm" class="z-btn-accent" @click="openUpdateSettings">
              Update in Settings
            </ZButton>
            <ZButton variant="ghost" size="sm" @click="dismissUpdateBanner">Dismiss</ZButton>
          </div>
        </div>

        <!-- Scrollable Content Pane -->
        <main class="flex-1 overflow-y-auto p-4 sm:p-5 pb-24 md:pb-5">
          <StatsView
            v-if="activeTab === 'stats'"
            :selected-instance="selectedInstance"
            :system-stats="systemStats"
            @refresh="loadStats()"
          />
          <ConsoleView
            v-else-if="activeTab === 'console'"
            :instance="selectedInstance"
            :crash-analysis="crashAnalysis"
            :zirky-enabled="zirkyEnabled"
            @open-crash="showCrashModal = true"
          />
          <ModsView v-else-if="activeTab === 'mods'" :instance="selectedInstance" />
          <FilesView v-else-if="activeTab === 'files'" :instance="selectedInstance" />
          <PlayersView v-else-if="activeTab === 'players'" :instance="selectedInstance" />
          <BackupsView
            v-else-if="activeTab === 'backups'"
            :instance="selectedInstance"
            @refresh-instances="loadInstances"
          />
          <WorldView v-else-if="activeTab === 'world'" :instance="selectedInstance" />
          <SettingsView
            v-else-if="activeTab === 'settings'"
            :instance="selectedInstance"
            :system-stats="systemStats"
            @refresh-instances="loadInstances"
            @instance-deleted="selectedInstanceId = null; loadInstances()"
          />
        </main>

        <!-- Mobile Sticky Scrollable Bottom Tab Bar (< md, 44px+ touch targets) -->
        <nav class="md:hidden fixed bottom-0 inset-x-0 z-30 border-t border-white/10 bg-sidebar/90 backdrop-blur-2xl px-2 py-1.5 flex items-center gap-1 overflow-x-auto flex-nowrap">
          <button
            v-for="tab in serverTabs"
            :key="tab.id"
            type="button"
            class="min-h-[44px] shrink-0 whitespace-nowrap px-3.5 rounded-xl text-xs font-bold transition-all flex items-center justify-center"
            :class="activeTab === tab.id ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
            @click="activeTab = tab.id"
          >
            {{ tab.label }}
          </button>
        </nav>
      </div>
    </div>

    <ZirkyChatWidget
      v-if="authenticated"
      :enabled="zirkyEnabled"
      :configured="zirkyConfigured"
      :hide-mobile-fab="true"
      :context-label="selectedInstance ? `${selectedInstance.name} · ${activeTab}` : 'Server Manager'"
      :has-alert="Boolean(crashAnalysis || selectedInstance?.crashed)"
      :quick-prompts="[
        'Check why my server crashed',
        'List installed mods',
        'Show server status & TPS',
        'Set view-distance to 8',
      ]"
      :on-send="handleZirkyServerChat"
      @open-settings="openZirkySettings"
    />
  </div>
</template>

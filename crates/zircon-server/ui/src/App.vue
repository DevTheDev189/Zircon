<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { ZAmbientCanvas, ZBadge, ZButton, ZDiscordPill, ZDrawer, ZirkyAvatar, ZirkyChatWidget, type ZirkyChatSession, type ZirkyStreamCallbacks, type ZirkyWidgetResult, type ZirkyWidgetToolEvent } from '@zircon/ui';
import type { CrashAnalysis, ServerInstance, SystemStats, TabId } from './types';
import { getToken, useApi } from './composables/useApi';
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
const zirkyFocusSection = ref<'provider' | 'local' | 'disable' | 'update' | null>(null);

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

function openZirkySettings(focus: 'provider' | 'local' | 'disable') {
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

const zirkySessions = ref<ZirkyChatSession[]>([]);

async function loadZirkySessions() {
  if (!authenticated.value) return;
  try {
    const res = await api<{ sessions?: ZirkyChatSession[] }>('/api/ai/sessions');
    zirkySessions.value = res.sessions || [];
  } catch {
    /* ignore */
  }
}

async function saveZirkySession(sess: ZirkyChatSession) {
  try {
    await api('/api/ai/sessions', {
      method: 'POST',
      body: JSON.stringify(sess),
    });
    await loadZirkySessions();
  } catch {
    /* ignore */
  }
}

async function deleteZirkySession(id: string) {
  try {
    await api(`/api/ai/sessions/${encodeURIComponent(id)}`, { method: 'DELETE' });
    zirkySessions.value = zirkySessions.value.filter((s) => s.id !== id);
  } catch {
    /* ignore */
  }
}

watch(authenticated, (isAuth) => {
  if (isAuth) void loadZirkySessions();
  else zirkySessions.value = [];
}, { immediate: true });

async function handleZirkyServerChat(
  history: Array<{ role: 'user' | 'assistant'; content: string }>,
  callbacks?: ZirkyStreamCallbacks
): Promise<ZirkyWidgetResult> {
  let prefs: {
    provider?: string;
    apiKey?: string;
    model?: string;
    baseUrl?: string;
  } = {};
  try {
    const raw = localStorage.getItem('zircon.zirkySettings');
    if (raw) prefs = JSON.parse(raw);
  } catch {
    /* ignore */
  }

  const headers: Record<string, string> = { 'Content-Type': 'application/json' };
  const token = getToken();
  if (token) headers['Authorization'] = `Bearer ${token}`;

  const res = await fetch('/api/ai/chat/stream', {
    method: 'POST',
    headers,
    body: JSON.stringify({
      provider: prefs.provider || 'openrouter',
      apiKey: prefs.apiKey || '',
      model: prefs.model || '',
      baseUrl: prefs.baseUrl || '',
      instanceId: selectedInstance.value?.id || null,
      messages: history,
      approvedCalls: callbacks?.approvedCalls || [],
    }),
  });

  if (res.status === 401) {
    await logout();
    throw new Error('Session expired. Please log in again.');
  }
  if (!res.ok || !res.body) {
    const text = await res.text().catch(() => '');
    throw new Error(text || `HTTP ${res.status}`);
  }

  const reader = res.body.getReader();
  const decoder = new TextDecoder();
  let buffer = '';
  let fullReply = '';
  const toolEvents: ZirkyWidgetToolEvent[] = [];

  const handleFrame = (frame: string) => {
    let eventName = 'message';
    const dataLines: string[] = [];
    for (const rawLine of frame.split(/\r?\n/)) {
      if (rawLine.startsWith('event:')) {
        eventName = rawLine.slice(6).trim();
      } else if (rawLine.startsWith('data:')) {
        dataLines.push(rawLine.slice(5).trimStart());
      }
    }
    if (!dataLines.length) return;
    let payload: Record<string, unknown> = {};
    try {
      payload = JSON.parse(dataLines.join('\n')) as Record<string, unknown>;
    } catch {
      return;
    }

    if (eventName === 'token' && typeof payload.text === 'string') {
      fullReply += payload.text;
      callbacks?.onToken?.(payload.text);
    } else if (eventName === 'thinking' && typeof payload.text === 'string') {
      callbacks?.onThinking?.(payload.text);
    } else if (eventName === 'phase' && typeof payload.phase === 'string') {
      if (payload.phase === 'thinking' || payload.phase === 'tools' || payload.phase === 'output') {
        callbacks?.onPhase?.(payload.phase);
      }
    } else if (eventName === 'tool' && typeof payload.tool === 'string') {
      const ev: ZirkyWidgetToolEvent = {
        tool: payload.tool,
        success: Boolean(payload.success),
        summary: String(payload.summary || ''),
      };
      toolEvents.push(ev);
      callbacks?.onToolEvent?.(ev);
    } else if (eventName === 'options' && typeof payload.question === 'string') {
      callbacks?.onOptions?.({
        question: payload.question,
        options: Array.isArray(payload.options) ? payload.options : [],
      });
    } else if (eventName === 'approval' && typeof payload.tool === 'string') {
      callbacks?.onApproval?.({
        id: String(payload.id || 'call_0'),
        tool: payload.tool,
        summary: String(payload.summary || `Execute ${payload.tool}`),
        arguments: (payload.arguments as Record<string, unknown>) || {},
      });
    } else if (eventName === 'error') {
      throw new Error(String(payload.error || 'Zirky stream failed'));
    }
  };

  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    buffer += decoder.decode(value, { stream: true });
    let sepIdx: number;
    while ((sepIdx = buffer.search(/\r?\n\r?\n/)) !== -1) {
      const frame = buffer.slice(0, sepIdx);
      const matchLen = buffer.slice(sepIdx).match(/^\r?\n\r?\n/)?.[0].length || 2;
      buffer = buffer.slice(sepIdx + matchLen);
      if (frame.trim()) handleFrame(frame);
    }
  }
  if (buffer.trim()) handleFrame(buffer);

  return {
    reply: fullReply || 'No response received from Zirky.',
    toolEvents,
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
      :sessions="zirkySessions"
      :on-save-session="saveZirkySession"
      :on-delete-session="deleteZirkySession"
      :on-send="handleZirkyServerChat"
      @open-settings="openZirkySettings"
    />
  </div>
</template>

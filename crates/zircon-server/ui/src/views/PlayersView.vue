<script setup lang="ts">
import { ref, watch } from 'vue';
import { ZBadge, ZButton, ZCard, ZInput, ZWell } from '@zircon/ui';
import type { PlayerEntry, ServerInstance } from '../types';
import { formatDate } from '../composables/useFormatters';
import { useApi } from '../composables/useApi';
import { showAlert, showPrompt } from '../composables/useAlerts';

const props = defineProps<{
  instance: ServerInstance | null;
}>();

const { api } = useApi();

const loading = ref(false);
const whitelistEnabled = ref(false);
const whitelist = ref<PlayerEntry[]>([]);
const ops = ref<PlayerEntry[]>([]);
const bans = ref<PlayerEntry[]>([]);
const history = ref<PlayerEntry[]>([]);
const online = ref<string[]>([]);

const whitelistInput = ref('');
const opInput = ref('');
const banName = ref('');
const banReason = ref('');

function playerName(p: PlayerEntry | string): string {
  return typeof p === 'string' ? p : p.name;
}

async function loadPlayers() {
  if (!props.instance) return;
  loading.value = true;
  try {
    const [wl, opRes, banRes, histRes, onlineRes, propsRes] = await Promise.all([
      api<{ players?: PlayerEntry[] }>(`/api/instances/${props.instance.id}/players/whitelist`),
      api<{ players?: PlayerEntry[] }>(`/api/instances/${props.instance.id}/players/ops`),
      api<{ players?: PlayerEntry[] }>(`/api/instances/${props.instance.id}/players/bans`),
      api<{ players?: PlayerEntry[] }>(`/api/instances/${props.instance.id}/players/history`),
      api<{ players?: string[] }>(`/api/instances/${props.instance.id}/players/online`).catch(() => ({ players: [] })),
      api<{ properties?: Record<string, string> }>(`/api/instances/${props.instance.id}/server-properties`).catch(() => ({
        properties: {} as Record<string, string>,
      })),
    ]);
    whitelist.value = wl.players || [];
    ops.value = opRes.players || [];
    bans.value = banRes.players || [];
    history.value = histRes.players || [];
    online.value = onlineRes.players || props.instance.onlinePlayers || [];
    whitelistEnabled.value = propsRes.properties?.['white-list'] === 'true';
  } catch {
    /* ignore */
  } finally {
    loading.value = false;
  }
}

async function toggleWhitelist() {
  if (!props.instance) return;
  try {
    const next = !whitelistEnabled.value;
    const data = await api<{ properties?: Record<string, string> }>(
      `/api/instances/${props.instance.id}/server-properties`
    );
    const updated = { ...(data.properties || {}), 'white-list': next ? 'true' : 'false' };
    await api(`/api/instances/${props.instance.id}/server-properties`, {
      method: 'POST',
      body: JSON.stringify({ properties: updated }),
    });
    whitelistEnabled.value = next;
    await showAlert(`Whitelist ${next ? 'enabled' : 'disabled'}. Restart the server to apply.`);
  } catch (e) {
    await showAlert(`Failed to toggle whitelist: ${e instanceof Error ? e.message : e}`);
  }
}

async function addPlayer(list: 'whitelist' | 'ops', name: string) {
  if (!props.instance || !name.trim()) return;
  try {
    await api(`/api/instances/${props.instance.id}/players/${list}`, {
      method: 'POST',
      body: JSON.stringify({ name: name.trim() }),
    });
    if (list === 'whitelist') whitelistInput.value = '';
    else opInput.value = '';
    await loadPlayers();
  } catch (e) {
    await showAlert(`Failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function removePlayer(list: 'whitelist' | 'ops' | 'bans', name: string) {
  if (!props.instance) return;
  try {
    await api(`/api/instances/${props.instance.id}/players/${list}/${encodeURIComponent(name)}`, {
      method: 'DELETE',
    });
    await loadPlayers();
  } catch (e) {
    await showAlert(`Failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function addBan(name = banName.value, reason = banReason.value) {
  if (!props.instance || !name.trim()) return;
  try {
    await api(`/api/instances/${props.instance.id}/players/bans`, {
      method: 'POST',
      body: JSON.stringify({ name: name.trim(), reason: reason.trim() }),
    });
    banName.value = '';
    banReason.value = '';
    await loadPlayers();
  } catch (e) {
    await showAlert(`Ban failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function kickPlayer(name: string) {
  if (!props.instance) return;
  const reason = await showPrompt(`Kick reason for "${name}" (optional):`, 'Kicked by administrator', 'Kick Player', 'Kick');
  if (reason === null) return;
  try {
    await api(`/api/instances/${props.instance.id}/players/kick`, {
      method: 'POST',
      body: JSON.stringify({ name, reason: reason.trim() }),
    });
    await loadPlayers();
  } catch (e) {
    await showAlert(`Kick failed: ${e instanceof Error ? e.message : e}`);
  }
}

watch(
  () => props.instance?.id,
  () => void loadPlayers(),
  { immediate: true }
);
</script>

<template>
  <div v-if="!instance" class="z-card p-8 text-center text-slate-400">
    Select a server instance to manage players.
  </div>

  <div v-else class="z-view-stage flex flex-col gap-5">
    <!-- Online Players -->
    <ZCard class="z-piece-top p-4 flex flex-col gap-3">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2">
          <h3 class="text-sm font-bold text-white">Online Players</h3>
          <ZBadge tone="success">{{ online.length }}</ZBadge>
        </div>
        <ZButton variant="ghost" size="sm" :loading="loading" @click="loadPlayers">Refresh</ZButton>
      </div>

      <div v-if="!online.length" class="text-xs text-slate-400 py-3">No players currently online.</div>
      <div v-else class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2.5">
        <ZWell v-for="name in online" :key="name" class="p-3 flex items-center justify-between gap-2">
          <span class="text-sm font-bold text-white truncate">{{ name }}</span>
          <div class="flex items-center gap-1.5">
            <ZButton variant="ghost" size="sm" @click="addPlayer('ops', name)">Op</ZButton>
            <ZButton variant="ghost" size="sm" @click="kickPlayer(name)">Kick</ZButton>
            <ZButton variant="danger" size="sm" @click="addBan(name, 'Banned by administrator')">Ban</ZButton>
          </div>
        </ZWell>
      </div>
    </ZCard>

    <!-- Whitelist & Operators -->
    <div class="z-piece-left grid grid-cols-1 lg:grid-cols-2 gap-4">
      <ZCard class="p-4 flex flex-col gap-3">
        <div class="flex items-center justify-between">
          <div>
            <h3 class="text-sm font-bold text-white">Whitelist</h3>
            <p class="text-xs text-slate-400">Restrict server access to approved players</p>
          </div>
          <ZButton :variant="whitelistEnabled ? 'primary' : 'ghost'" size="sm" @click="toggleWhitelist">
            {{ whitelistEnabled ? 'Enabled' : 'Disabled' }}
          </ZButton>
        </div>

        <form class="flex gap-2" @submit.prevent="addPlayer('whitelist', whitelistInput)">
          <ZInput v-model="whitelistInput" placeholder="Player username…" class="flex-1" />
          <ZButton type="submit" variant="primary" size="sm" class="z-btn-accent">Add</ZButton>
        </form>

        <div class="flex flex-col gap-1.5 max-h-60 overflow-y-auto">
          <ZWell v-for="p in whitelist" :key="playerName(p)" class="px-3 py-2 flex items-center justify-between">
            <span class="text-xs font-semibold text-white">{{ playerName(p) }}</span>
            <button type="button" class="text-xs text-rose-400 hover:underline" @click="removePlayer('whitelist', playerName(p))">
              Remove
            </button>
          </ZWell>
        </div>
      </ZCard>

      <ZCard class="p-4 flex flex-col gap-3">
        <div>
          <h3 class="text-sm font-bold text-white">Operators</h3>
          <p class="text-xs text-slate-400">Players with server administrator privileges</p>
        </div>

        <form class="flex gap-2" @submit.prevent="addPlayer('ops', opInput)">
          <ZInput v-model="opInput" placeholder="Player username…" class="flex-1" />
          <ZButton type="submit" variant="primary" size="sm" class="z-btn-accent">Op</ZButton>
        </form>

        <div class="flex flex-col gap-1.5 max-h-60 overflow-y-auto">
          <ZWell v-for="p in ops" :key="playerName(p)" class="px-3 py-2 flex items-center justify-between">
            <span class="text-xs font-semibold text-white">{{ playerName(p) }}</span>
            <button type="button" class="text-xs text-rose-400 hover:underline" @click="removePlayer('ops', playerName(p))">
              Deop
            </button>
          </ZWell>
        </div>
      </ZCard>
    </div>

    <!-- Bans & History -->
    <div class="z-piece-bottom grid grid-cols-1 lg:grid-cols-2 gap-4">
      <ZCard class="p-4 flex flex-col gap-3">
        <h3 class="text-sm font-bold text-white">Banned Players</h3>
        <form class="flex flex-col sm:flex-row gap-2" @submit.prevent="addBan()">
          <ZInput v-model="banName" placeholder="Username" class="flex-1" />
          <ZInput v-model="banReason" placeholder="Reason (optional)" class="flex-1" />
          <ZButton type="submit" variant="danger" size="sm">Ban</ZButton>
        </form>
        <div class="flex flex-col gap-1.5 max-h-52 overflow-y-auto">
          <ZWell v-for="p in bans" :key="playerName(p)" class="px-3 py-2 flex items-center justify-between gap-2">
            <div class="min-w-0">
              <div class="text-xs font-semibold text-white">{{ playerName(p) }}</div>
              <div v-if="p.reason" class="text-[11px] text-slate-400 truncate">{{ p.reason }}</div>
            </div>
            <ZButton variant="ghost" size="sm" @click="removePlayer('bans', playerName(p))">Unban</ZButton>
          </ZWell>
        </div>
      </ZCard>

      <ZCard class="p-4 flex flex-col gap-3">
        <h3 class="text-sm font-bold text-white">Recent Player History</h3>
        <div v-if="!history.length" class="text-xs text-slate-400 py-4">No player history recorded yet.</div>
        <div v-else class="flex flex-col gap-1.5 max-h-52 overflow-y-auto">
          <ZWell v-for="p in history" :key="playerName(p)" class="px-3 py-2 flex items-center justify-between gap-2">
            <span class="text-xs font-semibold text-white">{{ playerName(p) }}</span>
            <span class="text-[11px] text-slate-400 tabular-nums">{{ formatDate(p.lastSeen) }}</span>
          </ZWell>
        </div>
      </ZCard>
    </div>
  </div>
</template>

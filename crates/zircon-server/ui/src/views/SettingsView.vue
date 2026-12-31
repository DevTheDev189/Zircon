<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import {
  ZButton,
  ZCard,
  ZInput,
  ZModal,
  ZSelect,
  ZSlider,
  ZWell,
} from '@zircon/ui';
import type { ServerBranding, ServerInstance, SystemStats } from '../types';
import { resolveInstanceConnectionUrl } from '../composables/useFormatters';
import { getToken, useApi } from '../composables/useApi';
import { showAlert, showConfirm } from '../composables/useAlerts';

const props = defineProps<{
  instance: ServerInstance | null;
  systemStats: SystemStats;
}>();

const emit = defineEmits<{
  (e: 'refresh-instances'): void;
  (e: 'instance-deleted'): void;
}>();

const { api } = useApi();

const form = ref({
  name: '',
  subdomain: '',
  mcVersion: '1.21.4',
  loaderType: 'fabric',
  loaderVersion: '',
  ramAuto: true,
  ramGB: 4,
  extraJvmArgs: '',
  idleShutdownEnabled: false,
  idleShutdownMinutes: 5,
  autoStart: false,
  joinGateMode: 'universal',
  publicAddress: '',
});

const savingGeneral = ref(false);
const serverProps = ref<Record<string, string>>({});
const savingProps = ref(false);

const mcVersions = ref<string[]>([]);
const loaderVersions = ref<string[]>([]);

const mcVersionOptions = computed(() => {
  const list = [...mcVersions.value];
  const cur = form.value.mcVersion;
  if (cur && !list.includes(cur)) list.unshift(cur);
  return list.map((v) => ({ label: v, value: v }));
});

const loaderVersionOptions = computed(() => {
  const list = [...loaderVersions.value];
  const cur = form.value.loaderVersion;
  if (cur && !list.includes(cur)) list.unshift(cur);
  return list.map((v) => ({ label: v, value: v }));
});

async function loadMinecraftVersions() {
  try {
    const data = await api<{ versions?: Array<{ id?: string } | string> }>('/api/versions/minecraft');
    if (data.versions?.length) {
      mcVersions.value = data.versions
        .map((v) => (typeof v === 'string' ? v : v.id || ''))
        .filter(Boolean);
    }
  } catch {
    /* keep current fallback */
  }
}

async function loadLoaderVersions() {
  if (!form.value.mcVersion || !form.value.loaderType || form.value.loaderType === 'vanilla') {
    loaderVersions.value = [];
    return;
  }
  try {
    const data = await api<{ versions?: string[]; recommended?: string }>(
      `/api/versions/loaders?mcVersion=${encodeURIComponent(form.value.mcVersion)}&loader=${encodeURIComponent(form.value.loaderType)}`
    );
    loaderVersions.value = data.versions || [];
    if (
      loaderVersions.value.length &&
      (!form.value.loaderVersion || !loaderVersions.value.includes(form.value.loaderVersion))
    ) {
      form.value.loaderVersion = data.recommended || loaderVersions.value[0];
    }
  } catch {
    loaderVersions.value = [];
  }
}

onMounted(() => {
  void loadMinecraftVersions();
});

const branding = ref<ServerBranding>({
  hasIcon: false,
  hasBanner: false,
  bannerIsAnimated: false,
  iconUrl: null,
  bannerUrl: null,
  loading: false,
});

const hostMaxRamGB = computed(() => {
  const bytes = props.systemStats.hostTotalMemoryBytes;
  if (!bytes || bytes <= 0) return 32;
  return Math.max(4, Math.floor(bytes / (1024 * 1024 * 1024)));
});

const loaderOptions = [
  { label: 'Fabric', value: 'fabric' },
  { label: 'NeoForge', value: 'neoforge' },
  { label: 'Forge', value: 'forge' },
  { label: 'Quilt', value: 'quilt' },
  { label: 'Paper / Spigot', value: 'paper' },
  { label: 'Vanilla', value: 'vanilla' },
];

const joinGateOptions = [
  { label: 'Universal (Any Client)', value: 'universal' },
  { label: 'Zircon Client Verified', value: 'zircon_only' },
];

const DEFAULT_SERVER_PROPERTIES: Record<string, string> = {
  motd: 'A Minecraft Server',
  difficulty: 'easy',
  gamemode: 'survival',
  pvp: 'true',
  'max-players': '20',
  'view-distance': '10',
  'online-mode': 'true',
  'enable-command-block': 'false',
};

const curatedKeys = Object.keys(DEFAULT_SERVER_PROPERTIES);

async function loadProperties() {
  if (!props.instance) return;
  try {
    const data = await api<{ properties?: Record<string, string> }>(
      `/api/instances/${props.instance.id}/server-properties`
    );
    const p = { ...(data.properties || {}) };
    for (const [k, v] of Object.entries(DEFAULT_SERVER_PROPERTIES)) {
      if (p[k] === undefined || p[k] === '') p[k] = v;
    }
    serverProps.value = p;
  } catch {
    serverProps.value = { ...DEFAULT_SERVER_PROPERTIES };
  }
}

async function loadBranding() {
  if (!props.instance) return;
  try {
    const data = await api<ServerBranding>(`/api/instances/${props.instance.id}/branding`);
    branding.value = {
      ...data,
      iconUrl: data.hasIcon ? `/api/instances/${props.instance.id}/branding/icon?t=${Date.now()}` : null,
      bannerUrl: data.hasBanner ? `/api/instances/${props.instance.id}/branding/banner?t=${Date.now()}` : null,
      loading: false,
    };
  } catch {
    /* ignore */
  }
}

async function saveGeneral() {
  if (!props.instance) return;
  savingGeneral.value = true;
  try {
    const mins = Number(form.value.idleShutdownMinutes);
    const payload = {
      ...form.value,
      idleShutdownMinutes: Number.isFinite(mins) && mins >= 1 ? Math.min(60, Math.round(mins)) : 5,
    };
    form.value.idleShutdownMinutes = payload.idleShutdownMinutes;
    await api(`/api/instances/${props.instance.id}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    });
    emit('refresh-instances');
    await showAlert('Instance settings saved!');
  } catch (e) {
    await showAlert(`Failed to save settings: ${e instanceof Error ? e.message : e}`);
  } finally {
    savingGeneral.value = false;
  }
}

async function saveProperties() {
  if (!props.instance) return;
  savingProps.value = true;
  try {
    await api(`/api/instances/${props.instance.id}/server-properties`, {
      method: 'POST',
      body: JSON.stringify({ properties: serverProps.value }),
    });
    await showAlert('server.properties saved — restart the server to apply changes.');
  } catch (e) {
    await showAlert(`Failed to save server.properties: ${e instanceof Error ? e.message : e}`);
  } finally {
    savingProps.value = false;
  }
}

async function uploadBranding(type: 'icon' | 'banner', files: FileList | null) {
  if (!props.instance || !files?.length) return;
  const formData = new FormData();
  formData.append('file', files[0]);
  branding.value.loading = true;
  try {
    const res = await fetch(`/api/instances/${props.instance.id}/branding/${type}`, {
      method: 'POST',
      headers: { Authorization: `Bearer ${getToken()}` },
      body: formData,
    });
    if (!res.ok) throw new Error(await res.text());
    await loadBranding();
  } catch (e) {
    await showAlert(`Upload failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    branding.value.loading = false;
  }
}

async function removeBranding(type: 'icon' | 'banner') {
  if (!props.instance) return;
  const ok = await showConfirm(`Remove custom server ${type}?`, 'Remove Branding', 'Remove');
  if (!ok) return;
  branding.value.loading = true;
  try {
    await api(`/api/instances/${props.instance.id}/branding/${type}`, { method: 'DELETE' });
    await loadBranding();
  } catch (e) {
    await showAlert(`Remove failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    branding.value.loading = false;
  }
}

const showAllProps = ref(false);
const extraPropKeys = computed(() =>
  Object.keys(serverProps.value)
    .filter((k) => !curatedKeys.includes(k))
    .sort()
);

const showDeleteModal = ref(false);
const deletePassword = ref('');
const deletingInstance = ref(false);

function openDeleteModal() {
  if (!props.instance) return;
  deletePassword.value = '';
  showDeleteModal.value = true;
}

async function confirmDeleteInstance() {
  if (!props.instance || !deletePassword.value) return;
  deletingInstance.value = true;
  try {
    await api(`/api/instances/${props.instance.id}`, {
      method: 'DELETE',
      body: JSON.stringify({ password: deletePassword.value }),
    });
    showDeleteModal.value = false;
    deletePassword.value = '';
    emit('instance-deleted');
    await showAlert('Server instance deleted.');
  } catch (e) {
    await showAlert(`Delete failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    deletingInstance.value = false;
  }
}

watch(
  () => props.instance?.id,
  (id) => {
    const inst = props.instance;
    if (!id || !inst) return;
    form.value = {
      name: inst.name || '',
      subdomain: inst.slug || inst.subdomain || '',
      mcVersion: inst.mcVersion || inst.minecraftVersion || '1.21.4',
      loaderType: inst.loaderType || inst.modLoader?.type || 'fabric',
      loaderVersion: inst.loaderVersion || inst.modLoader?.version || '',
      ramAuto: inst.ramAuto ?? true,
      ramGB: inst.ramGB ?? 4,
      extraJvmArgs: inst.extraJvmArgs || inst.javaArgs || '',
      idleShutdownEnabled: inst.idleShutdownEnabled ?? false,
      idleShutdownMinutes: inst.idleShutdownMinutes ?? 5,
      autoStart: inst.autoStart ?? false,
      joinGateMode: inst.joinGateMode || 'universal',
      publicAddress: inst.publicAddress || '',
    };
    void loadProperties();
    void loadBranding();
    void loadLoaderVersions();
  },
  { immediate: true }
);

watch(
  () => [form.value.mcVersion, form.value.loaderType],
  () => {
    void loadLoaderVersions();
  }
);
</script>

<template>
  <div v-if="!instance" class="z-card p-8 text-center text-slate-400">
    Select a server instance to configure its settings.
  </div>

  <!-- High-Density 2-Column Server Settings (Matches screenshot density; Appearance is isolated in App Settings) -->
  <div v-else class="z-view-stage grid grid-cols-1 lg:grid-cols-2 gap-4 items-start">
    <!-- LEFT: Instance Settings & Version Management -->
    <ZCard class="z-piece-left p-5 flex flex-col gap-4">
      <h2 class="text-sm font-extrabold text-white">Instance Settings & Version Management</h2>

      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Server Name</label>
          <ZInput v-model="form.name" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Path Slug (optional — leave blank for raw domain)</label>
          <ZInput v-model="form.subdomain" placeholder="Leave blank for raw domain" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Minecraft Version</label>
          <ZSelect v-model="form.mcVersion" :options="mcVersionOptions" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Mod Loader</label>
          <ZSelect v-model="form.loaderType" :options="loaderOptions" />
        </div>
        <div v-if="form.loaderType !== 'vanilla'" class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Mod Loader Version</label>
          <ZSelect v-model="form.loaderVersion" :options="loaderVersionOptions" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Join Gate Mode</label>
          <ZSelect v-model="form.joinGateMode" :options="joinGateOptions" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Public Address / Domain</label>
          <ZInput v-model="form.publicAddress" placeholder="mc.example.com" />
        </div>
      </div>

      <div class="rounded-xl border border-white/10 bg-black/25 px-3 py-2 text-[11px] text-slate-300 flex flex-col gap-1">
        <div>
          Connection URL:
          <span class="font-mono text-[var(--color-accent-bright)] font-semibold">
            {{ resolveInstanceConnectionUrl(form.publicAddress, form.subdomain, systemStats.wanIp, systemStats.publicPort) }}
          </span>
        </div>
        <div v-if="form.publicAddress.trim()" class="text-amber-300/90">
          Note: Custom domains must be registered and have their DNS (A/AAAA record) pointed to this server's IP address.
        </div>
      </div>

      <ZWell class="p-3.5 flex flex-col gap-2.5">
        <div class="flex items-center justify-between text-xs">
          <span class="font-bold text-white">Memory (RAM)</span>
          <label class="inline-flex items-center gap-2 text-slate-300 cursor-pointer">
            <input v-model="form.ramAuto" type="checkbox" class="accent-[var(--color-accent)]" />
            Auto RAM
          </label>
        </div>
        <ZSlider
          v-if="!form.ramAuto"
          v-model="form.ramGB"
          :min="2"
          :max="hostMaxRamGB"
          :step="1"
          :format-value="(v: number) => `${v} GB`"
        />
      </ZWell>

      <div class="flex flex-wrap items-center gap-4 text-xs text-slate-300">
        <label class="inline-flex items-center gap-2 cursor-pointer">
          <input v-model="form.autoStart" type="checkbox" class="accent-[var(--color-accent)]" />
          Auto-start on boot
        </label>
        <label class="inline-flex items-center gap-2 cursor-pointer">
          <input v-model="form.idleShutdownEnabled" type="checkbox" class="accent-[var(--color-accent)]" />
          Idle sleep after
        </label>
        <ZInput
          v-if="form.idleShutdownEnabled"
          v-model.number="form.idleShutdownMinutes"
          type="number"
          min="1"
          max="60"
          class="w-20"
        />
        <span v-if="form.idleShutdownEnabled">min</span>
      </div>

      <div class="flex flex-col gap-1">
        <label class="text-xs font-semibold text-slate-300">Extra JVM Flags</label>
        <ZInput v-model="form.extraJvmArgs" class="font-mono text-xs" placeholder="-XX:+UseG1GC" />
      </div>

      <div class="flex items-center justify-between pt-3 border-t border-white/10">
        <ZButton variant="danger" size="sm" @click="openDeleteModal">Delete Instance</ZButton>
        <ZButton variant="primary" :loading="savingGeneral" class="z-btn-accent" @click="saveGeneral">
          Save Instance
        </ZButton>
      </div>
    </ZCard>

    <!-- RIGHT: Branding & Server Properties -->
    <div class="z-piece-right flex flex-col gap-4">
      <ZCard class="p-5 flex flex-col gap-3.5">
        <h3 class="text-sm font-extrabold text-white">Server Branding & Personalization</h3>

        <ZWell class="p-3.5 flex items-center justify-between gap-3">
          <div class="flex items-center gap-3">
            <img v-if="branding.iconUrl" :src="branding.iconUrl" alt="Icon" class="w-12 h-12 rounded-xl object-cover" />
            <div v-else class="w-12 h-12 rounded-xl bg-white/5 border border-white/10 flex items-center justify-center text-xs text-slate-500">
              64×64
            </div>
            <div>
              <div class="text-xs font-bold text-white">Server Icon</div>
              <div class="text-[11px] text-slate-400">Mirrors to server-icon.png</div>
            </div>
          </div>
          <div class="flex items-center gap-2">
            <label class="cursor-pointer">
              <input type="file" accept="image/*" class="hidden" @change="uploadBranding('icon', ($event.target as HTMLInputElement).files)" />
              <span class="inline-flex items-center px-3 py-1.5 rounded-lg text-xs font-bold bg-[var(--color-accent-focus)] text-[var(--color-accent-bright)] border border-[var(--color-accent-border)]">
                Change
              </span>
            </label>
            <button v-if="branding.hasIcon" type="button" class="text-xs text-rose-400 hover:underline" @click="removeBranding('icon')">
              Remove
            </button>
          </div>
        </ZWell>

        <ZWell class="p-3.5 flex flex-col gap-2.5">
          <div class="flex items-center justify-between">
            <span class="text-xs font-bold text-white">Server Hero Banner</span>
            <div class="flex items-center gap-2">
              <label class="cursor-pointer">
                <input type="file" accept="image/*" class="hidden" @change="uploadBranding('banner', ($event.target as HTMLInputElement).files)" />
                <span class="inline-flex items-center px-3 py-1 rounded-lg text-xs font-bold bg-[var(--color-accent-focus)] text-[var(--color-accent-bright)] border border-[var(--color-accent-border)]">
                  Change Banner
                </span>
              </label>
              <button v-if="branding.hasBanner" type="button" class="text-xs text-rose-400 hover:underline" @click="removeBranding('banner')">
                Remove
              </button>
            </div>
          </div>
          <img v-if="branding.bannerUrl" :src="branding.bannerUrl" alt="Banner" class="w-full h-20 rounded-lg object-cover" />
          <div v-else class="h-14 rounded-lg bg-white/5 flex items-center justify-center text-xs text-slate-500">
            No custom banner uploaded
          </div>
        </ZWell>
      </ZCard>

      <ZCard class="p-5 flex flex-col gap-3">
        <div class="flex items-center justify-between">
          <div>
            <h3 class="text-sm font-extrabold text-white">Server Properties</h3>
            <p class="text-[11px] text-slate-400">Restart server to apply changes</p>
          </div>
          <ZButton variant="primary" size="sm" :loading="savingProps" class="z-btn-accent" @click="saveProperties">
            Save Properties
          </ZButton>
        </div>
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
          <div v-for="key in curatedKeys" :key="key" class="flex flex-col gap-1">
            <label class="text-[11px] font-mono text-slate-400">{{ key }}</label>
            <ZInput v-model="serverProps[key]" class="font-mono text-xs" />
          </div>
        </div>

        <div v-if="extraPropKeys.length" class="pt-2 border-t border-white/10">
          <button
            type="button"
            class="w-full flex items-center justify-between text-xs font-bold text-slate-300 hover:text-white py-1 cursor-pointer"
            @click="showAllProps = !showAllProps"
          >
            <span>All server.properties ({{ extraPropKeys.length }} additional keys)</span>
            <span class="text-[var(--color-accent)] font-mono">{{ showAllProps ? '▲ Hide' : '▼ Expand' }}</span>
          </button>
          <div v-if="showAllProps" class="grid grid-cols-1 sm:grid-cols-2 gap-2.5 mt-2.5 max-h-72 overflow-y-auto pr-1">
            <div v-for="key in extraPropKeys" :key="key" class="flex flex-col gap-1">
              <label class="text-[11px] font-mono text-slate-400">{{ key }}</label>
              <ZInput v-model="serverProps[key]" class="font-mono text-xs" />
            </div>
          </div>
        </div>
      </ZCard>
    </div>

    <ZModal :open="showDeleteModal" title="Confirm Instance Deletion" max-width="max-w-md" @close="showDeleteModal = false">
      <form class="flex flex-col gap-4" @submit.prevent="confirmDeleteInstance">
        <p class="text-xs text-slate-300">
          Enter your admin password to permanently delete
          <strong class="text-white">{{ instance.name }}</strong>
          and all of its world, mod, and config files. This cannot be undone.
        </p>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Admin Password</label>
          <ZInput v-model="deletePassword" type="password" placeholder="Enter admin password" required />
        </div>
        <div class="flex justify-end gap-2 pt-2 border-t border-white/10">
          <ZButton variant="ghost" size="sm" @click="showDeleteModal = false">Cancel</ZButton>
          <ZButton type="submit" variant="danger" size="sm" :loading="deletingInstance">
            Delete Forever
          </ZButton>
        </div>
      </form>
    </ZModal>
  </div>
</template>

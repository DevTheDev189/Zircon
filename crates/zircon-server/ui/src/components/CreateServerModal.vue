<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { ZButton, ZInput, ZModal, ZSelect, ZSlider, ZWell } from '@zircon/ui';
import type { ServerInstance } from '../types';
import { getToken, useApi } from '../composables/useApi';
import { showAlert } from '../composables/useAlerts';

const props = defineProps<{
  open: boolean;
  instances: ServerInstance[];
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'created', instanceId?: string): void;
}>();

const { api } = useApi();

const activeTab = ref<'scratch' | 'import' | 'clone'>('scratch');
const creating = ref(false);

const mcVersions = ref<string[]>(['1.21.4', '1.21.1', '1.20.4', '1.20.1', '1.19.2']);
const loaderVersions = ref<string[]>([]);

const scratchForm = ref({
  name: '',
  subdomain: '',
  mcVersion: '1.21.4',
  loaderType: 'fabric',
  loaderVersion: '',
  ramAuto: true,
  ramGB: 4,
  autoStart: false,
});

const cloneForm = ref({
  sourceInstanceId: '',
  name: '',
  copyWorld: true,
  copyMods: true,
});

const importFile = ref<File | null>(null);
const importProgress = ref(0);
const importUploading = ref(false);

const loaderOptions = [
  { label: 'Fabric', value: 'fabric' },
  { label: 'NeoForge', value: 'neoforge' },
  { label: 'Forge', value: 'forge' },
  { label: 'Quilt', value: 'quilt' },
  { label: 'Paper', value: 'paper' },
  { label: 'Vanilla', value: 'vanilla' },
];

const mcVersionOptions = computed(() => mcVersions.value.map((v) => ({ label: v, value: v })));
const cloneSourceOptions = computed(() =>
  props.instances.map((i) => ({ label: `${i.name} (${i.mcVersion})`, value: i.id }))
);

async function loadVersions() {
  try {
    const data = await api<{ versions?: Array<{ id?: string } | string> }>('/api/versions/minecraft');
    if (data.versions?.length) {
      mcVersions.value = data.versions.map((v) => (typeof v === 'string' ? v : v.id || '')).filter(Boolean).slice(0, 30);
    }
  } catch {
    /* keep defaults */
  }
}

async function loadLoaders() {
  try {
    const data = await api<{ versions?: string[] }>(
      `/api/versions/loaders?mcVersion=${encodeURIComponent(scratchForm.value.mcVersion)}&loader=${encodeURIComponent(scratchForm.value.loaderType)}`
    );
    loaderVersions.value = data.versions || [];
    if (loaderVersions.value.length && !scratchForm.value.loaderVersion) {
      scratchForm.value.loaderVersion = loaderVersions.value[0];
    }
  } catch {
    loaderVersions.value = [];
  }
}

async function createFromScratch() {
  if (!scratchForm.value.name.trim()) {
    await showAlert('Please enter a server name.');
    return;
  }
  creating.value = true;
  try {
    const res = await api<{ id?: string }>('/api/instances', {
      method: 'POST',
      body: JSON.stringify(scratchForm.value),
    });
    emit('created', res.id);
    emit('close');
  } catch (e) {
    await showAlert(`Create failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    creating.value = false;
  }
}

async function cloneServer() {
  if (!cloneForm.value.sourceInstanceId || !cloneForm.value.name.trim()) {
    await showAlert('Select a source server and enter a name.');
    return;
  }
  creating.value = true;
  try {
    const res = await api<{ id?: string }>(`/api/instances/${cloneForm.value.sourceInstanceId}/clone`, {
      method: 'POST',
      body: JSON.stringify({
        name: cloneForm.value.name.trim(),
        copyWorld: cloneForm.value.copyWorld,
        copyMods: cloneForm.value.copyMods,
      }),
    });
    emit('created', res.id);
    emit('close');
  } catch (e) {
    await showAlert(`Clone failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    creating.value = false;
  }
}

async function uploadImport() {
  if (!importFile.value) return;
  importUploading.value = true;
  importProgress.value = 10;
  try {
    const form = new FormData();
    form.append('file', importFile.value);
    const res = await fetch('/api/instances/import/analyze', {
      method: 'POST',
      headers: { Authorization: `Bearer ${getToken()}` },
      body: form,
    });
    if (!res.ok) throw new Error(await res.text());
    const report = await res.json();
    importProgress.value = 70;
    const commitRes = await api<{ id?: string }>('/api/instances/import/commit', {
      method: 'POST',
      body: JSON.stringify({
        importId: report.importId,
        name: importFile.value.name.replace(/\.(zip|mrpack)$/i, ''),
      }),
    });
    importProgress.value = 100;
    emit('created', commitRes.id);
    emit('close');
  } catch (e) {
    await showAlert(`Import failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    importUploading.value = false;
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      void loadVersions();
      void loadLoaders();
      if (props.instances.length && !cloneForm.value.sourceInstanceId) {
        cloneForm.value.sourceInstanceId = props.instances[0].id;
      }
    }
  }
);
</script>

<template>
  <ZModal :open="open" title="Create or Import Server" max-width="max-w-xl" @close="emit('close')">
    <div class="flex flex-col gap-4">
      <div class="z-segmented-track inline-flex p-1 rounded-xl self-start">
        <button
          v-for="tab in [
            { id: 'scratch', label: 'New Server' },
            { id: 'import', label: 'Import (.zip)' },
            { id: 'clone', label: 'Clone Existing' },
          ]"
          :key="tab.id"
          type="button"
          class="px-3.5 py-1.5 rounded-lg text-xs font-bold transition-all"
          :class="activeTab === tab.id ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
          @click="activeTab = tab.id as typeof activeTab"
        >
          {{ tab.label }}
        </button>
      </div>

      <!-- NEW SERVER -->
      <form v-if="activeTab === 'scratch'" class="flex flex-col gap-3.5" @submit.prevent="createFromScratch">
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div class="flex flex-col gap-1">
            <label class="text-xs font-semibold text-slate-300">Server Name</label>
            <ZInput v-model="scratchForm.name" placeholder="Survival SMP" required />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-xs font-semibold text-slate-300">Invite Slug</label>
            <ZInput v-model="scratchForm.subdomain" placeholder="survival" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-xs font-semibold text-slate-300">Minecraft Version</label>
            <ZSelect v-model="scratchForm.mcVersion" :options="mcVersionOptions" @update:model-value="loadLoaders" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-xs font-semibold text-slate-300">Mod Loader</label>
            <ZSelect v-model="scratchForm.loaderType" :options="loaderOptions" @update:model-value="loadLoaders" />
          </div>
        </div>

        <ZWell class="p-3.5 flex flex-col gap-2">
          <div class="flex items-center justify-between text-xs">
            <span class="font-semibold text-white">Memory Allocation</span>
            <label class="inline-flex items-center gap-2 text-slate-300 cursor-pointer">
              <input v-model="scratchForm.ramAuto" type="checkbox" class="accent-[var(--color-accent)]" />
              Auto RAM
            </label>
          </div>
          <ZSlider
            v-if="!scratchForm.ramAuto"
            v-model="scratchForm.ramGB"
            :min="2"
            :max="32"
            :step="1"
            :format-value="(v: number) => `${v} GB`"
          />
        </ZWell>

        <div class="flex justify-end gap-2 pt-2">
          <ZButton variant="ghost" @click="emit('close')">Cancel</ZButton>
          <ZButton type="submit" variant="primary" :loading="creating" class="z-btn-accent">Create Server</ZButton>
        </div>
      </form>

      <!-- IMPORT ZIP -->
      <div v-else-if="activeTab === 'import'" class="flex flex-col gap-4">
        <label class="zircon-drop-zone p-6 text-center cursor-pointer flex flex-col items-center gap-2">
          <input
            type="file"
            accept=".zip,.mrpack"
            class="hidden"
            @change="importFile = ($event.target as HTMLInputElement).files?.[0] || null"
          />
          <span class="text-sm font-bold text-white">
            {{ importFile ? importFile.name : 'Choose a server .zip or .mrpack archive' }}
          </span>
          <span class="text-xs text-slate-400">Zircon will auto-detect loader, mods, and world folders</span>
        </label>
        <div v-if="importUploading" class="h-2 rounded-full bg-white/10 overflow-hidden">
          <div class="zircon-progress-bar h-full transition-all" :style="{ width: `${importProgress}%` }" />
        </div>
        <div class="flex justify-end gap-2">
          <ZButton variant="ghost" @click="emit('close')">Cancel</ZButton>
          <ZButton
            variant="primary"
            :disabled="!importFile"
            :loading="importUploading"
            class="z-btn-accent"
            @click="uploadImport"
          >
            Import Archive
          </ZButton>
        </div>
      </div>

      <!-- CLONE -->
      <form v-else class="flex flex-col gap-3.5" @submit.prevent="cloneServer">
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Source Instance</label>
          <ZSelect v-model="cloneForm.sourceInstanceId" :options="cloneSourceOptions" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">New Server Name</label>
          <ZInput v-model="cloneForm.name" placeholder="Survival Clone" required />
        </div>
        <div class="flex items-center gap-4 text-xs text-slate-300">
          <label class="inline-flex items-center gap-2 cursor-pointer">
            <input v-model="cloneForm.copyWorld" type="checkbox" class="accent-[var(--color-accent)]" />
            Copy World
          </label>
          <label class="inline-flex items-center gap-2 cursor-pointer">
            <input v-model="cloneForm.copyMods" type="checkbox" class="accent-[var(--color-accent)]" />
            Copy Mods & Configs
          </label>
        </div>
        <div class="flex justify-end gap-2 pt-2">
          <ZButton variant="ghost" @click="emit('close')">Cancel</ZButton>
          <ZButton type="submit" variant="primary" :loading="creating" class="z-btn-accent">Clone Server</ZButton>
        </div>
      </form>
    </div>
  </ZModal>
</template>

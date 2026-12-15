<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import {
  ACCENT_PRESETS,
  SURFACE_PRESETS,
  ZBadge,
  ZButton,
  ZInput,
  ZModal,
  ZSelect,
  ZSlider,
  ZWell,
  useTheme,
  type BackgroundEngine,
  type SurfacePresetId,
} from '@zircon/ui';
import { useApi } from '../composables/useApi';
import { useI18n } from '../composables/useI18n';
import { showAlert, showConfirm } from '../composables/useAlerts';

const props = defineProps<{
  open: boolean;
  initialTab?: 'account' | 'appearance' | 'system' | 'zirky';
  focusSection?: 'provider' | 'disable' | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'zirky-updated'): void;
}>();

const { currentUser, api, setToken } = useApi();
const { themeConfig } = useTheme();
const { currentLocale, SUPPORTED_LOCALES, setLocale } = useI18n();

const activeTab = ref<'account' | 'appearance' | 'system' | 'zirky'>('account');

// Zirky AI settings (persisted locally for Server Manager)
const zirkyEnabled = ref(true);
const zirkyProvider = ref('openrouter');
const zirkyApiKey = ref('');
const zirkyModel = ref('');
const zirkyBaseUrl = ref('');
const zirkySaveMsg = ref('');
const zirkyModels = ref<Array<{ id: string; name: string }>>([]);
const zirkyModelsLoading = ref(false);
const zirkyModelsNote = ref('');

const SERVER_FALLBACK_MODELS: Record<string, Array<{ id: string; name: string }>> = {
  openrouter: [{ id: 'openrouter/auto', name: 'OpenRouter Auto (Best Available)' }],
  openai: [
    { id: 'gpt-4o-mini', name: 'gpt-4o-mini' },
    { id: 'gpt-4o', name: 'gpt-4o' },
    { id: 'o4-mini', name: 'o4-mini' },
  ],
  lmstudio: [{ id: 'local-model', name: 'Loaded LM Studio Model' }],
  ollama: [{ id: 'llama3.2', name: 'llama3.2' }],
};

const zirkyModelOptions = computed(() => {
  const list = zirkyModels.value.length
    ? zirkyModels.value
    : SERVER_FALLBACK_MODELS[zirkyProvider.value] || [];
  const opts = [{ label: 'Provider Default', value: '' }, ...list.map((m) => ({ label: m.name, value: m.id }))];
  if (zirkyModel.value && !opts.some((o) => o.value === zirkyModel.value)) {
    opts.push({ label: zirkyModel.value, value: zirkyModel.value });
  }
  return opts;
});

async function fetchServerZirkyModels() {
  zirkyModelsLoading.value = true;
  zirkyModelsNote.value = '';
  try {
    const res = await api<{ models?: Array<{ id: string; name: string }> }>('/api/ai/models', {
      method: 'POST',
      body: JSON.stringify({
        provider: zirkyProvider.value,
        apiKey: zirkyApiKey.value || null,
        baseUrl: zirkyBaseUrl.value || null,
      }),
    });
    zirkyModels.value = res.models || [];
  } catch (e) {
    zirkyModels.value = [];
    zirkyModelsNote.value = e instanceof Error ? e.message : String(e);
  } finally {
    zirkyModelsLoading.value = false;
  }
}

function loadZirkyPrefs() {
  try {
    const raw = localStorage.getItem('zircon.zirkySettings');
    if (!raw) return;
    const parsed = JSON.parse(raw) as {
      enabled?: boolean;
      provider?: string;
      apiKey?: string;
      model?: string;
      baseUrl?: string;
    };
    zirkyEnabled.value = parsed.enabled !== false;
    zirkyProvider.value = parsed.provider || 'openai';
    zirkyApiKey.value = parsed.apiKey || '';
    zirkyModel.value = parsed.model || '';
    zirkyBaseUrl.value = parsed.baseUrl || '';
  } catch {
    /* ignore */
  }
}

function saveZirkyPrefs() {
  try {
    localStorage.setItem(
      'zircon.zirkySettings',
      JSON.stringify({
        enabled: zirkyEnabled.value,
        provider: zirkyProvider.value,
        apiKey: zirkyApiKey.value.trim(),
        model: zirkyModel.value.trim(),
        baseUrl: zirkyBaseUrl.value.trim(),
      })
    );
    zirkySaveMsg.value = zirkyEnabled.value
      ? 'Zirky AI settings saved.'
      : 'Zirky AI disabled — floating button hidden.';
    emit('zirky-updated');
  } catch {
    /* ignore */
  }
}

// Account form
const username = ref('');
const currentPassword = ref('');
const newPassword = ref('');
const savingProfile = ref(false);
const avatarUrl = ref<string>(
  typeof localStorage !== 'undefined' ? localStorage.getItem('zircon.adminAvatar') || '' : ''
);

function handleAvatarUpload(files: FileList | null) {
  const file = files?.[0];
  if (!file) return;
  const reader = new FileReader();
  reader.onload = () => {
    const dataUrl = String(reader.result || '');
    avatarUrl.value = dataUrl;
    try {
      localStorage.setItem('zircon.adminAvatar', dataUrl);
    } catch {
      /* ignore */
    }
  };
  reader.readAsDataURL(file);
}

function removeAvatar() {
  avatarUrl.value = '';
  try {
    localStorage.removeItem('zircon.adminAvatar');
  } catch {
    /* ignore */
  }
}

// System / Daemon state
const autostartEnabled = ref(false);
const autostartSupported = ref(true);
const autostartLoading = ref(false);
const updateChecking = ref(false);
const updateApplying = ref(false);
const updateAvailable = ref(false);
const currentVersion = ref('0.9.7');
const updateManifest = ref<{ version?: string } | null>(null);

const engineOptions: Array<{ label: string; value: BackgroundEngine }> = [
  { label: 'Cyber Orbs', value: 'orbs' },
  { label: 'Fluid Waves', value: 'waves' },
  { label: 'Geometric Shapes', value: 'shapes' },
  { label: 'Voxel Wave', value: 'voxel-wave' },
  { label: 'Static Minimal', value: 'static' },
];

const localeOptions = SUPPORTED_LOCALES.map((l) => ({ label: l.name, value: l.code }));

watch(
  () => props.open,
  (isOpen) => {
      if (isOpen) {
        activeTab.value = props.initialTab || 'account';
        username.value = currentUser.value.username;
        currentPassword.value = '';
        newPassword.value = '';
        zirkySaveMsg.value = '';
        loadZirkyPrefs();
        void fetchServerZirkyModels();
        void loadSystemInfo();
      }
  }
);

async function loadSystemInfo() {
  try {
    const as = await api<{ enabled?: boolean; supported?: boolean }>('/api/system/autostart');
    autostartEnabled.value = Boolean(as.enabled);
    autostartSupported.value = as.supported !== false;
  } catch {
    autostartSupported.value = false;
  }
  await checkUpdate();
}

async function toggleAutostart() {
  autostartLoading.value = true;
  try {
    const next = !autostartEnabled.value;
    await api('/api/system/autostart', { method: 'POST', body: JSON.stringify({ enabled: next }) });
    autostartEnabled.value = next;
  } catch (e) {
    await showAlert(`Failed to update autostart: ${e instanceof Error ? e.message : e}`);
  } finally {
    autostartLoading.value = false;
  }
}

async function checkUpdate() {
  updateChecking.value = true;
  try {
    const data = await api<{
      currentVersion?: string;
      updateAvailable?: boolean;
      manifest?: { version?: string };
    }>('/api/system/update/check');
    if (data.currentVersion) currentVersion.value = data.currentVersion;
    updateAvailable.value = Boolean(data.updateAvailable && data.manifest);
    updateManifest.value = data.manifest ?? null;
  } catch {
    /* ignore */
  } finally {
    updateChecking.value = false;
  }
}

async function applyUpdate() {
  const ok = await showConfirm(
    'Applying this update will stop all running Minecraft server instances, update the Zircon Server executable, and restart the daemon. Proceed?',
    'Apply Server Update',
    'Update & Restart'
  );
  if (!ok) return;
  updateApplying.value = true;
  try {
    const res = await api<{ message?: string }>('/api/system/update/apply', { method: 'POST' });
    await showAlert(res.message || 'Server updated. Restarting daemon...');
    setTimeout(() => window.location.reload(), 4000);
  } catch (e) {
    updateApplying.value = false;
    await showAlert(`Update failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function saveProfile() {
  savingProfile.value = true;
  try {
    const data = await api<{ token?: string }>('/api/auth/profile', {
      method: 'POST',
      body: JSON.stringify({
        currentUsername: currentUser.value.username,
        newUsername: username.value.trim(),
        currentPassword: currentPassword.value,
        newPassword: newPassword.value,
      }),
    });
    currentUser.value.username = username.value.trim();
    if (data.token) setToken(data.token);
    currentPassword.value = '';
    newPassword.value = '';
    await showAlert('Profile updated successfully!');
  } catch (e) {
    await showAlert(`Update failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    savingProfile.value = false;
  }
}

onMounted(() => {
  if (props.open) void loadSystemInfo();
});
</script>

<template>
  <ZModal :open="open" title="App Settings" max-width="max-w-2xl" @close="emit('close')">
    <div class="flex flex-col gap-5">
      <div class="z-segmented-track inline-flex flex-wrap p-1 rounded-xl self-start">
        <button
          v-for="tab in [
            { id: 'account', label: 'User Profile' },
            { id: 'appearance', label: 'Appearance & Language' },
            { id: 'zirky', label: 'Zirky AI' },
            { id: 'system', label: 'Daemon & Updates' },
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

      <!-- ACCOUNT / USER PROFILE -->
      <form v-if="activeTab === 'account'" class="flex flex-col gap-3.5" @submit.prevent="saveProfile">
        <ZWell class="p-3.5 flex items-center justify-between gap-3">
          <div class="flex items-center gap-3">
            <img v-if="avatarUrl" :src="avatarUrl" alt="Avatar" class="w-12 h-12 rounded-xl object-cover border border-[var(--color-accent-border)]" />
            <div v-else class="w-12 h-12 rounded-xl bg-[var(--color-accent-focus)] border border-[var(--color-accent-border)] flex items-center justify-center text-sm font-bold text-[var(--color-accent)] uppercase">
              {{ (username || currentUser.username).slice(0, 2) }}
            </div>
            <div>
              <div class="text-xs font-bold text-white">User Profile Icon</div>
              <div class="text-[11px] text-slate-400">Upload a custom image avatar</div>
            </div>
          </div>
          <div class="flex items-center gap-2">
            <label class="cursor-pointer">
              <input type="file" accept="image/*" class="hidden" @change="handleAvatarUpload(($event.target as HTMLInputElement).files)" />
              <span class="inline-flex items-center px-3 py-1.5 rounded-lg text-xs font-bold bg-[var(--color-accent-focus)] text-[var(--color-accent-bright)] border border-[var(--color-accent-border)]">
                Upload Image
              </span>
            </label>
            <button v-if="avatarUrl" type="button" class="text-xs text-rose-400 hover:underline" @click="removeAvatar">
              Remove
            </button>
          </div>
        </ZWell>

        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Admin Username</label>
          <ZInput v-model="username" required />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">Current Password</label>
          <ZInput v-model="currentPassword" type="password" required />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-xs font-semibold text-slate-300">New Password (optional)</label>
          <ZInput v-model="newPassword" type="password" placeholder="Leave blank to keep current" />
        </div>
        <div class="flex justify-end pt-2">
          <ZButton type="submit" variant="primary" :loading="savingProfile" class="z-btn-accent">
            Save Account
          </ZButton>
        </div>
      </form>

      <!-- APPEARANCE -->
      <div v-else-if="activeTab === 'appearance'" class="flex flex-col gap-4">
        <div>
          <label class="text-xs font-semibold text-slate-300">Accent Color</label>
          <div class="flex flex-wrap gap-2 mt-2">
            <button
              v-for="preset in ACCENT_PRESETS"
              :key="preset.id"
              type="button"
              class="px-3 py-1.5 rounded-xl text-xs font-semibold border transition-all flex items-center gap-2"
              :class="
                themeConfig.accentId === preset.id
                  ? 'border-[var(--color-accent)] bg-white/10 text-white'
                  : 'border-white/10 bg-white/5 text-slate-400 hover:text-white'
              "
              @click="themeConfig.accentId = preset.id"
            >
              <span class="w-3 h-3 rounded-full" :style="{ backgroundColor: preset.hex }" />
              {{ preset.name }}
            </button>
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
          <div class="flex flex-col gap-1.5">
            <label class="text-xs font-semibold text-slate-300">Surface Palette</label>
            <ZSelect
              :model-value="themeConfig.surfaceId"
              :options="SURFACE_PRESETS.map((s) => ({ label: s.name, value: s.id }))"
              @update:model-value="themeConfig.surfaceId = ($event as SurfacePresetId)"
            />
          </div>
          <div class="flex flex-col gap-1.5">
            <label class="text-xs font-semibold text-slate-300">Ambient Background</label>
            <ZSelect
              :model-value="themeConfig.backgroundEngine"
              :options="engineOptions"
              @update:model-value="themeConfig.backgroundEngine = ($event as BackgroundEngine)"
            />
          </div>
          <div class="flex flex-col gap-1.5">
            <label class="text-xs font-semibold text-slate-300">Language</label>
            <ZSelect
              :model-value="currentLocale"
              :options="localeOptions"
              @update:model-value="setLocale(String($event))"
            />
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-1">
          <ZSlider
            :model-value="themeConfig.glassTint"
            :min="0"
            :max="0.3"
            :step="0.02"
            label="Glass Specular Tint"
            :format-value="(v: number) => `${Math.round(v * 100)}%`"
            @update:model-value="themeConfig.glassTint = $event"
          />
          <ZSlider
            :model-value="themeConfig.glassBlur"
            :min="6"
            :max="32"
            :step="2"
            label="Glass Backdrop Blur"
            :format-value="(v: number) => `${v}px`"
            @update:model-value="themeConfig.glassBlur = $event"
          />
        </div>
      </div>

      <!-- ZIRKY AI -->
      <div v-else-if="activeTab === 'zirky'" class="flex flex-col gap-3.5">
        <ZWell
          class="p-4 flex items-center justify-between gap-4 transition-all"
          :class="focusSection === 'disable' ? 'ring-2 ring-[var(--color-accent)] shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
        >
          <div>
            <h4 class="text-sm font-bold text-white">Enable Zirky AI</h4>
            <p class="text-xs text-slate-400 mt-0.5">
              Turn off to completely disable AI features and hide the floating Zirky button.
            </p>
          </div>
          <ZButton
            :variant="zirkyEnabled ? 'primary' : 'ghost'"
            size="sm"
            :class="zirkyEnabled ? 'z-btn-accent' : ''"
            @click="zirkyEnabled = !zirkyEnabled; saveZirkyPrefs()"
          >
            {{ zirkyEnabled ? 'Enabled' : 'Disabled' }}
          </ZButton>
        </ZWell>

        <ZWell
          class="p-4 flex flex-col gap-3 transition-all"
          :class="focusSection === 'provider' ? 'ring-2 ring-[var(--color-accent)] shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
        >
          <div>
            <h4 class="text-sm font-bold text-white">AI Provider Configuration</h4>
            <p class="text-xs text-slate-400 mt-0.5">
              Choose a provider and paste an API key, or use local LM Studio / Ollama with no key. For Sign in with ChatGPT SSO, configure it in Zircon Launcher.
            </p>
          </div>

          <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
            <div class="flex flex-col gap-1">
              <label class="text-xs font-semibold text-slate-300">Provider</label>
              <ZSelect
                v-model="zirkyProvider"
                :options="[
                  { label: 'OpenRouter (Live Catalog)', value: 'openrouter' },
                  { label: 'OpenAI', value: 'openai' },
                  { label: 'LM Studio (Local · Advanced)', value: 'lmstudio' },
                  { label: 'Ollama (Local · Advanced)', value: 'ollama' },
                ]"
                @update:model-value="zirkyModel = ''; fetchServerZirkyModels()"
              />
            </div>
            <div class="flex flex-col gap-1">
              <div class="flex items-center justify-between">
                <label class="text-xs font-semibold text-slate-300">Model</label>
                <button
                  type="button"
                  class="text-[11px] text-[var(--color-accent)] hover:underline cursor-pointer"
                  :disabled="zirkyModelsLoading"
                  @click="fetchServerZirkyModels"
                >
                  {{ zirkyModelsLoading ? 'Loading…' : 'Refresh' }}
                </button>
              </div>
              <ZSelect v-model="zirkyModel" :options="zirkyModelOptions" />
            </div>
          </div>
          <p v-if="zirkyModelsNote" class="text-[11px] text-amber-300">{{ zirkyModelsNote }}</p>

          <div v-if="zirkyProvider !== 'ollama' && zirkyProvider !== 'lmstudio'" class="flex flex-col gap-1">
            <label class="text-xs font-semibold text-slate-300">API Key</label>
            <ZInput v-model="zirkyApiKey" type="password" placeholder="sk-or-... / sk-..." class="font-mono text-xs" />
          </div>

          <div class="flex flex-col gap-1">
            <label class="text-xs font-semibold text-slate-300">Custom Base URL (optional)</label>
            <ZInput v-model="zirkyBaseUrl" placeholder="https://api.openai.com/v1" class="font-mono text-xs" />
          </div>

          <div class="flex items-center justify-between pt-1">
            <span class="text-xs text-[var(--color-accent-bright)]">{{ zirkySaveMsg }}</span>
            <ZButton variant="primary" size="sm" class="z-btn-accent" @click="saveZirkyPrefs">
              Save Zirky Settings
            </ZButton>
          </div>
        </ZWell>
      </div>

      <!-- SYSTEM / DAEMON -->
      <div v-else class="flex flex-col gap-3">
        <ZWell class="p-4 flex items-center justify-between gap-4">
          <div>
            <h4 class="text-sm font-bold text-white">Host Autostart</h4>
            <p class="text-xs text-slate-400 mt-0.5">
              {{ autostartSupported ? 'Launch Zircon Server daemon automatically on boot' : 'Not supported in this host environment' }}
            </p>
          </div>
          <ZButton
            v-if="autostartSupported"
            :variant="autostartEnabled ? 'primary' : 'ghost'"
            size="sm"
            :loading="autostartLoading"
            @click="toggleAutostart"
          >
            {{ autostartEnabled ? 'Enabled' : 'Disabled' }}
          </ZButton>
        </ZWell>

        <ZWell class="p-4 flex items-center justify-between gap-4">
          <div>
            <div class="flex items-center gap-2">
              <h4 class="text-sm font-bold text-white">Zircon Server Daemon</h4>
              <ZBadge tone="neutral">v{{ currentVersion }}</ZBadge>
            </div>
            <p class="text-xs text-slate-400 mt-0.5">
              {{ updateAvailable ? `Update available: v${updateManifest?.version}` : 'Running latest checked release' }}
            </p>
          </div>
          <div class="flex items-center gap-2">
            <ZButton variant="ghost" size="sm" :loading="updateChecking" @click="checkUpdate">Check</ZButton>
            <ZButton
              v-if="updateAvailable"
              variant="primary"
              size="sm"
              :loading="updateApplying"
              class="z-btn-accent"
              @click="applyUpdate"
            >
              Update
            </ZButton>
          </div>
        </ZWell>
      </div>
    </div>
  </ZModal>
</template>

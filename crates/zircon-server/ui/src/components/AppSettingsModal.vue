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
import type { ManagedUser, ServerInstance, UserInvite, UserRole } from '../types';
import { useApi } from '../composables/useApi';
import { useI18n } from '../composables/useI18n';
import { showAlert, showConfirm } from '../composables/useAlerts';

const props = defineProps<{
  open: boolean;
  initialTab?: 'account' | 'appearance' | 'system' | 'zirky' | 'users';
  focusSection?: 'provider' | 'disable' | 'update' | null;
  instances?: ServerInstance[];
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'zirky-updated'): void;
}>();

const { currentUser, api, setToken, loadAuthMe } = useApi();
const { themeConfig } = useTheme();
const { currentLocale, SUPPORTED_LOCALES, setLocale } = useI18n();

const activeTab = ref<'account' | 'appearance' | 'system' | 'zirky' | 'users'>('account');
const isOwner = computed(() => (currentUser.value.role || 'owner') === 'owner');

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
        totpSetupSecret.value = '';
        totpSetupUri.value = '';
        totpVerifyCode.value = '';
        if (isOwner.value) {
          void loadUsersAndInvites();
        }
      }
  }
);

// Two-Factor Authentication (2FA)
const totpBusy = ref(false);
const totpSetupSecret = ref('');
const totpSetupUri = ref('');
const totpVerifyCode = ref('');

async function startTotpSetup() {
  totpBusy.value = true;
  try {
    const res = await api<{ secret: string; qrUri: string }>('/api/auth/2fa/setup', { method: 'POST' });
    totpSetupSecret.value = res.secret;
    totpSetupUri.value = res.qrUri;
    totpVerifyCode.value = '';
  } catch (e) {
    await showAlert(`Failed to initialize 2FA: ${e instanceof Error ? e.message : e}`);
  } finally {
    totpBusy.value = false;
  }
}

async function confirmTotpEnable() {
  if (!totpVerifyCode.value.trim()) return;
  totpBusy.value = true;
  try {
    await api('/api/auth/2fa/enable', {
      method: 'POST',
      body: JSON.stringify({ code: totpVerifyCode.value.trim() }),
    });
    totpSetupSecret.value = '';
    totpSetupUri.value = '';
    totpVerifyCode.value = '';
    await loadAuthMe();
    await showAlert('Two-factor authentication is now enabled on your account.');
  } catch (e) {
    await showAlert(`2FA verification failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    totpBusy.value = false;
  }
}

async function disableTotp() {
  const ok = await showConfirm(
    'Disable two-factor authentication on your account? Only username and password will be required at login.',
    'Disable 2FA',
    'Disable'
  );
  if (!ok) return;
  totpBusy.value = true;
  try {
    await api('/api/auth/2fa/disable', { method: 'POST' });
    await loadAuthMe();
  } catch (e) {
    await showAlert(`Failed to disable 2FA: ${e instanceof Error ? e.message : e}`);
  } finally {
    totpBusy.value = false;
  }
}

// Multi-User & Invite Provisioning (Owner only)
const teamUsers = ref<ManagedUser[]>([]);
const teamInvites = ref<UserInvite[]>([]);
const usersLoading = ref(false);
const inviteRole = ref<UserRole>('operator');
const inviteTtlHours = ref(24);
const inviteAllInstances = ref(true);
const inviteSelectedInstances = ref<string[]>([]);
const creatingInvite = ref(false);

const newUserForm = ref({
  username: '',
  password: '',
  role: 'operator' as UserRole,
});
const creatingUser = ref(false);

const roleOptions = [
  { label: 'Owner (Full Access)', value: 'owner' },
  { label: 'Operator (Manage Servers)', value: 'operator' },
  { label: 'Moderator (Console & Players)', value: 'moderator' },
  { label: 'Viewer (Read-Only)', value: 'viewer' },
];

async function loadUsersAndInvites() {
  if (!isOwner.value) return;
  usersLoading.value = true;
  try {
    const [uRes, iRes] = await Promise.all([
      api<{ users?: ManagedUser[] }>('/api/users'),
      api<{ invites?: UserInvite[] }>('/api/users/invites'),
    ]);
    teamUsers.value = uRes.users || [];
    teamInvites.value = iRes.invites || [];
  } catch {
    /* ignore */
  } finally {
    usersLoading.value = false;
  }
}

function toggleInviteInstance(id: string) {
  const idx = inviteSelectedInstances.value.indexOf(id);
  if (idx >= 0) inviteSelectedInstances.value.splice(idx, 1);
  else inviteSelectedInstances.value.push(id);
}

function inviteUrlFor(token: string): string {
  return `${window.location.origin}/?invite=${encodeURIComponent(token)}`;
}

async function createInviteLink() {
  creatingInvite.value = true;
  try {
    const allowedInstances = inviteAllInstances.value ? null : [...inviteSelectedInstances.value];
    const res = await api<{ invite: UserInvite }>('/api/users/invites', {
      method: 'POST',
      body: JSON.stringify({
        role: inviteRole.value,
        ttlHours: Number(inviteTtlHours.value) || 24,
        allowedInstances,
      }),
    });
    const url = inviteUrlFor(res.invite.token);
    try {
      await navigator.clipboard?.writeText(url);
      await showAlert(`Invite link created and copied to clipboard:\n${url}`);
    } catch {
      await showAlert(`Invite link created:\n${url}`);
    }
    await loadUsersAndInvites();
  } catch (e) {
    await showAlert(`Failed to create invite: ${e instanceof Error ? e.message : e}`);
  } finally {
    creatingInvite.value = false;
  }
}

async function copyInvite(token: string) {
  const url = inviteUrlFor(token);
  try {
    await navigator.clipboard?.writeText(url);
    await showAlert(`Copied invite link:\n${url}`);
  } catch {
    await showAlert(url);
  }
}

async function revokeInviteLink(token: string) {
  try {
    await api(`/api/users/invites/${encodeURIComponent(token)}`, { method: 'DELETE' });
    await loadUsersAndInvites();
  } catch (e) {
    await showAlert(`Failed to revoke invite: ${e instanceof Error ? e.message : e}`);
  }
}

async function updateMemberRole(u: ManagedUser, role: UserRole) {
  try {
    await api(`/api/users/${encodeURIComponent(u.username)}`, {
      method: 'PATCH',
      body: JSON.stringify({ role }),
    });
    await loadUsersAndInvites();
  } catch (e) {
    await showAlert(`Failed to update role: ${e instanceof Error ? e.message : e}`);
    await loadUsersAndInvites();
  }
}

async function toggleMemberDisabled(u: ManagedUser) {
  try {
    await api(`/api/users/${encodeURIComponent(u.username)}`, {
      method: 'PATCH',
      body: JSON.stringify({ disabled: !u.disabled }),
    });
    await loadUsersAndInvites();
  } catch (e) {
    await showAlert(`Failed to update user: ${e instanceof Error ? e.message : e}`);
  }
}

async function removeMember(u: ManagedUser) {
  const ok = await showConfirm(`Delete user '${u.username}'? Their active sessions will be terminated immediately.`, 'Delete User', 'Delete');
  if (!ok) return;
  try {
    await api(`/api/users/${encodeURIComponent(u.username)}`, { method: 'DELETE' });
    await loadUsersAndInvites();
  } catch (e) {
    await showAlert(`Failed to delete user: ${e instanceof Error ? e.message : e}`);
  }
}

async function createDirectUser() {
  if (!newUserForm.value.username.trim() || newUserForm.value.password.length < 8) {
    await showAlert('Enter a username (3+ chars) and password (8+ chars).');
    return;
  }
  creatingUser.value = true;
  try {
    await api('/api/users', {
      method: 'POST',
      body: JSON.stringify({
        username: newUserForm.value.username.trim(),
        password: newUserForm.value.password,
        role: newUserForm.value.role,
        mustChangePassword: true,
      }),
    });
    newUserForm.value = { username: '', password: '', role: 'operator' };
    await loadUsersAndInvites();
  } catch (e) {
    await showAlert(`Failed to create user: ${e instanceof Error ? e.message : e}`);
  } finally {
    creatingUser.value = false;
  }
}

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
            ...(isOwner ? [{ id: 'users', label: 'Users & Invites' }] : []),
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

        <!-- Two-Factor Authentication (TOTP) -->
        <ZWell class="p-4 flex flex-col gap-3 mt-1">
          <div class="flex items-center justify-between gap-3">
            <div>
              <div class="flex items-center gap-2">
                <h4 class="text-sm font-bold text-white">Two-Factor Authentication (2FA)</h4>
                <ZBadge :tone="currentUser.totpEnabled ? 'success' : 'neutral'">
                  {{ currentUser.totpEnabled ? 'Enabled' : 'Disabled' }}
                </ZBadge>
              </div>
              <p class="text-xs text-slate-400 mt-0.5">
                Require an authenticator code alongside your username and password at sign-in.
              </p>
            </div>
            <ZButton
              v-if="currentUser.totpEnabled"
              type="button"
              variant="danger"
              size="sm"
              :loading="totpBusy"
              @click="disableTotp"
            >
              Disable 2FA
            </ZButton>
            <ZButton
              v-else-if="!totpSetupSecret"
              type="button"
              variant="primary"
              size="sm"
              class="z-btn-accent"
              :loading="totpBusy"
              @click="startTotpSetup"
            >
              Set Up 2FA
            </ZButton>
          </div>

          <div v-if="totpSetupSecret && !currentUser.totpEnabled" class="flex flex-col gap-2.5 pt-2 border-t border-white/10">
            <p class="text-xs text-slate-300">
              Add this setup key to Google Authenticator, Authy, 1Password, or Bitwarden, then enter the 6-digit code below to activate 2FA:
            </p>
            <div class="rounded-lg bg-black/30 border border-white/10 px-3 py-2 flex items-center justify-between gap-2">
              <code class="text-xs font-mono text-[var(--color-accent-bright)] break-all">{{ totpSetupSecret }}</code>
              <a
                v-if="totpSetupUri"
                :href="totpSetupUri"
                class="text-[11px] font-semibold text-[var(--color-accent)] hover:underline shrink-0"
              >
                Open App
              </a>
            </div>
            <div class="flex items-center gap-2">
              <ZInput
                v-model="totpVerifyCode"
                inputmode="numeric"
                placeholder="6-digit authenticator code"
                class="flex-1"
              />
              <ZButton
                type="button"
                variant="primary"
                size="sm"
                class="z-btn-accent"
                :loading="totpBusy"
                @click="confirmTotpEnable"
              >
                Verify & Enable
              </ZButton>
            </div>
          </div>
        </ZWell>
      </form>

      <!-- USERS & INVITES (Owner Only) -->
      <div v-else-if="activeTab === 'users' && isOwner" class="flex flex-col gap-4">
        <ZWell class="p-4 flex flex-col gap-3">
          <div>
            <h4 class="text-sm font-bold text-white">Create Invite Link</h4>
            <p class="text-xs text-slate-400 mt-0.5">
              Single-use expiring link — recipients pick their own username and password.
            </p>
          </div>
          <div class="grid grid-cols-1 sm:grid-cols-3 gap-2.5">
            <div class="flex flex-col gap-1">
              <label class="text-[11px] font-semibold text-slate-300">Role</label>
              <ZSelect v-model="inviteRole" :options="roleOptions" />
            </div>
            <div class="flex flex-col gap-1">
              <label class="text-[11px] font-semibold text-slate-300">Expires In</label>
              <ZSelect
                :model-value="String(inviteTtlHours)"
                :options="[
                  { label: '24 Hours', value: '24' },
                  { label: '3 Days', value: '72' },
                  { label: '7 Days', value: '168' },
                ]"
                @update:model-value="inviteTtlHours = Number($event)"
              />
            </div>
            <div class="flex items-end">
              <ZButton
                variant="primary"
                size="sm"
                class="w-full z-btn-accent"
                :loading="creatingInvite"
                @click="createInviteLink"
              >
                Generate & Copy Link
              </ZButton>
            </div>
          </div>
          <div v-if="instances && instances.length && inviteRole !== 'owner'" class="flex flex-col gap-1.5 pt-1">
            <label class="inline-flex items-center gap-2 text-xs text-slate-300 cursor-pointer">
              <input v-model="inviteAllInstances" type="checkbox" class="accent-[var(--color-accent)]" />
              Access to all server instances
            </label>
            <div v-if="!inviteAllInstances" class="flex flex-wrap gap-2 pl-5">
              <label
                v-for="inst in instances"
                :key="inst.id"
                class="inline-flex items-center gap-1.5 text-xs text-slate-300 cursor-pointer"
              >
                <input
                  type="checkbox"
                  :checked="inviteSelectedInstances.includes(inst.id)"
                  class="accent-[var(--color-accent)]"
                  @change="toggleInviteInstance(inst.id)"
                />
                {{ inst.name }}
              </label>
            </div>
          </div>
          <div v-if="teamInvites.length" class="flex flex-col gap-1.5 pt-2 border-t border-white/10">
            <div class="text-[11px] font-semibold text-slate-400 uppercase tracking-wider">Invites</div>
            <div
              v-for="inv in teamInvites"
              :key="inv.token"
              class="rounded-lg bg-black/25 border border-white/10 px-3 py-2 flex items-center justify-between gap-2 text-xs"
            >
              <div class="min-w-0">
                <span class="font-bold text-white uppercase">{{ inv.role }}</span>
                <span v-if="inv.usedBy" class="ml-2 text-emerald-400">Used by {{ inv.usedBy }}</span>
                <span v-else class="ml-2 text-slate-400 font-mono truncate">{{ inv.token.slice(0, 12) }}…</span>
              </div>
              <div class="flex items-center gap-2 shrink-0">
                <ZButton v-if="!inv.usedBy" variant="ghost" size="sm" @click="copyInvite(inv.token)">Copy</ZButton>
                <ZButton variant="danger" size="sm" @click="revokeInviteLink(inv.token)">Revoke</ZButton>
              </div>
            </div>
          </div>
        </ZWell>

        <ZWell class="p-4 flex flex-col gap-2.5">
          <div class="flex items-center justify-between">
            <h4 class="text-sm font-bold text-white">Team Members ({{ teamUsers.length }})</h4>
            <span v-if="usersLoading" class="text-xs text-slate-400">Loading…</span>
          </div>
          <div class="flex flex-col gap-2">
            <div
              v-for="u in teamUsers"
              :key="u.username"
              class="rounded-xl bg-black/25 border border-white/10 px-3 py-2.5 flex flex-wrap items-center justify-between gap-2"
            >
              <div class="flex items-center gap-2 min-w-0">
                <span class="text-xs font-bold text-white">{{ u.username }}</span>
                <ZBadge v-if="u.totpEnabled" tone="success">2FA</ZBadge>
                <ZBadge v-if="u.disabled" tone="danger">Disabled</ZBadge>
              </div>
              <div class="flex items-center gap-2">
                <ZSelect
                  :model-value="u.role || 'owner'"
                  :options="roleOptions"
                  class="w-44"
                  @update:model-value="updateMemberRole(u, $event as UserRole)"
                />
                <ZButton
                  v-if="u.username !== currentUser.username"
                  variant="ghost"
                  size="sm"
                  @click="toggleMemberDisabled(u)"
                >
                  {{ u.disabled ? 'Enable' : 'Disable' }}
                </ZButton>
                <ZButton
                  v-if="u.username !== currentUser.username"
                  variant="danger"
                  size="sm"
                  @click="removeMember(u)"
                >
                  Delete
                </ZButton>
              </div>
            </div>
          </div>
        </ZWell>

        <ZWell class="p-4 flex flex-col gap-2.5">
          <h4 class="text-sm font-bold text-white">Add User Directly</h4>
          <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
            <ZInput v-model="newUserForm.username" placeholder="Username" />
            <ZInput v-model="newUserForm.password" type="password" placeholder="Temp password (8+ chars)" />
            <ZSelect v-model="newUserForm.role" :options="roleOptions" />
          </div>
          <div class="flex justify-end">
            <ZButton variant="primary" size="sm" class="z-btn-accent" :loading="creatingUser" @click="createDirectUser">
              Create User
            </ZButton>
          </div>
        </ZWell>
      </div>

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
        <ZWell
          class="p-4 flex items-center justify-between gap-4 transition-all"
          :class="focusSection === 'update' ? 'ring-2 ring-[var(--color-accent)] shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
        >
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

        <ZWell
          class="p-4 flex items-center justify-between gap-4 transition-all"
          :class="focusSection === 'update' ? 'ring-2 ring-[var(--color-accent)] shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
        >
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

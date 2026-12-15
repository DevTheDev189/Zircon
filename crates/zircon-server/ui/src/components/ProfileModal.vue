<script setup lang="ts">
import { ref, watch } from 'vue';
import { ZButton, ZInput, ZModal } from '@zircon/ui';
import { useApi } from '../composables/useApi';
import { showAlert } from '../composables/useAlerts';

const props = defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const { currentUser, api, setToken } = useApi();

const username = ref('');
const currentPassword = ref('');
const newPassword = ref('');
const saving = ref(false);

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      username.value = currentUser.value.username;
      currentPassword.value = '';
      newPassword.value = '';
    }
  }
);

async function saveProfile() {
  saving.value = true;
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
    emit('close');
    await showAlert('Profile updated successfully!');
  } catch (e) {
    await showAlert(`Update failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <ZModal :open="open" title="Admin Profile & Security" @close="emit('close')">
    <form class="flex flex-col gap-3.5" @submit.prevent="saveProfile">
      <div class="flex flex-col gap-1">
        <label class="text-xs font-semibold text-slate-300">Username</label>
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
      <div class="flex justify-end gap-2 pt-2">
        <ZButton variant="ghost" @click="emit('close')">Cancel</ZButton>
        <ZButton type="submit" variant="primary" :loading="saving" class="z-btn-accent">Save Profile</ZButton>
      </div>
    </form>
  </ZModal>
</template>

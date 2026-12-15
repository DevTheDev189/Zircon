<script setup lang="ts">
import { ref } from 'vue';
import { ZButton, ZModal, ZWell } from '@zircon/ui';
import type { ServerInstance } from '../types';
import { useApi } from '../composables/useApi';
import { showAlert } from '../composables/useAlerts';

const props = defineProps<{
  open: boolean;
  instance: ServerInstance | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'accepted'): void;
}>();

const { api } = useApi();
const accepting = ref(false);

async function acceptEula() {
  if (!props.instance) return;
  accepting.value = true;
  try {
    await api(`/api/instances/${props.instance.id}/eula`, {
      method: 'POST',
      body: JSON.stringify({ accepted: true }),
    });
    emit('accepted');
    emit('close');
  } catch (e) {
    await showAlert(`Failed to accept EULA: ${e instanceof Error ? e.message : e}`);
  } finally {
    accepting.value = false;
  }
}
</script>

<template>
  <ZModal :open="open" title="Minecraft EULA Required" @close="emit('close')">
    <div class="flex flex-col gap-4">
      <ZWell class="p-4 text-xs text-slate-300 leading-relaxed">
        Before starting <strong class="text-white">{{ instance?.name }}</strong>, you must agree to the
        <a
          href="https://aka.ms/MinecraftEULA"
          target="_blank"
          rel="noopener noreferrer"
          class="text-[var(--color-accent)] underline"
        >
          Minecraft End User License Agreement (EULA)
        </a>.
      </ZWell>
      <div class="flex justify-end gap-2">
        <ZButton variant="ghost" @click="emit('close')">Decline</ZButton>
        <ZButton variant="primary" :loading="accepting" class="z-btn-accent" @click="acceptEula">
          I Agree & Start
        </ZButton>
      </div>
    </div>
  </ZModal>
</template>

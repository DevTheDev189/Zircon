<script setup lang="ts">
import { ref, watch } from 'vue';
import { ZButton, ZCard, ZInput, ZModal, ZSelect, ZWell } from '@zircon/ui';
import type { BackupEntry, ServerInstance } from '../types';
import { formatBytes, formatDate } from '../composables/useFormatters';
import { useApi } from '../composables/useApi';
import { showAlert, showConfirm } from '../composables/useAlerts';

const props = defineProps<{
  instance: ServerInstance | null;
}>();

const emit = defineEmits<{
  (e: 'refresh-instances'): void;
}>();

const { api } = useApi();

const backups = ref<BackupEntry[]>([]);
const creating = ref(false);
const frequency = ref('off');
const time = ref('02:00');
const retention = ref(10);
const selectedLogBackup = ref<BackupEntry | null>(null);

const frequencyOptions = [
  { label: 'Off (Manual Only)', value: 'off' },
  { label: 'Daily', value: 'daily' },
  { label: 'Weekly', value: 'weekly' },
];

async function loadBackups() {
  if (!props.instance) return;
  try {
    const data = await api<{ backups?: BackupEntry[] }>(`/api/instances/${props.instance.id}/backups`);
    backups.value = data.backups || [];
  } catch {
    backups.value = [];
  }
}

async function createBackup() {
  if (!props.instance) return;
  if (props.instance.running) {
    const ok = await showConfirm(
      'Creating a backup while running will announce a 10-second warning, temporarily stop the server, archive the world, and restart automatically. Proceed?',
      'Server Currently Running',
      'Create Backup'
    );
    if (!ok) return;
  }
  creating.value = true;
  try {
    await api(`/api/instances/${props.instance.id}/backups`, { method: 'POST' });
    await loadBackups();
    await showAlert('Backup created successfully!');
  } catch (e) {
    await showAlert(`Backup failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    creating.value = false;
  }
}

async function saveSchedule() {
  if (!props.instance) return;
  try {
    await api(`/api/instances/${props.instance.id}`, {
      method: 'PATCH',
      body: JSON.stringify({ backupFrequency: frequency.value, backupTime: time.value }),
    });
    emit('refresh-instances');
    await showAlert('Backup schedule saved!');
  } catch (e) {
    await showAlert(`Failed to save schedule: ${e instanceof Error ? e.message : e}`);
  }
}

async function saveRetention() {
  if (!props.instance) return;
  const val = Number(retention.value);
  if (!Number.isInteger(val) || val < 1 || val > 100) {
    await showAlert('Retention must be a whole number between 1 and 100.');
    return;
  }
  try {
    const res = await api<{ deletedBackups?: number; retention?: number }>(
      `/api/instances/${props.instance.id}/backups/retention`,
      { method: 'POST', body: JSON.stringify({ retention: val }) }
    );
    await loadBackups();
    emit('refresh-instances');
    await showAlert(
      res.deletedBackups
        ? `Retention set to ${res.retention}. ${res.deletedBackups} old backup(s) deleted.`
        : 'Retention saved.'
    );
  } catch (e) {
    await showAlert(`Failed to save retention: ${e instanceof Error ? e.message : e}`);
  }
}

async function restoreBackup(b: BackupEntry) {
  if (!props.instance) return;
  const ok = await showConfirm(
    `Restore backup from ${formatDate(b.timestamp)}? The current server state will be overwritten!`,
    'Restore Backup',
    'Restore'
  );
  if (!ok) return;
  try {
    await api(`/api/instances/${props.instance.id}/backups/${encodeURIComponent(b.id)}/restore`, {
      method: 'POST',
    });
    emit('refresh-instances');
    await loadBackups();
    await showAlert('Backup restored successfully!');
  } catch (e) {
    await showAlert(`Restore failed: ${e instanceof Error ? e.message : e}`);
  }
}

watch(
  () => props.instance?.id,
  () => {
    if (props.instance) {
      frequency.value = props.instance.backupFrequency || 'off';
      time.value = props.instance.backupTime || '02:00';
      retention.value = props.instance.backupRetention || 10;
    }
    void loadBackups();
  },
  { immediate: true }
);
</script>

<template>
  <div v-if="!instance" class="z-card p-8 text-center text-slate-400">
    Select a server instance to manage backups.
  </div>

  <div v-else class="z-view-stage flex flex-col gap-5">
    <div class="z-piece-top grid grid-cols-1 lg:grid-cols-2 gap-4">
      <ZCard class="p-4 flex flex-col gap-3">
        <div class="flex items-center justify-between">
          <div>
            <h3 class="text-sm font-bold text-white">Manual Snapshot</h3>
            <p class="text-xs text-slate-400">Archive world, configs, and server state</p>
          </div>
          <ZButton variant="primary" size="sm" :loading="creating" class="z-btn-accent" @click="createBackup">
            Create Backup
          </ZButton>
        </div>
      </ZCard>

      <ZCard class="p-4 flex flex-col gap-3">
        <h3 class="text-sm font-bold text-white">Schedule & Retention</h3>
        <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
          <ZSelect v-model="frequency" :options="frequencyOptions" />
          <ZInput v-model="time" type="time" />
          <ZButton variant="ghost" size="sm" @click="saveSchedule">Save Schedule</ZButton>
        </div>
        <div class="flex items-center gap-2">
          <ZInput v-model.number="retention" type="number" min="1" max="100" class="w-28" />
          <span class="text-xs text-slate-400 flex-1">Max backups to keep</span>
          <ZButton variant="ghost" size="sm" @click="saveRetention">Apply</ZButton>
        </div>
      </ZCard>
    </div>

    <ZCard class="z-piece-bottom p-4 flex flex-col gap-3">
      <div class="flex items-center justify-between">
        <h3 class="text-sm font-bold text-white">Backup Archives ({{ backups.length }})</h3>
        <ZButton variant="ghost" size="sm" @click="loadBackups">Refresh</ZButton>
      </div>

      <div v-if="!backups.length" class="py-8 text-center text-xs text-slate-400">No backups created yet.</div>
      <div v-else class="flex flex-col gap-2.5">
        <ZWell v-for="b in backups" :key="b.id" class="p-3.5 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
          <div>
            <div class="text-sm font-bold text-white">{{ b.filename || b.id }}</div>
            <div class="text-xs text-slate-400 tabular-nums mt-0.5">
              {{ formatDate(b.timestamp) }} • {{ formatBytes(b.sizeBytes ?? b.size) }}
            </div>
          </div>
          <div class="flex items-center gap-2">
            <ZButton v-if="b.logs?.length" variant="ghost" size="sm" @click="selectedLogBackup = b">Logs</ZButton>
            <ZButton variant="primary" size="sm" class="z-btn-accent" @click="restoreBackup(b)">Restore</ZButton>
          </div>
        </ZWell>
      </div>
    </ZCard>

    <ZModal :open="Boolean(selectedLogBackup)" title="Backup Logs" @close="selectedLogBackup = null">
      <div class="z-well p-3 max-h-72 overflow-y-auto font-mono text-xs text-slate-300 space-y-1">
        <div v-for="(line, i) in selectedLogBackup?.logs || []" :key="i">{{ line }}</div>
      </div>
    </ZModal>
  </div>
</template>

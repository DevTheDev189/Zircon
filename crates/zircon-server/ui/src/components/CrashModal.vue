<script setup lang="ts">
import { ref } from 'vue';
import { ZButton, ZModal, ZWell } from '@zircon/ui';
import type { CrashAnalysis } from '../types';
import { useApi } from '../composables/useApi';
import { showAlert } from '../composables/useAlerts';

const props = defineProps<{
  open: boolean;
  instanceId: string | null;
  analysis: CrashAnalysis | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'fixed'): void;
}>();

const { api } = useApi();
const applying = ref(false);
const showLog = ref(false);

async function applyFix() {
  if (!props.instanceId || !props.analysis?.fixAction) return;
  applying.value = true;
  try {
    await api(`/api/instances/${props.instanceId}/crash-fix`, {
      method: 'POST',
      body: JSON.stringify({ action: props.analysis.fixAction, mod: props.analysis.offendingMod }),
    });
    emit('fixed');
    emit('close');
    await showAlert('Crash remediation applied! You can now start the server.');
  } catch (e) {
    await showAlert(`Fix failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    applying.value = false;
  }
}
</script>

<template>
  <ZModal :open="open" title="Crash Diagnostics" max-width="max-w-xl" @close="emit('close')">
    <div v-if="!analysis" class="py-6 text-center text-xs text-slate-400">No crash analysis available.</div>
    <div v-else class="flex flex-col gap-4">
      <ZWell class="p-4 flex flex-col gap-2 border-rose-500/30">
        <div class="text-xs font-bold uppercase tracking-wider text-rose-400">Root Cause</div>
        <div class="text-sm font-bold text-white">{{ analysis.summary || analysis.cause || 'Unexpected JVM Exit' }}</div>
        <p v-if="analysis.recommendation" class="text-xs text-slate-300 leading-relaxed">
          {{ analysis.recommendation }}
        </p>
      </ZWell>

      <div v-if="analysis.sanitizedLog" class="flex flex-col gap-2">
        <button
          type="button"
          class="self-start text-xs font-semibold text-[var(--color-accent)] hover:underline"
          @click="showLog = !showLog"
        >
          {{ showLog ? 'Hide Sanitized Crash Log' : 'View Sanitized Crash Log' }}
        </button>
        <pre
          v-if="showLog"
          class="z-well p-3 max-h-64 overflow-auto font-mono text-[11px] text-slate-300 whitespace-pre-wrap"
        >{{ analysis.sanitizedLog }}</pre>
      </div>

      <div class="flex justify-end gap-2 pt-2">
        <ZButton variant="ghost" @click="emit('close')">Close</ZButton>
        <ZButton
          v-if="analysis.fixAction"
          variant="primary"
          :loading="applying"
          class="z-btn-accent"
          @click="applyFix"
        >
          {{ analysis.fixLabel || 'Apply Recommended Fix' }}
        </ZButton>
      </div>
    </div>
  </ZModal>
</template>

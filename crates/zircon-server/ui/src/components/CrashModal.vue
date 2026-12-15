<script setup lang="ts">
import { ref } from 'vue';
import { ZButton, ZModal, ZWell } from '@zircon/ui';
import type { CrashAnalysis, CrashRemediationAction } from '../types';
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
const applyingIdx = ref<number | null>(null);
const showLog = ref(false);

function actionLabel(act: CrashRemediationAction): string {
  const p = act.payload || {};
  switch (act.actionType) {
    case 'installMissingMod':
      return `Install ${p.projectName || p.fileName || 'Missing Mod'}`;
    case 'updateMod':
      return `Update ${p.oldFileName || 'Mod'} -> ${p.versionNumber || 'latest'}`;
    case 'disableMod':
      return `Disable ${p.modName || p.fileName || 'Mod'}`;
    case 'removeDuplicateMod':
      return `Remove Duplicate ${p.fileName || ''}`;
    case 'adjustMemory':
      return `Increase RAM to ${p.recommendedGb || 6} GB`;
    case 'resetConfigFile':
      return `Reset ${p.filePath || 'Config'} (Backup Saved)`;
    case 'acceptEula':
      return 'Accept Minecraft EULA';
    case 'changeJavaVersion':
      return `Switch to Java ${p.requiredMajor || 21}`;
    default:
      return act.actionType;
  }
}

async function applyFix(act: CrashRemediationAction, idx: number) {
  if (!props.instanceId) return;
  if (act.actionType === 'openHelpUrl' && act.payload?.url) {
    window.open(String(act.payload.url), '_blank', 'noopener');
    return;
  }
  applyingIdx.value = idx;
  try {
    const res = await api<{ message?: string }>(`/api/instances/${props.instanceId}/crash-fix`, {
      method: 'POST',
      body: JSON.stringify({ action: act, auto_restart: true }),
    });
    emit('fixed');
    emit('close');
    await showAlert(res.message || 'Crash remediation applied and server restarting.');
  } catch (e) {
    await showAlert(`Fix failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    applyingIdx.value = null;
  }
}
</script>

<template>
  <ZModal :open="open" title="Crash Diagnostics" max-width="max-w-xl" @close="emit('close')">
    <div v-if="!analysis || !analysis.isCrash" class="py-6 text-center text-xs text-slate-400">
      No active crash detected.
    </div>
    <div v-else class="flex flex-col gap-4">
      <ZWell class="p-4 flex flex-col gap-2 border-rose-500/30">
        <div class="text-xs font-bold uppercase tracking-wider text-rose-400">
          {{ analysis.category || 'Root Cause' }}
        </div>
        <div class="text-sm font-bold text-white">
          {{ analysis.title || analysis.summary || 'Unexpected JVM Exit' }}
        </div>
        <p v-if="analysis.plainEnglishSummary" class="text-xs text-slate-300 leading-relaxed">
          {{ analysis.plainEnglishSummary }}
        </p>
        <p v-if="analysis.technicalDetails" class="text-[11px] font-mono text-slate-400">
          {{ analysis.technicalDetails }}
        </p>
      </ZWell>

      <div v-if="analysis.remediationActions?.length" class="flex flex-col gap-2">
        <div class="text-xs font-bold uppercase tracking-wider text-slate-400">1-Click Fixes</div>
        <div class="flex flex-wrap gap-2">
          <ZButton
            v-for="(act, idx) in analysis.remediationActions"
            :key="idx"
            variant="primary"
            size="sm"
            class="z-btn-accent"
            :loading="applyingIdx === idx"
            @click="applyFix(act, idx)"
          >
            {{ actionLabel(act) }}
          </ZButton>
        </div>
      </div>

      <div v-if="analysis.logSnippet" class="flex flex-col gap-2">
        <button
          type="button"
          class="self-start text-xs font-semibold text-[var(--color-accent)] hover:underline"
          @click="showLog = !showLog"
        >
          {{ showLog ? 'Hide Crash Log Excerpt' : 'View Crash Log Excerpt' }}
        </button>
        <pre
          v-if="showLog"
          class="z-well p-3 max-h-64 overflow-auto font-mono text-[11px] text-slate-300 whitespace-pre-wrap"
        >{{ analysis.logSnippet }}</pre>
      </div>

      <div class="flex justify-end gap-2 pt-2">
        <ZButton variant="ghost" @click="emit('close')">Close</ZButton>
      </div>
    </div>
  </ZModal>
</template>

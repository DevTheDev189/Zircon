<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import {
  ZBadge,
  ZButton,
  ZCard,
  ZInput,
  ZirkyCrashBanner,
  ZirkyRemediationDrawer,
  type ZirkyParsedReport,
  type ZirkyRemediationAction,
} from '@zircon/ui';
import { api } from '../composables/useApi';
import type { CrashAnalysis, ServerInstance } from '../types';
import { useConsole } from '../composables/useConsole';

const props = withDefaults(
  defineProps<{
    instance: ServerInstance | null;
    crashAnalysis: CrashAnalysis | null;
    zirkyEnabled?: boolean;
  }>(),
  {
    zirkyEnabled: true,
  }
);

const emit = defineEmits<{
  (e: 'open-crash'): void;
}>();

const { consoleLines, connected, sendConsoleCommand, clearConsole, consoleColor } = useConsole();

const command = ref('');
const autoScroll = ref(true);
const consoleBox = ref<HTMLDivElement | null>(null);
const filters = ref({ info: true, warn: true, error: true });
const cmdHistory = ref<string[]>([]);
const historyIdx = ref(-1);

const zirkyDrawerOpen = ref(false);
const zirkyLoading = ref(false);
const zirkyDismissed = ref(false);
const zirkyReport = ref<ZirkyParsedReport | null>(null);
const zirkyActions = ref<ZirkyRemediationAction[]>([]);
const zirkyRunningAction = ref<number | null>(null);
const zirkyFeedback = ref<string | null>(null);

async function openZirkyDiagnostics() {
  if (!props.instance?.id) {
    emit('open-crash');
    return;
  }
  window.dispatchEvent(
    new CustomEvent('zircon:zirky-diagnose', {
      detail: { prompt: 'Check why my server crashed' },
    })
  );
}

async function runZirkyAction(action: ZirkyRemediationAction, index: number) {
  zirkyRunningAction.value = index;
  zirkyFeedback.value = null;
  try {
    const res = await api<{ success: boolean; content?: unknown; error?: string }>('/api/mcp', {
      method: 'POST',
      body: JSON.stringify({
        name: action.toolName,
        arguments: action.arguments,
      }),
    });
    if (res.success) {
      zirkyFeedback.value = `Executed ${action.toolName} successfully.`;
    } else {
      zirkyFeedback.value = res.error || `Tool ${action.toolName} reported an error.`;
    }
  } catch (e) {
    zirkyFeedback.value = e instanceof Error ? e.message : 'MCP action failed';
  } finally {
    zirkyRunningAction.value = null;
  }
}

const quickCommands = ['list', 'tps', 'save-all', 'stop'];

const filteredLines = computed(() =>
  consoleLines.value.filter((line) => {
    const cls = consoleColor(line);
    if (cls === 'log-error' && !filters.value.error) return false;
    if (cls === 'log-warn' && !filters.value.warn) return false;
    if (cls === 'log-info' && !filters.value.info) return false;
    return true;
  })
);

watch(
  () => consoleLines.value.length,
  async () => {
    if (!autoScroll.value) return;
    await nextTick();
    if (consoleBox.value) {
      consoleBox.value.scrollTop = consoleBox.value.scrollHeight;
    }
  }
);

function submitCommand() {
  const trimmed = command.value.trim();
  if (!trimmed) return;
  if (sendConsoleCommand(trimmed)) {
    cmdHistory.value.unshift(trimmed);
    if (cmdHistory.value.length > 50) cmdHistory.value.pop();
    historyIdx.value = -1;
    command.value = '';
  }
}

function handleHistoryKey(e: KeyboardEvent) {
  if (e.key === 'ArrowUp') {
    e.preventDefault();
    if (historyIdx.value + 1 < cmdHistory.value.length) {
      historyIdx.value++;
      command.value = cmdHistory.value[historyIdx.value];
    }
  } else if (e.key === 'ArrowDown') {
    e.preventDefault();
    if (historyIdx.value > 0) {
      historyIdx.value--;
      command.value = cmdHistory.value[historyIdx.value];
    } else {
      historyIdx.value = -1;
      command.value = '';
    }
  }
}
</script>

<template>
  <div class="z-view-stage flex flex-col gap-4 h-full min-h-0">
    <!-- Zirky Crash Diagnostic Banner -->
    <ZirkyCrashBanner
      v-if="zirkyEnabled && (crashAnalysis || instance?.crashed) && !zirkyDismissed"
      class="z-piece-top"
      :title="crashAnalysis ? 'Server Crash Detected' : 'Unexpected Server Exit'"
      :summary="crashAnalysis?.summary || 'The server process exited unexpectedly. Zirky can inspect crash reports and apply guarded 1-click fixes.'"
      :analyzing="zirkyLoading"
      @diagnose="openZirkyDiagnostics"
      @dismiss="zirkyDismissed = true"
    />

    <ZirkyRemediationDrawer
      :open="zirkyDrawerOpen"
      :loading="zirkyLoading"
      :report="zirkyReport"
      :actions="zirkyActions"
      :running-action="zirkyRunningAction"
      :action-feedback="zirkyFeedback"
      @close="zirkyDrawerOpen = false"
      @run-action="runZirkyAction"
    />

    <!-- Console Toolbar -->
    <div class="z-piece-top flex flex-wrap items-center justify-between gap-2.5">
      <div class="flex items-center gap-2">
        <ZBadge :tone="connected ? 'success' : 'neutral'">
          {{ connected ? 'Stream Connected' : 'Disconnected' }}
        </ZBadge>
        <div class="z-segmented-track inline-flex items-center gap-1 p-1 rounded-xl">
          <button
            type="button"
            class="px-2.5 py-1 rounded-lg text-xs font-semibold transition-all"
            :class="filters.info ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
            @click="filters.info = !filters.info"
          >
            Info
          </button>
          <button
            type="button"
            class="px-2.5 py-1 rounded-lg text-xs font-semibold transition-all"
            :class="filters.warn ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
            @click="filters.warn = !filters.warn"
          >
            Warn
          </button>
          <button
            type="button"
            class="px-2.5 py-1 rounded-lg text-xs font-semibold transition-all"
            :class="filters.error ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
            @click="filters.error = !filters.error"
          >
            Error
          </button>
        </div>
      </div>

      <div class="flex items-center gap-2 flex-wrap">
        <button
          v-for="qc in quickCommands"
          :key="qc"
          type="button"
          class="px-2.5 py-1.5 rounded-lg text-xs font-mono font-semibold bg-white/5 hover:bg-white/10 text-slate-300 border border-white/10 transition-colors"
          @click="sendConsoleCommand(qc)"
        >
          /{{ qc }}
        </button>
        <ZButton
          :variant="autoScroll ? 'primary' : 'ghost'"
          size="sm"
          @click="autoScroll = !autoScroll"
        >
          Auto-Scroll
        </ZButton>
        <ZButton variant="ghost" size="sm" @click="clearConsole">Clear</ZButton>
      </div>
    </div>

    <!-- Terminal Output -->
    <ZCard class="z-piece-bottom flex-1 min-h-[320px] p-3 sm:p-4 flex flex-col gap-3 overflow-hidden">
      <div
        ref="consoleBox"
        class="z-well flex-1 overflow-y-auto p-3 font-mono text-xs leading-relaxed select-text space-y-0.5"
      >
        <div v-if="!filteredLines.length" class="text-slate-500 italic py-4 text-center">
          Waiting for console output…
        </div>
        <div
          v-for="(line, idx) in filteredLines"
          :key="idx"
          class="whitespace-pre-wrap break-all"
          :class="consoleColor(line)"
        >
          {{ line }}
        </div>
      </div>

      <form class="flex items-center gap-2" @submit.prevent="submitCommand">
        <ZInput
          v-model="command"
          class="flex-1 font-mono text-xs"
          placeholder="Enter server command (e.g. say Hello, op Steve, list)…"
          :disabled="!connected"
          @keydown="handleHistoryKey"
        />
        <ZButton
          type="submit"
          variant="primary"
          size="md"
          :disabled="!connected || !command.trim()"
          class="z-btn-accent"
        >
          Send
        </ZButton>
      </form>
    </ZCard>
  </div>
</template>

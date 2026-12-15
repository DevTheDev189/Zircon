<template>
  <ZDrawer :open="open" title="Zirky Crash Diagnostics" @close="$emit('close')">
    <div class="zirky-drawer-body">
      <div class="zirky-drawer-hero">
        <ZirkyAvatar :state="loading ? 'thinking' : report ? 'alert' : 'idle'" :size="56" />
        <div>
          <div class="zirky-drawer-kicker">MCP + AI Remediation</div>
          <h3 class="zirky-drawer-heading">
            {{ report?.category || 'Crash Analysis' }}
          </h3>
          <p class="zirky-drawer-sub">
            {{ report?.summary || 'Zirky inspects server crash reports and offers guarded 1-click fixes.' }}
          </p>
        </div>
      </div>

      <div v-if="loading" class="zirky-drawer-well">
        Scanning crash reports and querying Zirky diagnostics...
      </div>

      <template v-else-if="report">
        <div v-if="report.offendingMods?.length" class="zirky-section">
          <div class="zirky-label">Suspected Mods</div>
          <div class="zirky-chip-row">
            <span v-for="mod in report.offendingMods" :key="mod" class="zirky-mod-chip">
              {{ mod }}
            </span>
          </div>
        </div>

        <div v-if="actions.length" class="zirky-section">
          <div class="zirky-label">Guarded 1-Click Actions</div>
          <div class="zirky-action-list">
            <button
              v-for="(act, idx) in actions"
              :key="idx"
              type="button"
              class="zirky-action-btn"
              :disabled="runningAction === idx"
              @click="$emit('run-action', act, idx)"
            >
              <span>{{ act.label }}</span>
              <span class="zirky-action-tag">{{ act.toolName }}</span>
            </button>
          </div>
        </div>

        <div v-if="actionFeedback" class="zirky-feedback">
          {{ actionFeedback }}
        </div>

        <div v-if="report.stackTraceExcerpt" class="zirky-section">
          <div class="zirky-label">Stack Trace Excerpt</div>
          <pre class="zirky-trace">{{ report.stackTraceExcerpt }}</pre>
        </div>
      </template>
    </div>
  </ZDrawer>
</template>

<script setup lang="ts">
import ZDrawer from './ZDrawer.vue';
import ZirkyAvatar from './ZirkyAvatar.vue';

export interface ZirkyRemediationAction {
  label: string;
  toolName: string;
  arguments: Record<string, unknown>;
}

export interface ZirkyParsedReport {
  category: string;
  exceptionType: string;
  offendingMods: string[];
  summary: string;
  stackTraceExcerpt: string;
  crashFile?: string | null;
}

withDefaults(
  defineProps<{
    open: boolean;
    loading?: boolean;
    report?: ZirkyParsedReport | null;
    actions?: ZirkyRemediationAction[];
    runningAction?: number | null;
    actionFeedback?: string | null;
  }>(),
  {
    loading: false,
    report: null,
    actions: () => [],
    runningAction: null,
    actionFeedback: null,
  }
);

defineEmits<{
  close: [];
  'run-action': [action: ZirkyRemediationAction, index: number];
}>();
</script>

<style scoped>
.zirky-drawer-body {
  display: flex;
  flex-direction: column;
  gap: 1.15rem;
}

.zirky-drawer-hero {
  display: flex;
  align-items: center;
  gap: 0.9rem;
  padding: 0.9rem;
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid rgba(255, 255, 255, 0.08);
}

.zirky-drawer-kicker {
  font-size: 0.7rem;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--color-accent-bright, #6ef3eb);
  font-weight: 700;
}

.zirky-drawer-heading {
  margin: 0.15rem 0;
  font-size: 1.05rem;
  color: #f8fafc;
}

.zirky-drawer-sub {
  margin: 0;
  font-size: 0.84rem;
  color: rgba(226, 232, 240, 0.78);
}

.zirky-drawer-well {
  padding: 1rem;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.03);
  color: rgba(226, 232, 240, 0.82);
  font-size: 0.88rem;
}

.zirky-section {
  display: flex;
  flex-direction: column;
  gap: 0.45rem;
}

.zirky-label {
  font-size: 0.74rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: rgba(148, 163, 184, 0.9);
}

.zirky-chip-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
}

.zirky-mod-chip {
  padding: 0.25rem 0.6rem;
  border-radius: 999px;
  font-size: 0.78rem;
  background: rgba(244, 63, 94, 0.16);
  border: 1px solid rgba(244, 63, 94, 0.32);
  color: #fecdd3;
}

.zirky-action-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.zirky-action-btn {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.65rem 0.85rem;
  border-radius: 10px;
  background: rgba(71, 210, 201, 0.1);
  border: 1px solid rgba(71, 210, 201, 0.3);
  color: #f8fafc;
  font-size: 0.85rem;
  cursor: pointer;
  text-align: left;
}

.zirky-action-btn:hover:not(:disabled) {
  background: rgba(71, 210, 201, 0.18);
}

.zirky-action-tag {
  font-family: ui-monospace, monospace;
  font-size: 0.72rem;
  color: var(--color-accent-bright, #6ef3eb);
  opacity: 0.9;
}

.zirky-feedback {
  padding: 0.7rem 0.85rem;
  border-radius: 10px;
  background: rgba(16, 185, 129, 0.12);
  border: 1px solid rgba(16, 185, 129, 0.32);
  color: #a7f3d0;
  font-size: 0.82rem;
}

.zirky-trace {
  margin: 0;
  padding: 0.8rem;
  border-radius: 10px;
  background: rgba(5, 8, 12, 0.9);
  border: 1px solid rgba(255, 255, 255, 0.08);
  color: rgba(226, 232, 240, 0.86);
  font-size: 0.74rem;
  line-height: 1.45;
  max-height: 280px;
  overflow: auto;
  white-space: pre-wrap;
  word-break: break-word;
}
</style>

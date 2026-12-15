<template>
  <div class="zirky-crash-banner">
    <div class="zirky-crash-left">
      <ZirkyAvatar :state="analyzing ? 'thinking' : 'alert'" :size="44" />
      <div class="zirky-crash-copy">
        <div class="zirky-crash-title-row">
          <span class="zirky-crash-badge">ZIRKY TRIAGE</span>
          <strong class="zirky-crash-title">{{ title }}</strong>
        </div>
        <p class="zirky-crash-summary">{{ summary }}</p>
      </div>
    </div>
    <div class="zirky-crash-actions">
      <button
        type="button"
        class="zirky-btn-primary"
        :disabled="analyzing"
        @click="$emit('diagnose')"
      >
        {{ analyzing ? 'Analyzing...' : 'Inspect & Fix' }}
      </button>
      <button type="button" class="zirky-btn-ghost" @click="$emit('dismiss')">
        Dismiss
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import ZirkyAvatar from './ZirkyAvatar.vue';

withDefaults(
  defineProps<{
    title: string;
    summary: string;
    analyzing?: boolean;
  }>(),
  {
    analyzing: false,
  }
);

defineEmits<{
  diagnose: [];
  dismiss: [];
}>();
</script>

<style scoped>
.zirky-crash-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.85rem 1.1rem;
  border-radius: var(--radius-card, 14px);
  background: linear-gradient(135deg, rgba(244, 63, 94, 0.14), rgba(15, 20, 28, 0.92));
  border: 1px solid rgba(244, 63, 94, 0.38);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.35);
}

.zirky-crash-left {
  display: flex;
  align-items: center;
  gap: 0.9rem;
  min-width: 0;
}

.zirky-crash-copy {
  min-width: 0;
}

.zirky-crash-title-row {
  display: flex;
  align-items: center;
  gap: 0.55rem;
  flex-wrap: wrap;
}

.zirky-crash-badge {
  font-size: 0.68rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  padding: 0.16rem 0.45rem;
  border-radius: 6px;
  background: rgba(244, 63, 94, 0.22);
  color: #fda4af;
  border: 1px solid rgba(244, 63, 94, 0.35);
}

.zirky-crash-title {
  color: #f8fafc;
  font-size: 0.95rem;
}

.zirky-crash-summary {
  margin: 0.2rem 0 0;
  font-size: 0.84rem;
  color: rgba(226, 232, 240, 0.82);
  overflow: hidden;
  text-overflow: ellipsis;
}

.zirky-crash-actions {
  display: flex;
  align-items: center;
  gap: 0.55rem;
  flex-shrink: 0;
}

.zirky-btn-primary {
  padding: 0.48rem 0.9rem;
  border-radius: 9px;
  border: 1px solid rgba(251, 113, 133, 0.55);
  background: rgba(244, 63, 94, 0.25);
  color: #fff1f2;
  font-size: 0.82rem;
  font-weight: 600;
  cursor: pointer;
}

.zirky-btn-primary:hover:not(:disabled) {
  background: rgba(244, 63, 94, 0.38);
}

.zirky-btn-primary:disabled {
  opacity: 0.6;
  cursor: wait;
}

.zirky-btn-ghost {
  padding: 0.48rem 0.75rem;
  border-radius: 9px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: transparent;
  color: rgba(226, 232, 240, 0.78);
  font-size: 0.82rem;
  cursor: pointer;
}

.zirky-btn-ghost:hover {
  background: rgba(255, 255, 255, 0.06);
}
</style>

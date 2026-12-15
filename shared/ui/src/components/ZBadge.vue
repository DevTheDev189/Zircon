<script setup lang="ts">
withDefaults(
  defineProps<{
    tone?: 'accent' | 'neutral' | 'success' | 'warning' | 'danger';
    dot?: boolean;
    pulse?: boolean;
  }>(),
  {
    tone: 'neutral',
    dot: false,
    pulse: false,
  }
);
</script>

<template>
  <span class="z-badge" :class="`z-badge--${tone}`">
    <span
      v-if="dot"
      class="w-1.5 h-1.5 rounded-full bg-current shrink-0"
      :class="{ 'animate-pulse': pulse }"
    ></span>
    <slot />
  </span>
</template>

<style scoped>
.z-badge {
  display: inline-flex;
  align-items: center;
  gap: 0.375rem;
  padding: 0.15rem 0.55rem;
  border-radius: 9999px;
  font-family: var(--font-family-mono);
  font-size: 0.6875rem;
  font-weight: 700;
  line-height: 1.3;
  letter-spacing: 0.02em;
  border: 1px solid transparent;
  white-space: nowrap;
}

.z-badge--accent {
  background: rgba(var(--color-accent-comma), 0.14);
  color: var(--color-accent-bright);
  border-color: rgba(var(--color-accent-comma), 0.34);
}

.z-badge--neutral {
  background: rgb(var(--color-btn-secondary-rgb) / 0.72);
  color: var(--color-text-secondary);
  border-color: rgb(var(--color-border-rgb) / 0.7);
}

.z-badge--success {
  background: rgba(16, 185, 129, 0.14);
  color: #34d399;
  border-color: rgba(16, 185, 129, 0.35);
}

.z-badge--warning {
  background: rgba(245, 158, 11, 0.14);
  color: #fbbf24;
  border-color: rgba(245, 158, 11, 0.35);
}

.z-badge--danger {
  background: rgba(239, 68, 68, 0.14);
  color: #f87171;
  border-color: rgba(239, 68, 68, 0.35);
}
</style>

<script setup lang="ts">
withDefaults(
  defineProps<{
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
    size?: 'sm' | 'md' | 'lg';
    loading?: boolean;
    disabled?: boolean;
    type?: 'button' | 'submit' | 'reset';
  }>(),
  {
    variant: 'primary',
    size: 'md',
    loading: false,
    disabled: false,
    type: 'button',
  }
);
</script>

<template>
  <button
    :type="type"
    :disabled="disabled || loading"
    class="z-btn-base"
    :class="[`z-btn--${variant}`, `z-btn--${size}`]"
  >
    <span
      v-if="loading"
      class="w-3.5 h-3.5 rounded-full border-2 border-current border-t-transparent animate-spin shrink-0"
      aria-hidden="true"
    ></span>
    <slot />
  </button>
</template>

<style scoped>
.z-btn-base {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.45rem;
  border-radius: var(--border-radius-btn);
  font-weight: 700;
  white-space: nowrap;
  cursor: pointer;
  user-select: none;
  transition: all 0.16s cubic-bezier(0.16, 1, 0.3, 1);
}

.z-btn-base:disabled {
  opacity: 0.48;
  cursor: not-allowed;
  pointer-events: none;
}

.z-btn-base:active:not(:disabled) {
  transform: scale(0.97);
}

.z-btn--sm {
  font-size: 0.75rem;
  padding: 0.375rem 0.75rem;
  min-height: 32px;
}

.z-btn--md {
  font-size: 0.8125rem;
  padding: 0.5rem 1rem;
  min-height: 38px;
}

.z-btn--lg {
  font-size: 0.875rem;
  padding: 0.625rem 1.25rem;
  min-height: 44px;
}

.z-btn--primary {
  background: linear-gradient(
    135deg,
    var(--color-accent-bright) 0%,
    var(--color-accent) 50%,
    var(--color-accent-deep) 100%
  );
  color: var(--color-accent-ink);
  border: 1px solid rgba(255, 255, 255, 0.28);
  box-shadow: 0 4px 16px var(--color-accent-glow);
}
.z-btn--primary:hover:not(:disabled) {
  filter: brightness(1.08);
  transform: translateY(-1px);
  box-shadow: 0 6px 22px var(--color-accent-glow-strong);
}

.z-btn--secondary {
  background: rgb(var(--color-btn-secondary-rgb) / 0.78);
  color: var(--color-text-primary);
  border: 1px solid rgb(var(--color-border-rgb) / 0.75);
}
.z-btn--secondary:hover:not(:disabled) {
  border-color: var(--color-accent-border);
  box-shadow: 0 0 12px var(--color-accent-glow);
}

.z-btn--ghost {
  background: transparent;
  color: var(--color-text-secondary);
  border: 1px solid transparent;
}
.z-btn--ghost:hover:not(:disabled) {
  background: rgb(var(--color-btn-secondary-rgb) / 0.55);
  border-color: rgb(var(--color-border-rgb) / 0.55);
  color: var(--color-text-primary);
}

.z-btn--danger {
  background: rgba(239, 68, 68, 0.16);
  color: #fca5a5;
  border: 1px solid rgba(239, 68, 68, 0.42);
}
.z-btn--danger:hover:not(:disabled) {
  background: rgba(239, 68, 68, 0.28);
  border-color: #ef4444;
  color: #ffffff;
  box-shadow: 0 0 14px rgba(239, 68, 68, 0.35);
}
</style>

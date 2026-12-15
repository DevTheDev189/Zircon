<script setup lang="ts">
withDefaults(
  defineProps<{
    elevated?: boolean;
    interactive?: boolean;
    padding?: 'none' | 'sm' | 'md' | 'lg';
  }>(),
  {
    elevated: false,
    interactive: false,
    padding: 'md',
  }
);
</script>

<template>
  <div
    :class="[
      elevated ? 'z-glass-panel-elevated' : 'z-card',
      interactive ? 'cursor-pointer hover:border-accent/60 hover:-translate-y-0.5' : '',
      padding === 'none' ? 'p-0' : padding === 'sm' ? 'p-3' : padding === 'lg' ? 'p-6' : 'p-4 sm:p-5',
    ]"
  >
    <slot />
  </div>
</template>

<script setup lang="ts">
withDefaults(
  defineProps<{
    open: boolean;
    title?: string;
    maxWidth?: string;
  }>(),
  {
    title: '',
    maxWidth: 'max-w-lg',
  }
);

const emit = defineEmits<{
  (e: 'close'): void;
}>();
</script>

<template>
  <Teleport to="body">
    <Transition name="z-modal-fade">
      <div
        v-if="open"
        class="fixed inset-0 z-50 flex items-end sm:items-center justify-center bg-black/75 backdrop-blur-md p-0 sm:p-4"
        @click.self="emit('close')"
      >
        <div
          class="z-glass-panel-elevated w-full max-h-[90dvh] flex flex-col overflow-hidden rounded-t-2xl sm:rounded-2xl"
          :class="maxWidth"
        >
          <div
            v-if="title || $slots.header"
            class="flex items-center justify-between gap-3 px-5 py-4 border-b border-[var(--color-border-subtle)] shrink-0"
          >
            <slot name="header">
              <h3 class="text-base font-bold text-[var(--color-text-primary)]">{{ title }}</h3>
            </slot>
            <button
              type="button"
              class="w-8 h-8 rounded-lg flex items-center justify-center text-[var(--color-text-muted)] hover:text-[var(--color-text-primary)] hover:bg-white/10 transition-colors cursor-pointer"
              aria-label="Close"
              @click="emit('close')"
            >
              ✕
            </button>
          </div>
          <div class="p-5 overflow-y-auto flex-1 min-h-0">
            <slot />
          </div>
          <div
            v-if="$slots.footer"
            class="px-5 py-3.5 border-t border-[var(--color-border-subtle)] flex items-center justify-end gap-2.5 shrink-0"
          >
            <slot name="footer" />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.z-modal-fade-enter-active,
.z-modal-fade-leave-active {
  transition: opacity 0.2s cubic-bezier(0.16, 1, 0.3, 1);
}
.z-modal-fade-enter-from,
.z-modal-fade-leave-to {
  opacity: 0;
}
</style>

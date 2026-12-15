<script setup lang="ts">
withDefaults(
  defineProps<{
    open: boolean;
    side?: 'left' | 'right';
    title?: string;
  }>(),
  {
    side: 'left',
    title: '',
  }
);

const emit = defineEmits<{
  (e: 'close'): void;
}>();
</script>

<template>
  <Teleport to="body">
    <Transition :name="`z-drawer-${side}`">
      <div
        v-if="open"
        class="fixed inset-0 z-50 flex bg-black/70 backdrop-blur-sm"
        :class="side === 'right' ? 'justify-end' : 'justify-start'"
        @click.self="emit('close')"
      >
        <aside
          class="z-drawer-panel z-glass-panel-elevated h-full w-72 max-w-[85vw] flex flex-col rounded-none"
          :class="side === 'left' ? 'rounded-r-2xl' : 'rounded-l-2xl'"
        >
          <div
            class="flex items-center justify-between gap-3 px-4 py-3.5 border-b border-[var(--color-border-subtle)] shrink-0"
          >
            <slot name="header">
              <span class="text-sm font-bold text-[var(--color-text-primary)]">{{ title }}</span>
            </slot>
            <button
              type="button"
              class="w-8 h-8 rounded-lg flex items-center justify-center text-[var(--color-text-muted)] hover:text-[var(--color-text-primary)] hover:bg-white/10 cursor-pointer"
              aria-label="Close drawer"
              @click="emit('close')"
            >
              ✕
            </button>
          </div>
          <div class="flex-1 min-h-0 overflow-y-auto p-4">
            <slot />
          </div>
        </aside>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.z-drawer-left-enter-active,
.z-drawer-left-leave-active,
.z-drawer-right-enter-active,
.z-drawer-right-leave-active {
  transition: opacity 0.24s cubic-bezier(0.16, 1, 0.3, 1);
}

.z-drawer-left-enter-active .z-drawer-panel,
.z-drawer-left-leave-active .z-drawer-panel,
.z-drawer-right-enter-active .z-drawer-panel,
.z-drawer-right-leave-active .z-drawer-panel {
  transition: transform 0.28s cubic-bezier(0.16, 1, 0.3, 1);
}

.z-drawer-left-enter-from,
.z-drawer-left-leave-to,
.z-drawer-right-enter-from,
.z-drawer-right-leave-to {
  opacity: 0;
}

.z-drawer-left-enter-from .z-drawer-panel,
.z-drawer-left-leave-to .z-drawer-panel {
  transform: translateX(-100%);
}

.z-drawer-right-enter-from .z-drawer-panel,
.z-drawer-right-leave-to .z-drawer-panel {
  transform: translateX(100%);
}
</style>

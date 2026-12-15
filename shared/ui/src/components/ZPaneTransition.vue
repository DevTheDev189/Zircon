<script setup lang="ts">
withDefaults(
  defineProps<{
    direction?: 'forward' | 'back';
  }>(),
  {
    direction: 'forward',
  }
);
</script>

<template>
  <div class="z-pane-stage">
    <Transition :name="direction === 'forward' ? 'z-pane-forward' : 'z-pane-back'" mode="out-in">
      <slot />
    </Transition>
  </div>
</template>

<style scoped>
/* Spatial forward/back card slide inspired by DexPad App.vue */
.z-pane-stage {
  position: relative;
  width: 100%;
  height: 100%;
  min-height: 0;
  overflow: hidden;
}

.z-pane-forward-enter-active,
.z-pane-back-enter-active {
  transition: transform 0.28s cubic-bezier(0.16, 1, 0.3, 1), opacity 0.22s ease;
}

.z-pane-forward-leave-active,
.z-pane-back-leave-active {
  transition: transform 0.24s cubic-bezier(0.32, 0.72, 0, 1), opacity 0.2s ease;
  pointer-events: none;
}

.z-pane-forward-enter-from {
  transform: translateX(48px);
  opacity: 0;
}
.z-pane-forward-leave-to {
  transform: translateX(-48px);
  opacity: 0;
}

.z-pane-back-enter-from {
  transform: translateX(-48px);
  opacity: 0;
}
.z-pane-back-leave-to {
  transform: translateX(48px);
  opacity: 0;
}
</style>

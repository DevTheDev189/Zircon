<script setup lang="ts">
defineProps<{
  active: boolean;
}>();
</script>

<template>
  <Transition name="z-stage-drop">
    <div v-if="active" class="z-stage-overlay">
      <slot />
    </div>
  </Transition>
</template>

<style scoped>
/* Stage drop-down entrance from DexPad App.vue, tuned to snappy Zircon timing */
.z-stage-overlay {
  position: absolute;
  inset: 0;
  z-index: 25;
  display: flex;
  align-items: stretch;
  justify-content: center;
}

.z-stage-drop-enter-active {
  transition: transform 0.34s cubic-bezier(0.16, 1, 0.3, 1), opacity 0.24s ease;
}

.z-stage-drop-leave-active {
  transition: transform 0.28s cubic-bezier(0.32, 0.72, 0, 1), opacity 0.22s ease;
  pointer-events: none;
}

.z-stage-drop-enter-from,
.z-stage-drop-leave-to {
  transform: translateY(-36px);
  opacity: 0;
}
</style>

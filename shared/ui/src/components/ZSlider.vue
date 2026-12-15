<script setup lang="ts">
import { computed } from 'vue';

const props = withDefaults(
  defineProps<{
    modelValue: number;
    min: number;
    max: number;
    step?: number;
    disabled?: boolean;
    formatValue?: (value: number) => string;
  }>(),
  {
    step: 1,
    disabled: false,
  }
);

const emit = defineEmits<{
  (e: 'update:modelValue', value: number): void;
}>();

const fillPercent = computed(() => {
  const span = props.max - props.min;
  if (span <= 0) return 0;
  return Math.max(0, Math.min(100, ((props.modelValue - props.min) / span) * 100));
});

function handleInput(e: Event) {
  const val = parseFloat((e.target as HTMLInputElement).value);
  if (!Number.isNaN(val)) {
    emit('update:modelValue', val);
  }
}
</script>

<template>
  <div class="z-slider-row">
    <div class="z-slider-wrap" :class="{ 'is-disabled': disabled }">
      <div class="z-slider-rail">
        <div class="z-slider-fill" :style="{ width: `${fillPercent}%` }"></div>
      </div>
      <div class="z-slider-thumb" :style="{ left: `${fillPercent}%` }"></div>
      <input
        type="range"
        class="z-slider-native"
        :min="min"
        :max="max"
        :step="step"
        :value="modelValue"
        :disabled="disabled"
        @input="handleInput"
      />
    </div>
    <span v-if="formatValue" class="z-slider-value">{{ formatValue(modelValue) }}</span>
  </div>
</template>

<style scoped>
/* Ported from DexPad GlassSlider.vue, wired to Zircon accent tokens */
.z-slider-row {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
}

.z-slider-value {
  flex-shrink: 0;
  min-width: 3.25rem;
  text-align: right;
  font-size: 12px;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  color: var(--color-accent-bright, #5eead4);
}

.z-slider-wrap {
  position: relative;
  flex: 1;
  width: 100%;
  height: 24px;
  display: flex;
  align-items: center;
  user-select: none;
}

.z-slider-wrap.is-disabled {
  opacity: 0.45;
  pointer-events: none;
}

.z-slider-rail {
  position: relative;
  width: 100%;
  height: 10px;
  border-radius: 9999px;
  background: var(--range-rail-bg, rgba(255, 255, 255, 0.14));
  border: 1px solid var(--color-border-subtle);
  box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.18);
  overflow: hidden;
  pointer-events: none;
}

.z-slider-fill {
  height: 100%;
  border-radius: 9999px;
  background: var(--selected-surface);
  border-right: 1.5px solid var(--color-accent);
  box-shadow: inset 0 1px 1px rgba(255, 255, 255, 0.32);
  transition: width 0.04s linear;
}

.z-slider-thumb {
  position: absolute;
  top: 50%;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  transform: translate(-50%, -50%);
  background: #ffffff;
  border: 2px solid var(--color-accent);
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.28), 0 0 0 1px rgba(var(--color-accent-comma), 0.25);
  pointer-events: none;
  transition: transform 0.15s cubic-bezier(0.16, 1, 0.3, 1), box-shadow 0.15s ease;
}

.z-slider-wrap:hover .z-slider-thumb,
.z-slider-native:focus-visible ~ .z-slider-thumb,
.z-slider-wrap:active .z-slider-thumb {
  transform: translate(-50%, -50%) scale(1.14);
  box-shadow: 0 3px 10px rgba(0, 0, 0, 0.32), 0 0 14px var(--color-accent-glow);
}

.z-slider-native {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  margin: 0;
  opacity: 0;
  cursor: pointer;
  z-index: 2;
}
</style>

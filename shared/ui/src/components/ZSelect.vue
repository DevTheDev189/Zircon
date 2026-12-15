<script setup lang="ts">
export interface SelectOption {
  value: string | number;
  label: string;
}

withDefaults(
  defineProps<{
    modelValue: string | number;
    options: SelectOption[];
    disabled?: boolean;
  }>(),
  {
    disabled: false,
  }
);

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void;
}>();
</script>

<template>
  <div class="relative w-full">
    <select
      :value="modelValue"
      :disabled="disabled"
      class="z-select-control"
      @change="emit('update:modelValue', ($event.target as HTMLSelectElement).value)"
    >
      <option v-for="opt in options" :key="String(opt.value)" :value="opt.value">
        {{ opt.label }}
      </option>
    </select>
    <svg
      class="w-4 h-4 absolute right-3 top-1/2 -translate-y-1/2 text-[var(--color-text-muted)] pointer-events-none"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
    >
      <polyline points="6 9 12 15 18 9" />
    </svg>
  </div>
</template>

<style scoped>
.z-select-control {
  width: 100%;
  min-height: 38px;
  padding: 0.45rem 2.25rem 0.45rem 0.75rem;
  appearance: none;
  -webkit-appearance: none;
  border-radius: var(--border-radius-input);
  background: rgb(var(--color-well-rgb) / 0.86);
  border: 1px solid rgb(var(--color-border-rgb) / 0.8);
  color: var(--color-text-primary);
  font-size: 0.8125rem;
  cursor: pointer;
  transition: border-color 0.16s ease, box-shadow 0.16s ease;
}

.z-select-control option {
  background-color: var(--color-card);
  color: var(--color-text-primary);
}

.z-select-control:hover:not(:disabled) {
  border-color: var(--color-accent-border);
}

.z-select-control:focus {
  outline: none;
  border-color: var(--color-accent);
  box-shadow: 0 0 0 2px var(--color-accent-focus);
}
</style>

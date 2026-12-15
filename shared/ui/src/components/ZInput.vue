<script setup lang="ts">
withDefaults(
  defineProps<{
    modelValue: string | number;
    placeholder?: string;
    type?: string;
    disabled?: boolean;
  }>(),
  {
    placeholder: '',
    type: 'text',
    disabled: false,
  }
);

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void;
}>();
</script>

<template>
  <input
    :type="type"
    :value="modelValue"
    :placeholder="placeholder"
    :disabled="disabled"
    class="z-input-control"
    @input="emit('update:modelValue', ($event.target as HTMLInputElement).value)"
  />
</template>

<style scoped>
.z-input-control {
  width: 100%;
  min-height: 38px;
  padding: 0.45rem 0.75rem;
  border-radius: var(--border-radius-input);
  background: rgb(var(--color-well-rgb) / 0.86);
  border: 1px solid rgb(var(--color-border-rgb) / 0.8);
  color: var(--color-text-primary);
  font-size: 0.8125rem;
  box-shadow: inset 0 1.5px 4px rgba(0, 0, 0, 0.25);
  transition: border-color 0.16s ease, box-shadow 0.16s ease, background-color 0.16s ease;
}

.z-input-control::placeholder {
  color: var(--color-text-muted);
}

.z-input-control:hover:not(:disabled) {
  border-color: var(--color-accent-border);
}

.z-input-control:focus {
  outline: none;
  border-color: var(--color-accent);
  background: rgb(var(--color-card-rgb) / 0.96);
  box-shadow: 0 0 0 2px var(--color-accent-focus);
}

.z-input-control:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>

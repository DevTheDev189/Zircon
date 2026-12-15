<script setup lang="ts">
import { ref, watch } from 'vue';
import { ZButton, ZInput } from '@zircon/ui';
import { useAlerts } from '../composables/useAlerts';

const { currentDialog, resolveDialog } = useAlerts();
const promptValue = ref('');

watch(currentDialog, (val) => {
  if (val?.kind === 'prompt') {
    promptValue.value = val.defaultValue ?? '';
  }
});

function onConfirm() {
  if (!currentDialog.value) return;
  if (currentDialog.value.kind === 'prompt') {
    resolveDialog(promptValue.value);
  } else {
    resolveDialog(true);
  }
}

function onCancel() {
  if (!currentDialog.value) return;
  if (currentDialog.value.kind === 'prompt') {
    resolveDialog(null);
  } else {
    resolveDialog(false);
  }
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="currentDialog"
      class="z-modal-backdrop fixed inset-0 z-[100000] flex items-end sm:items-center justify-center p-4"
      role="dialog"
      aria-modal="true"
      @click.self="currentDialog.kind === 'alert' ? onConfirm() : onCancel()"
    >
      <div
        class="z-modal-dialog relative w-full max-w-md rounded-2xl p-6 text-center flex flex-col items-center gap-4 overflow-hidden"
        :class="{
          'border-rose-500/40': currentDialog.type === 'error',
          'border-emerald-500/40': currentDialog.type === 'success',
        }"
      >
        <div
          class="w-12 h-12 rounded-2xl flex items-center justify-center border"
          :class="
            currentDialog.type === 'error'
              ? 'bg-rose-500/15 border-rose-500/35 text-rose-400'
              : currentDialog.type === 'success'
                ? 'bg-emerald-500/15 border-emerald-500/35 text-emerald-400'
                : 'bg-[var(--color-accent-focus)] border-[var(--color-accent-border)] text-[var(--color-accent)]'
          "
        >
          <svg v-if="currentDialog.type === 'error'" class="w-6 h-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
            <circle cx="12" cy="12" r="10" />
            <line x1="12" y1="8" x2="12" y2="12" />
            <line x1="12" y1="16" x2="12.01" y2="16" />
          </svg>
          <svg v-else-if="currentDialog.type === 'success'" class="w-6 h-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
            <path d="M22 11.08V12a10 10 0 1 1-5.93-9.14" />
            <polyline points="22 4 12 14.01 9 11.01" />
          </svg>
          <svg v-else class="w-6 h-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2">
            <circle cx="12" cy="12" r="10" />
            <line x1="12" y1="16" x2="12" y2="12" />
            <line x1="12" y1="8" x2="12.01" y2="8" />
          </svg>
        </div>

        <div>
          <p class="text-[11px] font-bold uppercase tracking-widest text-slate-400">
            {{ currentDialog.subtitle }}
          </p>
          <h3 class="text-lg font-extrabold text-white mt-0.5">{{ currentDialog.title }}</h3>
        </div>

        <p class="text-sm text-slate-300 whitespace-pre-wrap break-words leading-relaxed">
          {{ currentDialog.message }}
        </p>

        <ZInput
          v-if="currentDialog.kind === 'prompt'"
          v-model="promptValue"
          class="w-full"
          autofocus
          @keydown.enter="onConfirm"
        />

        <div class="w-full flex items-center gap-2.5 pt-1">
          <ZButton
            v-if="currentDialog.kind !== 'alert'"
            variant="ghost"
            class="flex-1"
            @click="onCancel"
          >
            {{ currentDialog.cancelText }}
          </ZButton>
          <ZButton
            variant="primary"
            class="flex-1 z-btn-accent"
            @click="onConfirm"
          >
            {{ currentDialog.buttonText }}
          </ZButton>
        </div>
      </div>
    </div>
  </Teleport>
</template>

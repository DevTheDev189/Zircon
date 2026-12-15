<script setup lang="ts">
import { onMounted, ref } from 'vue';

const props = withDefaults(
  defineProps<{
    url?: string;
    storageKey?: string;
    label?: string;
  }>(),
  {
    url: 'https://discord.gg/vR3DAT9cp',
    storageKey: 'zircon.discordPillDismissed',
    label: 'Discord',
  }
);

const dismissed = ref(false);

onMounted(() => {
  try {
    dismissed.value = localStorage.getItem(props.storageKey) === '1';
  } catch {
    /* ignore storage errors */
  }
});

function dismiss() {
  dismissed.value = true;
  try {
    localStorage.setItem(props.storageKey, '1');
  } catch {
    /* ignore storage errors */
  }
}
</script>

<template>
  <div
    v-if="!dismissed"
    class="z-discord-pill inline-flex items-center gap-1.5 rounded-full border border-white/15 bg-[#5865F2]/20 hover:bg-[#5865F2]/30 backdrop-blur-md pl-2.5 pr-1.5 py-1 text-xs font-semibold text-slate-100 transition-colors shrink-0"
  >
    <a
      :href="url"
      target="_blank"
      rel="noopener noreferrer"
      class="inline-flex items-center gap-1.5 text-slate-100 hover:text-white no-underline"
      title="Join the Zircon Discord community"
    >
      <svg class="w-3.5 h-3.5 text-[#8ea1e1] shrink-0" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
        <path d="M20.317 4.37a19.791 19.791 0 0 0-4.885-1.515.074.074 0 0 0-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 0 0-5.487 0 12.64 12.64 0 0 0-.617-1.25.077.077 0 0 0-.079-.037A19.736 19.736 0 0 0 3.677 4.37a.07.07 0 0 0-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 0 0 .031.057 19.9 19.9 0 0 0 5.993 3.03.078.078 0 0 0 .084-.028c.462-.63.874-1.295 1.226-1.994.021-.041.001-.09-.041-.106a13.107 13.107 0 0 1-1.872-.892.077.077 0 0 1-.008-.128 10.2 10.2 0 0 0 .372-.292.074.074 0 0 1 .077-.01c3.928 1.793 8.18 1.793 12.061 0a.074.074 0 0 1 .078.01c.12.098.246.198.373.292a.077.077 0 0 1-.006.127 12.299 12.299 0 0 1-1.873.892.077.077 0 0 0-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 0 0 .084.028 19.839 19.839 0 0 0 6.002-3.03.077.077 0 0 0 .032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 0 0-.031-.028ZM8.02 15.33c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.956-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.956 2.418-2.157 2.418Zm7.975 0c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.955-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.946 2.418-2.157 2.418Z" />
      </svg>
      <span>{{ label }}</span>
    </a>
    <button
      type="button"
      class="ml-0.5 rounded-full p-0.5 text-slate-300/80 hover:text-white hover:bg-white/15 transition-colors cursor-pointer"
      title="Dismiss permanently"
      aria-label="Dismiss Discord link"
      @click="dismiss"
    >
      <svg class="w-3 h-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round">
        <line x1="18" y1="6" x2="6" y2="18" />
        <line x1="6" y1="6" x2="18" y2="18" />
      </svg>
    </button>
  </div>
</template>

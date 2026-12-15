<template>
  <div
    class="group relative z-card p-0 flex flex-col transition-all duration-300 hover:border-accent/45 hover:-translate-y-0.5 hover:shadow-[0_14px_30px_-8px_rgba(0,0,0,0.5),0_0_22px_-6px_var(--color-accent-glow)] cursor-pointer"
    :class="[
      activeDropdown ? 'z-30 overflow-visible' : 'overflow-hidden',
      selected ? 'border-accent ring-1 ring-accent/55 shadow-[0_0_24px_-4px_var(--color-accent-glow)]' : ''
    ]"
    @click="$emit('select', instance)"
  >
    <!-- Top Zone: Unobstructed Instance Artwork / Procedural Accent Banner -->
    <div class="relative h-32 w-full overflow-hidden rounded-t-2xl shrink-0 bg-well/80">
      <img
        v-if="bannerUrl"
        :src="bannerUrl"
        class="w-full h-full object-cover transition-transform duration-500 ease-out group-hover:scale-105"
        :alt="instance.name || 'Instance Banner'"
      />
      <div
        v-else
        class="w-full h-full flex items-center justify-center relative"
        style="background: radial-gradient(circle at 20% 25%, rgba(var(--color-accent-comma), 0.34), transparent 60%), radial-gradient(circle at 82% 80%, rgba(var(--accent-skew-2-rgb, 99, 102, 241), 0.28), transparent 65%), rgb(var(--color-well-rgb) / 0.9);"
      >
        <span class="text-4xl font-black tracking-tight text-white/15 select-none">
          {{ (instance.name || 'MC').slice(0, 2).toUpperCase() }}
        </span>
      </div>

      <!-- Top-Left Loader Badge Pill -->
      <span
        class="absolute top-2.5 left-2.5 inline-flex items-center px-2.5 py-0.5 rounded-full text-[10px] font-bold uppercase tracking-wider font-mono bg-black/55 backdrop-blur-md border"
        :class="
          instance.modLoader?.type === 'fabric'
            ? 'text-sky-200 border-sky-400/40'
            : instance.modLoader?.type === 'neoforge'
            ? 'text-amber-200 border-amber-400/40'
            : instance.modLoader?.type === 'forge'
            ? 'text-orange-200 border-orange-400/40'
            : 'text-emerald-200 border-emerald-400/40'
        "
      >
        {{ instance.modLoader?.type || 'vanilla' }}
      </span>
    </div>

    <!-- Top-Right 3-dots Action Menu (anchored cleanly outside top clip when open) -->
    <div
      class="absolute top-2.5 right-2.5"
      :class="activeDropdown ? 'z-50' : 'z-20'"
      data-dropdown="card-menu"
      @click.stop
    >
      <button
        type="button"
        class="p-1.5 rounded-full bg-black/55 hover:bg-black/75 backdrop-blur-md border border-white/15 text-slate-300 hover:text-white transition-colors cursor-pointer"
        :title="$t('instance_card.options_tooltip')"
        @click="$emit('toggleDropdown', instance.id, $event)"
      >
        <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 5v.01M12 12v.01M12 19v.01M12 6a1 1 0 110-2 1 1 0 010 2zm0 7a1 1 0 110-2 1 1 0 010 2zm0 7a1 1 0 110-2 1 1 0 010 2z" />
        </svg>
      </button>

      <transition name="dropdown-pop">
        <div
          v-if="activeDropdown"
          class="z-popover-glass absolute right-0 top-full mt-1.5 w-52 rounded-2xl p-1.5 z-50 text-xs text-slate-200"
        >
          <div class="absolute top-0 inset-x-3 h-px bg-gradient-to-r from-transparent via-accent/50 to-transparent pointer-events-none"></div>

          <button
            class="w-full text-left px-2.5 py-1.5 rounded-xl hover:bg-white/10 border border-transparent hover:border-white/15 flex items-center gap-2.5 cursor-pointer transition-all duration-150 group"
            @click="$emit('clone', instance)"
          >
            <div class="w-6 h-6 rounded-lg bg-white/5 border border-white/12 flex items-center justify-center text-slate-300 group-hover:text-accent-bright group-hover:border-accent/35 group-hover:scale-105 transition-all shrink-0">
              <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
              </svg>
            </div>
            <span class="font-semibold text-white transition-colors">{{ $t('instance_card.clone') }}</span>
          </button>

          <button
            class="w-full text-left px-2.5 py-1.5 rounded-xl hover:bg-white/10 border border-transparent hover:border-white/15 flex items-center gap-2.5 cursor-pointer transition-all duration-150 group"
            @click="$emit('openFolder', instance)"
          >
            <div class="w-6 h-6 rounded-lg bg-white/5 border border-white/12 flex items-center justify-center text-slate-300 group-hover:text-accent-bright group-hover:border-accent/35 group-hover:scale-105 transition-all shrink-0">
              <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" />
              </svg>
            </div>
            <span class="font-semibold text-white transition-colors">{{ $t('instance_card.open_folder') }}</span>
          </button>

          <button
            class="w-full text-left px-2.5 py-1.5 rounded-xl hover:bg-white/10 border border-transparent hover:border-white/15 flex items-center gap-2.5 cursor-pointer transition-all duration-150 group"
            @click="$emit('exportMrpack', instance)"
          >
            <div class="w-6 h-6 rounded-lg bg-white/5 border border-white/12 flex items-center justify-center text-slate-300 group-hover:text-accent-bright group-hover:border-accent/35 group-hover:scale-105 transition-all shrink-0">
              <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
              </svg>
            </div>
            <span class="font-semibold text-white transition-colors">{{ $t('instance_card.export_mrpack') }}</span>
          </button>

          <div class="h-px bg-gradient-to-r from-transparent via-white/10 to-transparent my-1 mx-2"></div>

          <button
            class="w-full text-left px-2.5 py-1.5 rounded-xl hover:bg-red-500/15 border border-transparent hover:border-red-500/30 text-red-400 hover:text-red-300 flex items-center gap-2.5 cursor-pointer transition-all duration-150 group"
            @click="$emit('delete', instance)"
          >
            <div class="w-6 h-6 rounded-lg bg-red-500/10 border border-red-500/25 flex items-center justify-center text-red-400 group-hover:text-red-300 group-hover:bg-red-500/20 group-hover:scale-105 transition-all shrink-0">
              <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
              </svg>
            </div>
            <span class="font-semibold text-red-400 group-hover:text-red-200 transition-colors">{{ $t('instance_card.delete') }}</span>
          </button>
        </div>
      </transition>
    </div>

    <!-- Bottom Zone: Frosted Glass Details & Actions (cohesive with Server cards) -->
    <div class="p-3.5 flex flex-col justify-between gap-3 flex-1">
      <div class="flex items-start gap-3 min-w-0">
        <div class="w-10 h-10 rounded-xl bg-well/75 border border-white/15 overflow-hidden flex items-center justify-center shrink-0">
          <img v-if="iconUrl" :src="iconUrl" class="w-full h-full object-cover" alt="Icon" />
          <div
            v-else
            class="w-full h-full bg-gradient-to-br from-accent-bright via-accent to-accent-deep text-accent-ink font-black flex items-center justify-center text-base"
          >
            {{ (instance.name || 'M').charAt(0).toUpperCase() }}
          </div>
        </div>

        <div class="min-w-0 flex-1">
          <h3 class="text-sm font-bold text-white truncate" :title="instance.name">
            {{ instance.name }}
          </h3>
          <p class="text-[11px] font-mono text-slate-400 truncate mt-0.5">
            MC {{ instance.minecraftVersion }} · {{ instance.lastPlayed ? formatRelativeTime(instance.lastPlayed) : $t('instance_card.never_played') }}
          </p>
        </div>
      </div>

      <!-- Card Footer Actions -->
      <div class="flex items-center justify-between gap-2 pt-2.5 border-t border-white/10">
        <button
          type="button"
          class="px-2.5 py-1.5 rounded-xl border border-white/12 bg-white/5 hover:border-white/25 hover:bg-white/10 text-slate-300 hover:text-white transition-all text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
          :title="$t('instance_card.manage_tooltip')"
          @click.stop="$emit('manage', instance)"
        >
          <svg class="w-3.5 h-3.5 text-accent-bright" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
            <path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
          </svg>
          <span>{{ $t('instance_card.manage') }}</span>
        </button>

        <button
          type="button"
          class="z-btn-accent px-4 py-1.5 rounded-xl text-xs font-bold flex items-center gap-1.5 shadow-sm transition-all cursor-pointer"
          :disabled="launching && selected"
          @click.stop="$emit('play', instance)"
        >
          <svg class="w-3.5 h-3.5 fill-current" viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>
          <span>{{ $t('instance_card.play') }}</span>
        </button>
      </div>
    </div>
  </div>
</template>

<script setup>
defineProps({
  instance: {
    type: Object,
    required: true,
  },
  selected: {
    type: Boolean,
    default: false,
  },
  bannerUrl: {
    type: String,
    default: '',
  },
  iconUrl: {
    type: String,
    default: '',
  },
  activeDropdown: {
    type: Boolean,
    default: false,
  },
  launching: {
    type: Boolean,
    default: false,
  },
  formatRelativeTime: {
    type: Function,
    default: (ts) => ts,
  },
});

defineEmits([
  'select',
  'play',
  'manage',
  'toggleDropdown',
  'clone',
  'openFolder',
  'exportMrpack',
  'installCinematic',
  'delete',
]);
</script>

<template>
  <Transition name="z-stage-overlay">
    <div
      v-if="visible"
      class="fixed inset-0 z-50 flex items-center justify-center bg-bg/45 backdrop-blur-md px-4 py-6 overflow-y-auto select-none"
      role="dialog"
      aria-modal="true"
      aria-labelledby="launch-dialog-title"
    >
      <!-- Server Background Banner (Cinematic blurred backdrop) -->
      <div
        v-if="bannerSource"
        class="absolute inset-0 overflow-hidden pointer-events-none select-none z-0"
      >
        <img
          :src="bannerSource"
          alt=""
          class="w-full h-full object-cover scale-110 blur-3xl saturate-[1.45] brightness-[0.36] transition-all duration-700 ease-out"
          @error="onBannerLoadError"
        />
        <!-- Soft Theme Vignette so animated background or artwork bleeds cleanly -->
        <div
          class="absolute inset-0"
          style="background: radial-gradient(circle at 50% 45%, rgb(var(--color-bg-rgb) / 0.25) 0%, rgb(var(--color-bg-rgb) / 0.78) 85%);"
        />
      </div>

      <!-- Ambient Theme-Harmonic Glow Orbs -->
      <div
        class="absolute -top-28 -left-28 w-96 h-96 rounded-full blur-3xl pointer-events-none z-0 opacity-25"
        style="background: rgb(var(--color-accent-comma));"
      />
      <div
        class="absolute -bottom-28 -right-28 w-96 h-96 rounded-full blur-3xl pointer-events-none z-0 opacity-20"
        style="background: rgb(var(--accent-skew-2-rgb, var(--color-accent-comma)));"
      />

      <!-- Main Launch Card with Dynamic Dual-Pane Width & Spatial Stage Drop -->
      <div
        class="z-stage-card z-card relative z-10 w-full overflow-hidden rounded-3xl p-6 sm:p-7 transition-[max-width] duration-500 ease-[cubic-bezier(0.16,1,0.3,1)]"
        :class="show2048 ? 'max-w-[940px]' : 'max-w-[620px]'"
      >
        <!-- Top Animated Holographic Accent Line (Theme-Unified) -->
        <div
          class="absolute inset-x-0 top-0 h-[3px] animate-shimmer"
          style="background: linear-gradient(90deg, var(--color-accent) 0%, rgb(var(--accent-skew-1-rgb, 45 212 191)) 50%, rgb(var(--accent-skew-2-rgb, 99 102 241)) 100%);"
        />

        <!-- PRE-LAUNCH PROMPTS FULL-CARD OVERLAY -->
        <Transition name="z-stage-overlay">
          <div
            v-if="promptStep"
            class="absolute inset-0 z-30 flex items-center justify-center p-6 bg-bg/75 backdrop-blur-xl rounded-3xl"
          >
            <!-- Step 1: Server Resource Packs Prompt -->
            <div
              v-if="promptStep === 'packs'"
              class="z-stage-card z-modal-dialog w-full max-w-lg rounded-2xl p-6 flex flex-col gap-4"
            >
              <div class="flex items-center justify-between border-b border-white/10 pb-3">
                <div class="flex items-center gap-3">
                  <div class="w-9 h-9 rounded-xl bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright">
                    <svg class="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />
                    </svg>
                  </div>
                  <div>
                    <div class="flex items-center gap-2">
                      <h3 class="text-sm font-bold text-white">{{ $t('server_packs_modal.title') }}</h3>
                      <span v-if="hasShaderPrompt" class="text-[9px] uppercase font-black px-2 py-0.5 rounded-full bg-accent/15 text-accent-bright border border-accent/35">Step 1 of 2</span>
                    </div>
                    <p class="text-[11px] text-slate-400">{{ $t('server_packs_modal.subtitle') }}</p>
                  </div>
                </div>
              </div>

              <!-- Pack list -->
              <div class="max-h-[200px] overflow-y-auto flex flex-col gap-2 pr-1">
                <div
                  v-for="pack in (serverPacksPrompt?.packs || [])"
                  :key="pack.filename"
                  class="p-3 rounded-xl bg-well/55 border border-white/10 flex items-center justify-between gap-3"
                >
                  <div class="min-w-0">
                    <div class="text-xs font-bold text-slate-100 truncate">{{ pack.title || pack.filename }}</div>
                    <div class="text-[10px] text-slate-400 truncate">{{ pack.description || pack.filename }}</div>
                  </div>
                  <div class="flex items-center gap-2 shrink-0">
                    <span class="text-[10px] font-mono font-bold uppercase" :class="packDecisions[pack.filename] ? 'text-accent-bright' : 'text-slate-500'">
                      {{ packDecisions[pack.filename] ? $t('server_packs_modal.accept') : $t('server_packs_modal.decline') }}
                    </span>
                    <button
                      type="button"
                      class="w-10 h-5 rounded-full transition-colors relative focus:outline-none cursor-pointer"
                      :class="packDecisions[pack.filename] ? 'bg-accent' : 'bg-well border border-white/15'"
                      @click="packDecisions[pack.filename] = !packDecisions[pack.filename]"
                    >
                      <span
                        class="block w-3.5 h-3.5 rounded-full bg-white transition-transform transform shadow-sm"
                        :class="packDecisions[pack.filename] ? 'translate-x-5' : 'translate-x-1'"
                      ></span>
                    </button>
                  </div>
                </div>
              </div>

              <!-- Remember Choice -->
              <label class="flex items-center gap-2 text-xs text-slate-300 cursor-pointer select-none">
                <input type="checkbox" v-model="rememberPacks" class="zircon-check" />
                <span class="text-[11px]">Remember my choice for this server</span>
              </label>

              <!-- Actions -->
              <div class="flex items-center justify-between pt-2 border-t border-white/10">
                <button
                  type="button"
                  class="text-xs text-slate-400 hover:text-white transition"
                  @click="declineAllPacks"
                >
                  {{ $t('server_packs_modal.decline_all') }}
                </button>
                <button
                  type="button"
                  class="z-btn-primary text-xs px-5 py-2 rounded-xl font-bold flex items-center gap-1.5"
                  @click="confirmPacksStep"
                >
                  <span>{{ hasShaderPrompt ? 'Next: Shaders →' : $t('server_packs_modal.accept_selection') }}</span>
                </button>
              </div>
            </div>

            <!-- Step 2 (or standalone): Shaders Prompt (Semantic Amber Alert on Smoked Glass) -->
            <div
              v-else-if="promptStep === 'shaders'"
              class="z-stage-card z-modal-dialog w-full max-w-lg rounded-2xl border-amber-400/45 p-6 text-amber-100"
            >
              <div class="flex items-center justify-between gap-2 mb-3 border-b border-amber-500/20 pb-3">
                <div class="flex items-center gap-3">
                  <div class="flex h-9 w-9 items-center justify-center rounded-xl bg-amber-500/20 text-amber-300 border border-amber-500/40">
                    <svg class="h-5 w-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 10V3L4 14h7v7l9-11h-7z" />
                    </svg>
                  </div>
                  <div>
                    <div class="flex items-center gap-2">
                      <h3 class="text-sm font-bold text-white">{{ $t('overlay.shader_recommended') }}</h3>
                      <span v-if="hasServerPacksPrompt" class="text-[9px] uppercase font-black px-2 py-0.5 rounded-full bg-amber-500/20 text-amber-300 border border-amber-500/30">Step 2 of 2</span>
                    </div>
                    <p class="text-[11px] text-amber-300/85">{{ $t('overlay.iris_oculus') }}</p>
                  </div>
                </div>
              </div>

              <div class="my-3 rounded-xl bg-well/60 border border-amber-500/25 p-3.5">
                <div class="flex items-center justify-between">
                  <span class="text-xs font-bold text-white">
                    {{ shaderPrompt?.shaderName || $t('overlay.iris_recommended_shaders') }}
                  </span>
                  <span v-if="shaderPrompt?.shaderAuthor" class="text-[10px] text-amber-300/80 font-medium">
                    {{ $t('mods.by_author', { author: shaderPrompt.shaderAuthor }) }}
                  </span>
                </div>
                <p class="mt-1.5 text-[11px] text-amber-100/80 leading-relaxed">
                  {{ $t('overlay.shader_desc') }}
                </p>
              </div>

              <!-- Remember Choice Toggle -->
              <label class="flex items-center gap-2.5 text-xs text-amber-200/90 cursor-pointer my-3 select-none">
                <input
                  type="checkbox"
                  v-model="rememberShaders"
                  class="zircon-check"
                />
                <span class="font-medium text-[11px]">{{ $t('overlay.remember_shaders') }}</span>
              </label>

              <!-- Actions -->
              <div class="flex items-center justify-end gap-2.5 mt-4 pt-3 border-t border-white/10">
                <button
                  type="button"
                  class="rounded-xl border border-white/15 bg-white/5 px-4 py-2 text-xs font-semibold text-slate-300 transition hover:bg-white/10 hover:text-white"
                  @click="confirmShaderStep(false)"
                >
                  {{ $t('overlay.play_without_shaders') }}
                </button>
                <button
                  type="button"
                  class="rounded-xl bg-gradient-to-r from-amber-500 via-amber-400 to-yellow-500 px-5 py-2 text-xs font-black text-slate-950 shadow-md shadow-amber-500/30 hover:brightness-110 active:scale-95 transition-all flex items-center gap-1.5"
                  @click="confirmShaderStep(true)"
                >
                  <svg class="h-3.5 w-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.2" d="M13 10V3L4 14h7v7l9-11h-7z" />
                  </svg>
                  <span>{{ $t('overlay.enable_shaders') }}</span>
                </button>
              </div>
            </div>
          </div>
        </Transition>

        <!-- Card Header Banner Specular Ambient Reflection -->
        <div
          v-if="bannerSource"
          class="absolute inset-x-0 top-0 h-28 overflow-hidden pointer-events-none opacity-30 z-0"
        >
          <img
            :src="bannerSource"
            alt=""
            class="w-full h-full object-cover blur-sm"
          />
          <div class="absolute inset-0 bg-gradient-to-b from-transparent via-card/65 to-card" />
        </div>

        <!-- Header: Branding, Title, Minigame Toggle, Stop/Close Actions -->
        <div class="relative z-10 flex items-center justify-between gap-4 mb-5 pb-4 border-b border-white/10">
          <div class="flex items-center gap-3.5 min-w-0 flex-1">
            <!-- Server or Launcher Icon -->
            <div class="relative shrink-0 flex h-11 w-11 items-center justify-center rounded-2xl bg-well/75 border border-white/15 shadow-inner">
              <img
                v-if="server?.icon || server?.iconUrl"
                :src="server?.icon || server?.iconUrl"
                class="h-7 w-7 object-contain rounded-lg"
                alt="Server Icon"
              />
              <svg
                v-else
                class="h-6 w-6 text-accent-bright"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8" d="M14 10l-2 1m0 0l-2-1m2 1v2.5M20 7l-2 1m2-1l-2-1m2 1v2.5M14 4l-2-1-2 1M4 7l2-1M4 7l2 1M4 7v2.5M12 21l-2-1m2 1l2-1m-2 1v-2.5M6 18l-2-1v-2.5M18 18l2-1v-2.5" />
              </svg>
              <span
                class="absolute -bottom-1 -right-1 h-3.5 w-3.5 rounded-full border-2 border-card"
                :class="running ? 'bg-emerald-400 shadow-[0_0_8px_#34d399]' : 'bg-accent animate-pulse shadow-[0_0_8px_var(--color-accent-glow)]'"
              />
            </div>

            <div class="min-w-0 flex-1">
              <div class="flex items-center gap-2">
                <img
                  :src="zirconTitle"
                  alt="Zircon"
                  class="h-5 w-auto max-w-[110px] select-none object-contain drop-shadow-[0_0_8px_var(--color-accent-glow)]"
                  draggable="false"
                />
                <span
                  class="inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[9px] font-bold uppercase tracking-wider"
                  :class="running
                    ? 'border-emerald-500/40 bg-emerald-500/15 text-emerald-300 shadow-[0_0_10px_rgba(52,211,153,0.2)]'
                    : 'border-accent/40 bg-accent/15 text-accent-bright shadow-[0_0_10px_var(--color-accent-glow)]'"
                >
                  <span
                    class="h-1.5 w-1.5 rounded-full"
                    :class="running ? 'bg-emerald-400' : 'bg-accent-bright animate-ping'"
                  />
                  {{ running ? $t('overlay.online') : $t('overlay.booting') }}
                </span>
              </div>
              <h2 id="launch-dialog-title" class="mt-0.5 text-base sm:text-lg font-extrabold tracking-tight text-white truncate">
                {{ server?.name || (running ? $t('overlay.game_running') : $t('overlay.starting_mc')) }}
              </h2>
              <p v-if="server?.address" class="text-[11px] font-mono text-accent-bright/85 truncate">
                {{ server.address }}
              </p>
            </div>
          </div>

          <!-- Header Actions -->
          <div class="flex items-center gap-2 shrink-0">
            <!-- 2048 Minigame Toggle Pill -->
            <button
              type="button"
              class="relative inline-flex items-center gap-1.5 rounded-xl border px-3 py-1.5 text-xs font-bold transition-all duration-200 cursor-pointer"
              :class="show2048
                ? 'border-accent/55 text-white'
                : 'border-white/12 bg-white/5 text-slate-300 hover:border-accent/45 hover:text-white hover:bg-white/10'"
              :style="show2048 ? { background: 'var(--selected-surface)', boxShadow: 'var(--selected-shadow)' } : undefined"
              :title="show2048 ? $t('overlay.minigame_title_show') : $t('overlay.minigame_title_play')"
              @click="toggle2048"
            >
              <svg class="h-3.5 w-3.5 text-accent-bright" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <rect x="2" y="6" width="20" height="12" rx="4" />
                <path d="M6 12h4m-2-2v4m7-2h.01m3-2h.01" stroke-linecap="round" />
              </svg>
              <span>{{ $t('overlay.minigame_2048') }}</span>
              <span
                v-if="!show2048"
                class="hidden sm:inline-block rounded-full bg-accent/20 px-1.5 py-0.2 text-[9px] font-black text-accent-bright border border-accent/35 uppercase"
              >
                {{ $t('overlay.play_badge') }}
              </span>
            </button>

            <!-- Live Console Drawer Toggle Button -->
            <button
              type="button"
              class="relative inline-flex items-center gap-1.5 rounded-xl border px-3 py-1.5 text-xs font-bold transition-all duration-200 cursor-pointer"
              :class="showConsole
                ? 'border-accent/55 text-white'
                : 'border-white/12 bg-white/5 text-slate-300 hover:border-accent/45 hover:text-white hover:bg-white/10'"
              :style="showConsole ? { background: 'var(--selected-surface)', boxShadow: 'var(--selected-shadow)' } : undefined"
              title="Toggle Live Console Output"
              @click="showConsole = !showConsole"
            >
              <svg class="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <polyline points="4 17 10 11 4 5" />
                <line x1="12" y1="19" x2="20" y2="19" />
              </svg>
              <span>Console</span>
              <span
                v-if="consoleLines.length > 0"
                class="rounded-full bg-white/10 px-1.5 py-0.2 text-[9px] font-mono font-bold text-slate-200 border border-white/15 tabular-nums"
              >
                {{ consoleLines.length }}
              </span>
            </button>

            <!-- Dismiss Error Button -->
            <button
              v-if="error"
              type="button"
              class="inline-flex items-center gap-1 rounded-xl border border-white/10 bg-white/5 px-3 py-1.5 text-xs font-semibold text-slate-300 transition hover:bg-white/10 hover:text-white"
              @click="$emit('close')"
            >
              {{ $t('overlay.dismiss') }}
            </button>

            <!-- Stop/Cancel Launch Button -->
            <button
              type="button"
              class="group inline-flex items-center gap-1.5 rounded-xl border border-rose-500/30 bg-rose-500/10 px-3 py-1.5 text-xs font-bold text-rose-300 transition-all hover:border-rose-500/60 hover:bg-rose-500/20 active:scale-95 shadow-sm"
              :title="$t('overlay.cancel_tooltip')"
              :disabled="stopping"
              @click="cancelLaunch"
            >
              <svg
                v-if="!stopping"
                class="h-3.5 w-3.5 transition-transform group-hover:scale-110"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <rect x="6" y="6" width="12" height="12" rx="2" stroke-width="2.2" />
              </svg>
              <svg
                v-else
                class="h-3.5 w-3.5 animate-spin text-rose-300"
                viewBox="0 0 24 24"
                fill="none"
              >
                <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="3" />
                <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
              </svg>
              <span>{{ stopping ? $t('overlay.stopping') : $t('overlay.stop') }}</span>
            </button>
          </div>
        </div>

        <!-- Card Body: Single column or Dual-Pane Grid with Animated 2048 Slide -->
        <div
          class="relative z-10 overflow-hidden transition-all duration-500 ease-[cubic-bezier(0.16,1,0.3,1)]"
          :class="show2048 ? 'grid grid-cols-1 md:grid-cols-12 gap-6 items-start' : 'flex flex-col'"
        >
          <!-- Left Column: Launch Sequence & Status -->
          <div :class="show2048 ? 'md:col-span-6 flex flex-col justify-between min-w-0' : 'flex flex-col min-w-0'">
            <!-- Launch Error State Banner -->
            <div
              v-if="error"
              class="mb-6 rounded-2xl border border-rose-500/45 bg-rose-950/45 p-4 text-rose-200 shadow-lg shadow-rose-950/30"
            >
              <div class="flex items-center gap-2 text-xs font-extrabold text-rose-400">
                <svg class="h-4 w-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                </svg>
                <span>{{ $t('overlay.launch_failed') }}</span>
              </div>
              <p class="mt-2 text-xs leading-relaxed text-rose-200/90 break-words font-mono bg-well/65 p-2.5 rounded-xl border border-rose-500/30">
                {{ error }}
              </p>
            </div>

            <!-- Standard Launch Lifecycle View -->
            <template v-if="!error">
              <!-- Stage Timeline Pipeline (Recessed Smoked Glass Well) -->
              <div class="relative z-well mb-5 rounded-2xl p-4">
                <div class="grid grid-cols-5 gap-1 items-start">
                  <div
                    v-for="(st, idx) in stages"
                    :key="idx"
                    class="relative flex flex-col items-center text-center transition-all duration-300"
                    :class="idx <= currentStageIndex ? 'opacity-100' : 'opacity-45'"
                  >
                    <!-- Connector line to next node -->
                    <div
                      v-if="idx < stages.length - 1"
                      class="absolute top-4 left-[calc(50%+18px)] right-[calc(-50%+18px)] h-0.5 pointer-events-none z-0"
                    >
                      <div class="w-full h-full bg-white/10 rounded-full overflow-hidden">
                        <div
                          class="h-full transition-all duration-500"
                          style="background: linear-gradient(90deg, var(--color-accent), rgb(var(--accent-skew-1-rgb, 45 212 191)));"
                          :style="{ width: idx < currentStageIndex ? '100%' : '0%' }"
                        />
                      </div>
                    </div>

                    <!-- Stage Node Badge -->
                    <div
                      class="relative z-10 flex h-8 w-8 items-center justify-center rounded-full text-xs font-extrabold transition-all duration-300 shadow-md"
                      :class="stageBadgeClass(idx)"
                    >
                      <svg v-if="idx < currentStageIndex" class="h-4 w-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7" />
                      </svg>
                      <span v-else-if="idx === currentStageIndex" class="relative flex h-2.5 w-2.5">
                        <span class="animate-ping absolute inline-flex h-full w-full rounded-full bg-accent-bright opacity-75" />
                        <span class="relative inline-flex rounded-full h-2.5 w-2.5 bg-accent-bright" />
                      </span>
                      <span v-else class="text-slate-500 font-mono text-[11px] tabular-nums">{{ idx + 1 }}</span>
                    </div>

                    <span
                      class="mt-2 text-[11px] font-bold leading-tight"
                      :class="idx === currentStageIndex ? 'text-accent-bright' : (idx < currentStageIndex ? 'text-slate-200' : 'text-slate-400')"
                    >
                      {{ $t('overlay.stage_' + st.key) }}
                    </span>
                    <span class="text-[9px] text-slate-500 font-mono mt-0.5">
                      {{ $t('overlay.stage_' + st.key + '_sub') }}
                    </span>
                  </div>
                </div>
              </div>

              <!-- Rotating Tip / Insights Card -->
              <div class="z-well mb-5 min-h-[76px] rounded-2xl p-3.5">
                <Transition name="tip-fade" mode="out-in">
                  <div :key="activeTipIndex">
                    <div class="flex items-center justify-between">
                      <div class="flex items-center gap-1.5 text-[10px] font-black uppercase tracking-wider text-accent-bright">
                        <svg class="h-3.5 w-3.5 text-accent" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                        </svg>
                        <span>{{ $t(tips[activeTipIndex].headlineKey) }}</span>
                      </div>
                      <div class="flex items-center gap-1">
                        <span
                          v-for="(_, tIdx) in tips"
                          :key="tIdx"
                          class="h-1 rounded-full transition-all duration-300"
                          :class="tIdx === activeTipIndex ? 'w-3.5 bg-accent-bright' : 'w-1 bg-white/20'"
                        />
                      </div>
                    </div>
                    <p class="mt-1.5 text-[11px] leading-relaxed text-slate-300">
                      {{ $t(tips[activeTipIndex].messageKey) }}
                    </p>
                  </div>
                </Transition>
              </div>

              <!-- Progress Bar & Status Readout -->
              <div class="space-y-2">
                <div class="flex items-center justify-between text-xs font-semibold">
                  <span class="truncate text-slate-200 pr-2 flex items-center gap-2">
                    <span class="h-2 w-2 rounded-full bg-accent-bright" :class="{ 'animate-ping': !running }" />
                    <span class="truncate">{{ status || (running ? $t('overlay.mc_active') : $t('overlay.preparing_env')) }}</span>
                  </span>
                  <span v-if="progress !== null" class="shrink-0 font-mono font-black text-accent-bright text-sm tabular-nums">
                    {{ Math.round(progress * 100) }}%
                  </span>
                  <span v-else class="shrink-0 text-accent-bright/85 animate-pulse font-mono text-[11px] font-bold">
                    {{ running ? $t('overlay.status_active') : $t('overlay.status_syncing') }}
                  </span>
                </div>

                <!-- Luminous Specular Shimmer Progress Bar -->
                <div class="h-2.5 w-full overflow-hidden rounded-full bg-well/80 border border-white/10 p-0.5">
                  <div
                    class="h-full rounded-full transition-all duration-300 ease-out"
                    :class="{ 'indeterminate-bar': progress === null && !running }"
                    :style="{
                      width: running ? '100%' : (progress === null ? '35%' : `${Math.min(100, Math.max(5, Math.round(progress * 100)))}%`),
                      background: 'linear-gradient(90deg, var(--color-accent) 0%, var(--color-accent-bright) 55%, rgb(var(--accent-skew-1-rgb, 45 212 191)) 100%)',
                      boxShadow: '0 0 12px var(--color-accent-glow)'
                    }"
                  />
                </div>
              </div>

              <!-- Live Minecraft Console Drawer -->
              <Transition name="drawer-expand">
                <div
                  v-if="showConsole"
                  class="mt-4 rounded-2xl border border-white/14 bg-well/80 p-3.5 shadow-xl flex flex-col gap-2"
                >
                  <div class="flex items-center justify-between border-b border-white/10 pb-2 px-1">
                    <div class="flex items-center gap-2">
                      <div class="w-2 h-2 rounded-full bg-emerald-400 animate-pulse"></div>
                      <span class="text-xs font-bold text-slate-200 font-mono">Live Minecraft Console</span>
                      <span class="text-[10px] text-slate-500 font-mono tabular-nums">({{ consoleLines.length }} lines)</span>
                    </div>
                    <div class="flex items-center gap-2">
                      <label class="flex items-center gap-1.5 text-[10px] font-mono text-slate-400 cursor-pointer select-none">
                        <input type="checkbox" v-model="consoleAutoScroll" class="zircon-check" /> Auto-scroll
                      </label>
                      <button
                        type="button"
                        class="text-[10px] font-mono px-2 py-0.5 rounded bg-white/5 hover:bg-white/10 border border-white/10 text-slate-300 transition-colors cursor-pointer"
                        @click="copyConsoleLogs"
                      >
                        {{ copiedConsole ? 'Copied!' : 'Copy' }}
                      </button>
                      <button
                        type="button"
                        class="text-[10px] font-mono px-2 py-0.5 rounded bg-white/5 hover:bg-white/10 border border-white/10 text-slate-400 hover:text-white transition-colors cursor-pointer"
                        @click="consoleLines = []"
                      >
                        Clear
                      </button>
                    </div>
                  </div>
                  <div
                    ref="consoleBoxRef"
                    class="bg-black/45 rounded-xl p-3 font-mono text-[10px] leading-relaxed text-slate-300 max-h-[170px] overflow-y-auto whitespace-pre-wrap space-y-0.5 select-text shadow-inner border border-white/5"
                  >
                    <template v-if="consoleLines.length > 0">
                      <div
                        v-for="(line, idx) in consoleLines"
                        :key="idx"
                        :class="getConsoleLineClass(line)"
                      >{{ line }}</div>
                    </template>
                    <div v-else class="text-slate-500 italic text-[11px] py-4 text-center">
                      Awaiting child process stdout/stderr stream...
                    </div>
                  </div>
                </div>
              </Transition>
            </template>

            <!-- Unified Quick Actions Dock (when 2048 is collapsed) -->
            <div
              v-if="!show2048"
              class="mt-5 grid grid-cols-1 sm:grid-cols-2 gap-3"
            >
              <!-- 2048 Minigame Quick Card -->
              <div class="z-well rounded-2xl p-3 flex items-center justify-between gap-2.5 border border-white/10">
                <div class="flex items-center gap-2.5 min-w-0">
                  <div class="flex h-8 w-8 shrink-0 items-center justify-center rounded-xl bg-accent/15 border border-accent/35 text-accent-bright">
                    <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <rect x="2" y="6" width="20" height="12" rx="4" />
                      <path d="M6 12h4m-2-2v4m7-2h.01m3-2h.01" stroke-linecap="round" />
                    </svg>
                  </div>
                  <div class="min-w-0">
                    <div class="text-xs font-bold text-white truncate">{{ $t('overlay.play_2048_teaser') }}</div>
                    <div class="text-[10px] text-slate-400 truncate">{{ $t('overlay.play_2048_desc') }}</div>
                  </div>
                </div>
                <button
                  type="button"
                  class="shrink-0 z-btn-accent text-[11px] font-black px-3 py-1.5 rounded-xl flex items-center gap-1 active:scale-95 transition-all cursor-pointer"
                  @click="toggle2048"
                >
                  <span>{{ $t('overlay.play_now') }}</span>
                  <svg class="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M14 5l7 7m0 0l-7 7m7-7H3" />
                  </svg>
                </button>
              </div>
            </div>
          </div>

          <!-- Right Column: Embedded 2048 Minigame (DexPad Pane Slide) -->
          <Transition name="z-pane-slide">
            <div
              v-if="show2048"
              class="md:col-span-6 flex flex-col h-full border-t md:border-t-0 md:border-l border-white/10 pt-4 md:pt-0 md:pl-6 min-w-0"
            >
              <Game2048
                :embedded="true"
                @close="toggle2048"
              />
            </div>
          </Transition>
        </div>
      </div>
    </div>
  </Transition>
</template>

<script setup>
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { api, onGameOutput } from '../lib/api';
import zirconTitle from '../assets/zircon-title.svg';
import Game2048 from './Game2048.vue';

const props = defineProps({
  visible: {
    type: Boolean,
    default: false,
  },
  status: {
    type: String,
    default: '',
  },
  progress: {
    type: Number,
    default: null,
  },
  running: {
    type: Boolean,
    default: false,
  },
  gameLabel: {
    type: String,
    default: '',
  },
  error: {
    type: String,
    default: '',
  },
  server: {
    type: Object,
    default: null,
  },
  shaderPrompt: {
    type: Object,
    default: null,
  },
  serverPacksPrompt: {
    type: Object,
    default: null,
  },
});

const emit = defineEmits(['close', 'shader-choice', 'server-packs-choice', 'open-skins']);

const promptStep = ref(null); // 'packs' | 'shaders' | null
const rememberPacks = ref(false);
const packDecisions = ref({});

const hasServerPacksPrompt = computed(() => Boolean(props.serverPacksPrompt?.packs?.length));
const hasShaderPrompt = computed(() => Boolean(props.shaderPrompt));

// Live Console Drawer State & Output Streaming
const showConsole = ref(false);
const consoleLines = ref([]);
const consoleAutoScroll = ref(true);
const copiedConsole = ref(false);
const consoleBoxRef = ref(null);
let unlistenOutput = null;

function getConsoleLineClass(line) {
  if (!line) return 'text-slate-400';
  const lower = line.toLowerCase();
  if (lower.includes('error') || lower.includes('fatal') || lower.includes('exception') || lower.includes('crash')) {
    return 'text-red-400 font-semibold';
  }
  if (lower.includes('warn')) {
    return 'text-yellow-400';
  }
  if (lower.includes('info') || lower.includes('mixin') || lower.includes('loading')) {
    return 'text-teal-300';
  }
  return 'text-slate-300';
}

async function copyConsoleLogs() {
  if (!consoleLines.value.length) return;
  try {
    await navigator.clipboard.writeText(consoleLines.value.join('\n'));
    copiedConsole.value = true;
    setTimeout(() => { copiedConsole.value = false; }, 2000);
  } catch (err) {
    console.error('Failed to copy console logs:', err);
  }
}

async function setupGameOutputListener() {
  if (unlistenOutput) return;
  try {
    unlistenOutput = await onGameOutput((line) => {
      consoleLines.value.push(line);
      if (consoleLines.value.length > 300) {
        consoleLines.value.shift();
      }
      if (consoleAutoScroll.value) {
        nextTick(() => {
          if (consoleBoxRef.value) {
            consoleBoxRef.value.scrollTop = consoleBoxRef.value.scrollHeight;
          }
        });
      }
    });
  } catch (err) {
    console.warn('Failed to attach game-output listener:', err);
  }
}

function cleanupGameOutputListener() {
  if (typeof unlistenOutput === 'function') {
    unlistenOutput();
    unlistenOutput = null;
  }
}

watch(
  () => props.visible,
  (isVisible) => {
    if (isVisible) {
      consoleLines.value = [];
      setupGameOutputListener();
    } else {
      cleanupGameOutputListener();
    }
  },
  { immediate: true }
);

onBeforeUnmount(() => {
  cleanupGameOutputListener();
});

watch(
  [() => props.serverPacksPrompt, () => props.shaderPrompt],
  ([packs, shaders]) => {
    if (packs && packs.packs && packs.packs.length > 0) {
      promptStep.value = 'packs';
      const map = {};
      packs.packs.forEach((p) => {
        map[p.filename] = true;
      });
      packDecisions.value = map;
    } else if (shaders) {
      promptStep.value = 'shaders';
    } else {
      promptStep.value = null;
    }
  },
  { immediate: true }
);

function declineAllPacks() {
  const map = {};
  (props.serverPacksPrompt?.packs || []).forEach((p) => {
    map[p.filename] = false;
  });
  packDecisions.value = map;
}

function confirmPacksStep() {
  const accepted = [];
  const rejected = [];
  Object.keys(packDecisions.value).forEach((filename) => {
    if (packDecisions.value[filename]) {
      accepted.push(filename);
    } else {
      rejected.push(filename);
    }
  });
  emit('server-packs-choice', {
    accepted,
    rejected,
    remember: Boolean(rememberPacks.value),
  });

  if (hasShaderPrompt.value) {
    promptStep.value = 'shaders';
  } else {
    promptStep.value = null;
  }
}

function confirmShaderStep(enabled) {
  emit('shader-choice', {
    enabled: Boolean(enabled),
    remember: Boolean(rememberShaders.value),
  });
  promptStep.value = null;
}

const stopping = ref(false);
const activeTipIndex = ref(0);
const rememberShaders = ref(false);
const show2048 = ref(false);
const bannerFailed = ref(false);

let tipInterval = null;
let expandTimer = null;
let stageStepTimer = null;
const currentStageIndex = ref(0);

// Server background banner computation
const bannerSource = computed(() => {
  if (bannerFailed.value) return null;
  return props.server?.bannerUrl || props.server?.banner || null;
});

function onBannerLoadError() {
  bannerFailed.value = true;
}

watch(
  () => props.server?.bannerUrl || props.server?.banner,
  () => {
    bannerFailed.value = false;
  }
);

const stages = [
  { name: 'Auth', subtitle: 'Profile', key: 'auth' },
  { name: 'Runtime', subtitle: 'Java VM', key: 'java' },
  { name: 'Packs & Mods', subtitle: 'Sync & Hash', key: 'sync' },
  { name: 'Server Boot', subtitle: 'Wakeup', key: 'server' },
  { name: 'Spawn', subtitle: 'Launching', key: 'game' },
];

const tips = [
  {
    headlineKey: 'overlay.tip1_head',
    messageKey: 'overlay.tip1_body',
  },
  {
    headlineKey: 'overlay.tip2_head',
    messageKey: 'overlay.tip2_body',
  },
  {
    headlineKey: 'overlay.tip3_head',
    messageKey: 'overlay.tip3_body',
  },
  {
    headlineKey: 'overlay.tip4_head',
    messageKey: 'overlay.tip4_body',
  },
];

function computeTargetStage() {
  const s = (props.status || '').toLowerCase();
  if (
    props.running ||
    s.includes('starting minecraft') ||
    s.includes('minecraft process') ||
    s.includes('starting offline') ||
    s.includes('game running') ||
    s.includes('minecraft is active') ||
    s.includes('playing')
  ) {
    return 4;
  }
  if (
    s.includes('waking up') ||
    s.includes('finish booting') ||
    s.includes('server is waking') ||
    s.includes('pre-join intent') ||
    (s.includes('server') && (s.includes('waiting') || s.includes('booting') || s.includes('wake') || s.includes('ping')))
  ) {
    return 3;
  }
  if (
    s.includes('mod') ||
    s.includes('pack') ||
    s.includes('hash') ||
    s.includes('sync') ||
    s.includes('staging') ||
    s.includes('bom') ||
    s.includes('downloading') ||
    s.includes('shader') ||
    s.includes('resourcepack')
  ) {
    return 2;
  }
  if (
    s.includes('java') ||
    s.includes('runtime') ||
    s.includes('classpath') ||
    s.includes('librar') ||
    s.includes('jvm')
  ) {
    return 1;
  }
  return 0;
}

function advanceStagesSequentially() {
  clearTimeout(stageStepTimer);
  const target = computeTargetStage();
  if (target > currentStageIndex.value) {
    currentStageIndex.value++;
    if (currentStageIndex.value < target) {
      stageStepTimer = setTimeout(advanceStagesSequentially, 180);
    }
  }
}

// When launch overlay becomes visible (user hits Play):
// Start compact for the first frame, and within the first second (at ~200ms),
// automatically unfold into the dual-pane 2048 minigame with smooth animation!
watch(
  () => props.visible,
  (isOpen) => {
    clearTimeout(expandTimer);
    clearTimeout(stageStepTimer);
    if (isOpen) {
      currentStageIndex.value = 0;
      bannerFailed.value = false;
      const p = typeof window !== 'undefined' ? new URLSearchParams(window.location.search) : null;
      const isSyncOnly = p && (p.get('modal') === 'sync' || p.has('no_2048'));
      const is2048Explicit = p && p.get('modal') === '2048';

      show2048.value = is2048Explicit;
      if (!isSyncOnly) {
        expandTimer = setTimeout(() => {
          if (props.visible) {
            show2048.value = true;
          }
        }, 200);
      }
      advanceStagesSequentially();
    } else {
      currentStageIndex.value = 0;
      show2048.value = false;
    }
  },
  { immediate: true }
);

watch(
  [() => props.status, () => props.running],
  () => {
    if (props.visible) {
      advanceStagesSequentially();
    }
  }
);

function stageBadgeClass(idx) {
  if (idx < currentStageIndex.value) {
    return 'bg-card/90 text-accent-bright border border-accent/65 shadow-[0_0_12px_var(--color-accent-glow)]';
  }
  if (idx === currentStageIndex.value) {
    return 'bg-card text-accent-bright border border-accent ring-4 ring-accent/20 shadow-[0_0_16px_var(--color-accent-glow)]';
  }
  return 'bg-well/75 text-slate-500 border border-white/10';
}

function toggle2048() {
  show2048.value = !show2048.value;
}

function submitShaderChoice(enabled) {
  emit('shader-choice', {
    enabled: Boolean(enabled),
    remember: Boolean(rememberShaders.value),
  });
}

async function cancelLaunch() {
  if (stopping.value) return;
  stopping.value = true;
  try {
    await api.stopGame();
  } catch (err) {
    console.error('Failed to cancel launch:', err);
  } finally {
    stopping.value = false;
  }
}

onMounted(() => {
  tipInterval = setInterval(() => {
    activeTipIndex.value = (activeTipIndex.value + 1) % tips.length;
  }, 4800);
});

onBeforeUnmount(() => {
  if (tipInterval) {
    clearInterval(tipInterval);
  }
  clearTimeout(expandTimer);
  clearTimeout(stageStepTimer);
});
</script>

<style scoped>
.overlay-fade-enter-active,
.overlay-fade-leave-active {
  transition: opacity 220ms cubic-bezier(0.16, 1, 0.3, 1), transform 220ms cubic-bezier(0.16, 1, 0.3, 1);
}

.overlay-fade-enter-from,
.overlay-fade-leave-to {
  opacity: 0;
  transform: scale(0.97);
}

.tip-fade-enter-active,
.tip-fade-leave-active {
  transition: opacity 220ms ease, transform 220ms ease;
}

.tip-fade-enter-from {
  opacity: 0;
  transform: translateY(4px);
}

.tip-fade-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}

.indeterminate-bar {
  animation: indeterminate 1.5s infinite cubic-bezier(0.65, 0.815, 0.735, 0.395);
}

@keyframes indeterminate {
  0% {
    transform: translateX(-100%);
  }
  50% {
    transform: translateX(120%);
  }
  100% {
    transform: translateX(300%);
  }
}

@keyframes shimmer {
  0% {
    background-position: 0% 50%;
  }
  50% {
    background-position: 100% 50%;
  }
  100% {
    background-position: 0% 50%;
  }
}

.animate-shimmer {
  background-size: 200% 200%;
  animation: shimmer 4s ease infinite;
}

@keyframes fadeIn {
  from {
    opacity: 0;
    transform: translateY(6px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.animate-fade-in {
  animation: fadeIn 0.3s cubic-bezier(0.16, 1, 0.3, 1) forwards;
}

.drawer-expand-enter-active,
.drawer-expand-leave-active {
  transition: all 0.25s cubic-bezier(0.16, 1, 0.3, 1);
}
.drawer-expand-enter-from,
.drawer-expand-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}
</style>
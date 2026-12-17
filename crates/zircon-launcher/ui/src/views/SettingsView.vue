<template>
  <div class="z-stagger-scope z-scroll-pane h-full p-5 overflow-y-auto flex flex-col xl:flex-row gap-6 items-start" :class="{ 'is-staggering': staggerActive }">
    <!-- Left Column: Launcher Settings & Diagnostics -->
    <div class="z-piece-left w-full xl:w-[500px] 2xl:w-[540px] z-card flex flex-col p-6 shrink-0 min-w-0">
      
      <!-- Top Header: Title, Version Tag, Inline Update Check & Save CTA -->
      <div class="flex items-start justify-between gap-4 mb-4 pb-4 border-b border-slate-800/80">
        <div>
          <div class="flex items-center gap-2.5">
            <h3 class="text-white font-extrabold text-lg tracking-tight">{{ $t('settings.title') }}</h3>
            <!-- Launcher Version right at the top beside title -->
            <span class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-mono font-bold bg-cyan-500/10 text-cyan-300 border border-cyan-500/30">
              <span class="w-1.5 h-1.5 rounded-full bg-cyan-400"></span>
              v{{ launcherVersion || '0.4.3' }}
            </span>
          </div>
          <!-- Subtitle right under Settings title with inline update checker -->
          <div class="text-xs text-slate-400 mt-1 flex items-center gap-2 flex-wrap">
            <span>{{ $t('settings.subtitle') }}</span>
            <span class="text-slate-600">•</span>
            <button
              type="button"
              class="text-xs text-cyan-400 hover:text-cyan-300 font-medium inline-flex items-center gap-1 transition-colors disabled:opacity-50 cursor-pointer"
              :disabled="checkingUpdate || updating"
              @click="checkForUpdates"
            >
              <svg v-if="checkingUpdate" class="w-3 h-3 animate-spin" fill="none" viewBox="0 0 24 24">
                <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
                <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
              </svg>
              <svg v-else class="w-3 h-3" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
              </svg>
              <span>{{ checkingUpdate ? $t('settings.checking_updates') : $t('settings.check_updates') }}</span>
            </button>
          </div>
        </div>

        <div class="flex flex-col items-end gap-1 shrink-0">
          <button
            class="z-btn-accent text-xs rounded-xl font-bold px-4 py-2 shadow-md hover:shadow-cyan-500/25 flex items-center gap-1.5 cursor-pointer"
            :disabled="saving"
            @click="save"
          >
            <svg v-if="saving" class="w-3.5 h-3.5 animate-spin" fill="none" viewBox="0 0 24 24">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"></path>
            </svg>
            <span>{{ saving ? $t('common.saving') : $t('common.save') }}</span>
          </button>
          <p v-if="savedAt" class="text-cyan-300 font-medium text-[11px] animate-fade-in">{{ savedAt }}</p>
        </div>
      </div>

      <!-- Update Status Notification Box (at the very top if active) -->
      <div v-if="updateStatusMessage" class="mb-4 p-3 rounded-xl border text-xs transition-all" :class="updateStatusClass">
        <div class="flex items-center justify-between">
          <div class="font-semibold">{{ updateStatusMessage }}</div>
          <button v-if="!updating && !updateInfo" class="text-slate-400 hover:text-white text-xs ml-2 cursor-pointer" @click="updateStatusMessage = ''">✕</button>
        </div>
        <div v-if="updateInfo?.notes" class="text-[11px] text-slate-400 mt-1">{{ updateInfo.notes }}</div>

        <!-- Download / Install progress bar -->
        <div v-if="updating" class="mt-2.5">
          <div class="w-full bg-[#070b10] h-2 rounded-full overflow-hidden border border-slate-800">
            <div class="bg-cyan-400 h-full rounded-full transition-all duration-200" :style="{ width: Math.round(updateProgress * 100) + '%' }"></div>
          </div>
          <p class="text-[10px] text-cyan-300 font-mono mt-1">{{ Math.round(updateProgress * 100) }}% downloaded</p>
        </div>

        <div v-if="updateInfo && !updating" class="mt-3 flex justify-end">
          <button
            class="z-btn-accent text-xs px-4 py-1.5 rounded-lg font-bold shadow-md hover:shadow-cyan-500/25"
            @click="installUpdate"
          >
            Update &amp; Restart
          </button>
        </div>
      </div>

      <!-- Settings Search Bar (Intent & Synonym Search) -->
      <div class="relative mb-3">
        <div class="relative flex items-center">
          <svg class="w-4 h-4 text-slate-400 absolute left-3 pointer-events-none" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M21 21l-4.35-4.35M11 19a8 8 0 100-16 8 8 0 000 16z" />
          </svg>
          <input
            v-model="settingsSearchQuery"
            type="text"
            placeholder="Search settings (e.g. RAM, FPS, dyslexia font, Discord, Java, logs)..."
            class="z-input w-full pl-9 pr-8 py-2 text-xs"
            @keydown.escape="settingsSearchQuery = ''"
          />
          <button
            v-if="settingsSearchQuery"
            type="button"
            class="absolute right-2.5 text-slate-400 hover:text-white text-xs cursor-pointer"
            title="Clear search"
            @click="settingsSearchQuery = ''"
          >
            ✕
          </button>
        </div>

        <!-- Instant Ranked Search Results -->
        <div
          v-if="settingsSearchQuery.trim()"
          class="mt-2 p-2 rounded-2xl bg-well/90 border border-slate-800/90 shadow-xl space-y-1 max-h-60 overflow-y-auto"
        >
          <div v-if="settingsSearchResults.length === 0" class="px-3 py-2 text-xs text-slate-400">
            No settings matched "{{ settingsSearchQuery.trim() }}". Try keywords like memory, gpu, theme, font, ai, or java.
          </div>
          <button
            v-for="item in settingsSearchResults"
            :key="item.id"
            type="button"
            class="w-full text-left px-3 py-2 rounded-xl hover:bg-accent/15 border border-transparent hover:border-accent/35 transition-all flex items-center justify-between gap-2 cursor-pointer group"
            @click="jumpToSettingSection(item)"
          >
            <div class="min-w-0">
              <div class="text-xs font-bold text-white group-hover:text-accent-bright truncate">{{ item.title }}</div>
              <div class="text-[11px] text-slate-400 truncate">{{ item.description }}</div>
            </div>
            <span class="text-[10px] font-mono px-2 py-0.5 rounded-full bg-well/70 border border-slate-800/80 text-slate-300 shrink-0">
              {{ item.categoryLabel }}
            </span>
          </button>
        </div>
      </div>

      <!-- Category Filter Navigation Bar (wraps cleanly instead of clipping mid-pill) -->
      <div class="flex items-center flex-wrap gap-1.5 pb-2 mb-4">
        <button
          v-for="cat in categories"
          :key="cat.id"
          type="button"
          class="px-3 py-1.5 rounded-xl text-xs font-semibold whitespace-nowrap transition-all flex items-center gap-1.5 cursor-pointer shrink-0"
          :class="activeCategory === cat.id
            ? 'bg-accent/20 text-accent-bright border border-accent/40 shadow-[0_0_10px_var(--color-accent-glow)]'
            : 'bg-well/70 text-slate-400 border border-slate-800/80 hover:text-white hover:border-slate-700'"
          @click="activeCategory = cat.id"
        >
          <svg class="w-3.5 h-3.5 shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" :d="cat.icon" />
          </svg>
          <span>{{ $te('settings.categories.' + cat.id) ? $t('settings.categories.' + cat.id) : (cat.label || cat.id) }}</span>
        </button>
      </div>

      <!-- ================= SECTION 1: PERFORMANCE & HARDWARE ================= -->
      <div
        v-show="activeCategory === 'all' || activeCategory === 'performance'"
        data-setting-section="performance"
        class="mb-4 p-4 rounded-2xl bg-well/40 border border-slate-800/80 space-y-4 transition-all"
        :class="highlightedSection === 'performance' ? 'ring-2 ring-accent shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
      >
        <div class="flex items-center justify-between pb-2 border-b border-slate-800/60">
          <div class="flex items-center gap-2">
            <div class="w-6 h-6 rounded-lg bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright shadow-[0_0_12px_var(--color-accent-glow)]">
              <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="currentColor">
                <path d="M13 10V3L4 14h7v7l9-11h-7z" />
              </svg>
            </div>
            <div>
              <span class="text-xs font-bold text-white block">{{ $t('settings.ram.title') }}</span>
              <span class="text-[10px] text-slate-400">{{ $t('settings.ram.subtitle') }}</span>
            </div>
          </div>
          <span class="text-[9px] bg-accent/15 text-accent-bright border border-accent/30 px-2 py-0.5 rounded-full font-bold uppercase tracking-wider font-mono">
            Engine
          </span>
        </div>

        <!-- RAM slider -->
        <div>
          <div class="flex items-center justify-between mb-2">
            <div class="flex items-center gap-2">
              <span class="z-label font-semibold text-slate-300 text-xs">{{ $t('settings.ram.label') }}</span>
              <span v-if="systemRamInfo.totalRamGb" class="text-[10px] text-slate-400 font-mono bg-slate-900 border border-slate-800 px-2 py-0.5 rounded">
                {{ systemRamInfo.totalRamGb }} GB detected
              </span>
            </div>
            <div class="flex items-center gap-2">
              <span
                v-if="settings.memoryGb === systemRamInfo.recommendedRamGb"
                class="text-[10px] font-bold text-emerald-400 font-mono bg-emerald-500/10 border border-emerald-500/30 px-1.5 py-0.5 rounded"
              >
                Recommended
              </span>
              <span class="text-xs font-bold text-cyan-300 font-mono tabular-nums bg-cyan-500/10 border border-cyan-500/30 px-2 py-0.5 rounded-md">
                {{ settings.memoryGb }} GB
              </span>
            </div>
          </div>
          <ZSlider
            v-model="settings.memoryGb"
            :min="2"
            :max="sliderMax"
            :step="1"
          />
          <div class="flex justify-between text-[10px] text-slate-500 font-mono mt-1">
            <span>2 GB (Minimal)</span>
            <span
              class="text-cyan-400/80 cursor-pointer hover:underline"
              :title="'Click to apply recommended memory (' + systemRamInfo.recommendedRamGb + ' GB)'"
              @click="settings.memoryGb = systemRamInfo.recommendedRamGb"
            >
              Optimal: {{ systemRamInfo.recommendedRamGb }} GB
            </span>
            <span>{{ sliderMax }} GB (Heavy Modpacks)</span>
          </div>
          <div v-if="isHighRam" class="mt-2 p-2 rounded-lg bg-amber-500/10 border border-amber-500/30 text-amber-300 text-xs flex items-center gap-2">
            <svg class="w-4 h-4 shrink-0 text-amber-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z" />
              <line x1="12" y1="9" x2="12" y2="13" />
              <line x1="12" y1="17" x2="12.01" y2="17" />
            </svg>
            <span>{{ $t('settings.ram.high_ram_warning') }}</span>
          </div>
          <p class="z-label mt-1.5 text-slate-400 text-[11px]">
            {{ $t('settings.ram.java_flag_hint') }}
          </p>
        </div>

        <!-- Graphics Processor & GPU Preference -->
        <div class="pt-3 border-t border-slate-800/60">
          <div class="flex items-center justify-between mb-2">
            <span class="z-label font-semibold text-slate-300 text-xs">{{ $t('settings.gpu.label') }}</span>
            <span v-if="activeGpuLabel" class="text-[10px] text-slate-400 font-mono truncate max-w-[200px]" :title="activeGpuLabel">
              {{ activeGpuLabel }}
            </span>
          </div>
          <p class="z-label text-slate-400 text-[11px] mb-2.5">
            {{ $t('settings.gpu.desc') }}
          </p>

          <div class="space-y-2">
            <!-- Dedicated GPU Option -->
            <button
              type="button"
              class="w-full flex items-start gap-3 p-3 rounded-xl border text-left transition-all cursor-pointer group"
              :class="settings.gpuPreference === 'dedicated'
                ? 'border-accent bg-accent/10 shadow-[0_0_12px_var(--color-accent-glow)] ring-1 ring-accent/30'
                : 'border-slate-800/80 bg-well/70 hover:border-accent/40 hover:bg-well'"
              @click="settings.gpuPreference = 'dedicated'"
            >
              <div class="mt-0.5 w-4 h-4 rounded-full border flex items-center justify-center shrink-0 transition-colors"
                :class="settings.gpuPreference === 'dedicated' ? 'border-accent bg-accent/20' : 'border-slate-600'"
              >
                <div v-if="settings.gpuPreference === 'dedicated'" class="w-2 h-2 rounded-full bg-accent shadow-[0_0_6px_var(--color-accent-glow)]"></div>
              </div>
              <div class="flex-1 min-w-0">
                <div class="flex items-center gap-2">
                  <span class="text-xs font-bold transition-colors" :class="settings.gpuPreference === 'dedicated' ? 'text-white' : 'text-slate-300 group-hover:text-white'">
                    {{ $t('settings.gpu.dedicated_title') }}
                  </span>
                  <span class="text-[9px] font-bold text-emerald-400 font-mono bg-emerald-500/10 border border-emerald-500/30 px-1.5 py-0.2 rounded">
                    {{ $t('settings.gpu.recommended_badge') }}
                  </span>
                </div>
                <div class="text-[11px] text-slate-400 mt-0.5">
                  {{ dedicatedGpu ? dedicatedGpu.name + (dedicatedGpu.vramMb ? ` (${dedicatedGpu.vramMb} MB VRAM)` : '') : 'Primary high-performance graphics card' }}
                </div>
                <div class="text-[10px] text-accent-bright/80 mt-1">
                  {{ $t('settings.gpu.dedicated_desc') }}
                </div>
              </div>
            </button>

            <!-- Integrated GPU Option -->
            <button
              type="button"
              class="w-full flex items-start gap-3 p-3 rounded-xl border text-left transition-all cursor-pointer group"
              :class="settings.gpuPreference === 'integrated'
                ? 'border-accent bg-accent/10 shadow-[0_0_12px_var(--color-accent-glow)] ring-1 ring-accent/30'
                : 'border-slate-800/80 bg-well/70 hover:border-accent/40 hover:bg-well'"
              @click="settings.gpuPreference = 'integrated'"
            >
              <div class="mt-0.5 w-4 h-4 rounded-full border flex items-center justify-center shrink-0 transition-colors"
                :class="settings.gpuPreference === 'integrated' ? 'border-accent bg-accent/20' : 'border-slate-600'"
              >
                <div v-if="settings.gpuPreference === 'integrated'" class="w-2 h-2 rounded-full bg-accent shadow-[0_0_6px_var(--color-accent-glow)]"></div>
              </div>
              <div class="flex-1 min-w-0">
                <span class="text-xs font-bold transition-colors" :class="settings.gpuPreference === 'integrated' ? 'text-white' : 'text-slate-300 group-hover:text-white'">
                  {{ $t('settings.gpu.integrated_title') }}
                </span>
                <div class="text-[11px] text-slate-400 mt-0.5">
                  {{ integratedGpu ? integratedGpu.name : $t('settings.gpu.integrated_desc') }}
                </div>
              </div>
            </button>

            <!-- System Default Option -->
            <button
              type="button"
              class="w-full flex items-start gap-3 p-3 rounded-xl border text-left transition-all cursor-pointer group"
              :class="settings.gpuPreference === 'system'
                ? 'border-accent bg-accent/10 shadow-[0_0_12px_var(--color-accent-glow)] ring-1 ring-accent/30'
                : 'border-slate-800/80 bg-well/70 hover:border-accent/40 hover:bg-well'"
              @click="settings.gpuPreference = 'system'"
            >
              <div class="mt-0.5 w-4 h-4 rounded-full border flex items-center justify-center shrink-0 transition-colors"
                :class="settings.gpuPreference === 'system' ? 'border-accent bg-accent/20' : 'border-slate-600'"
              >
                <div v-if="settings.gpuPreference === 'system'" class="w-2 h-2 rounded-full bg-accent shadow-[0_0_6px_var(--color-accent-glow)]"></div>
              </div>
              <div class="flex-1 min-w-0">
                <span class="text-xs font-bold transition-colors" :class="settings.gpuPreference === 'system' ? 'text-white' : 'text-slate-300 group-hover:text-white'">
                  {{ $t('settings.gpu.system_title') }}
                </span>
                <div class="text-[11px] text-slate-400 mt-0.5">
                  {{ $t('settings.gpu.system_desc') }}
                </div>
              </div>
            </button>
          </div>
        </div>
      </div>

      <!-- ================= SECTION 2: GAME WINDOW & DISPLAY ================= -->
      <div
        v-show="activeCategory === 'all' || activeCategory === 'display'"
        data-setting-section="display"
        class="mb-4 p-4 rounded-2xl bg-well/40 border border-slate-800/80 space-y-4 transition-all"
        :class="highlightedSection === 'display' ? 'ring-2 ring-accent shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
      >
        <div class="flex items-center justify-between pb-2 border-b border-slate-800/60">
          <div class="flex items-center gap-2">
            <div class="w-6 h-6 rounded-lg bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright shadow-[0_0_12px_var(--color-accent-glow)]">
              <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                <rect x="2" y="3" width="20" height="14" rx="2" />
                <line x1="8" y1="21" x2="16" y2="21" />
                <line x1="12" y1="17" x2="12" y2="21" />
              </svg>
            </div>
            <div>
              <span class="text-xs font-bold text-white block">{{ $t('settings.window.title') }}</span>
              <span class="text-[10px] text-slate-400">{{ $t('settings.window.subtitle') }}</span>
            </div>
          </div>
          <span class="text-[9px] bg-accent/15 text-accent-bright border border-accent/30 px-2 py-0.5 rounded-full font-bold uppercase tracking-wider font-mono">
            {{ $t('settings.categories.display') }}
          </span>
        </div>

        <label class="flex items-center gap-3 cursor-pointer select-none group p-2 rounded-xl bg-well/60 border border-slate-800/80 hover:border-slate-700 transition">
          <input
            v-model="settings.startFullscreen"
            type="checkbox"
            class="zircon-check"
          />
          <div class="flex-1">
            <span class="z-label font-semibold text-slate-200 group-hover:text-white transition-colors text-xs block">
              {{ $t('settings.window.fullscreen_label') }}
            </span>
            <span class="text-[10px] text-slate-400">{{ $t('settings.window.fullscreen_desc') }}</span>
          </div>
        </label>

        <div v-if="!settings.startFullscreen" class="space-y-2 pt-1">
          <div class="flex items-center gap-3">
            <div class="flex-1">
              <span class="text-[10px] text-slate-400 font-mono block mb-1">{{ $t('settings.window.width_label') }}</span>
              <input
                v-model.number="settings.windowWidth"
                type="number"
                min="0"
                step="10"
                class="z-input w-full font-mono text-xs"
                placeholder="1920 (Auto)"
              />
            </div>
            <span class="text-slate-500 font-bold mt-4">×</span>
            <div class="flex-1">
              <span class="text-[10px] text-slate-400 font-mono block mb-1">{{ $t('settings.window.height_label') }}</span>
              <input
                v-model.number="settings.windowHeight"
                type="number"
                min="0"
                step="10"
                class="z-input w-full font-mono text-xs"
                placeholder="1080 (Auto)"
              />
            </div>
          </div>
          <div class="flex flex-wrap gap-1.5 pt-0.5">
            <button
              type="button"
              class="z-btn-ghost text-[10px] px-2.5 py-1 rounded-lg border border-slate-800 hover:border-slate-600 hover:text-cyan-300 cursor-pointer"
              @click="setResolution(1280, 720)"
            >
              {{ $t('settings.window.res_720') }}
            </button>
            <button
              type="button"
              class="z-btn-ghost text-[10px] px-2.5 py-1 rounded-lg border border-slate-800 hover:border-slate-600 hover:text-cyan-300 cursor-pointer"
              @click="setResolution(1920, 1080)"
            >
              {{ $t('settings.window.res_1080') }}
            </button>
            <button
              type="button"
              class="z-btn-ghost text-[10px] px-2.5 py-1 rounded-lg border border-slate-800 hover:border-slate-600 hover:text-cyan-300 cursor-pointer"
              @click="setResolution(2560, 1440)"
            >
              {{ $t('settings.window.res_1440') }}
            </button>
            <button
              type="button"
              class="z-btn-ghost text-[10px] px-2.5 py-1 rounded-lg border border-slate-800 hover:border-slate-600 hover:text-slate-300 cursor-pointer"
              @click="setResolution(0, 0)"
            >
              {{ $t('settings.window.res_auto') }}
            </button>
          </div>
        </div>
      </div>

      <!-- ================= SECTION 3: THEMES & PERSONALIZATION ================= -->
      <div
        v-show="activeCategory === 'all' || activeCategory === 'appearance'"
        data-setting-section="appearance"
        class="mb-4 p-4 rounded-2xl bg-well/40 border border-slate-800/80 space-y-4 transition-all"
        :class="highlightedSection === 'appearance' ? 'ring-2 ring-accent shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
      >
        <div class="flex items-center justify-between pb-2 border-b border-slate-800/60">
          <div class="flex items-center gap-2">
            <div class="w-6 h-6 rounded-lg bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright shadow-[0_0_12px_var(--color-accent-glow)]">
              <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M7 21a4 4 0 01-4-4V5a2 2 0 012-2h4a2 2 0 012 2v12a4 4 0 01-4 4zm0 0h12a2 2 0 002-2v-4a2 2 0 00-2-2h-2.343M11 7.343l1.657-1.657a2 2 0 012.828 0l2.829 2.829a2 2 0 010 2.828l-8.486 8.485M7 17h.01" />
              </svg>
            </div>
            <div>
              <span class="text-xs font-bold text-white block">{{ $t('settings.theme.curated_title') }}</span>
              <span class="text-[10px] text-slate-400">{{ $t('settings.theme.curated_subtitle') }}</span>
            </div>
          </div>
          <span class="text-[10px] text-accent font-mono uppercase tracking-wider font-bold">
            {{ activeCuratedThemeName }}
          </span>
        </div>

        <!-- Curated Themes Selector (Clean, 1-Click Cards) -->
        <div class="grid grid-cols-2 sm:grid-cols-3 gap-2.5">
          <button
            v-for="curated in visibleCuratedThemes"
            :key="curated.id"
            type="button"
            class="flex items-center gap-2.5 p-2.5 rounded-xl border text-left transition-all group relative overflow-hidden cursor-pointer"
            :class="
              activeCuratedId === curated.id
                ? 'border-accent bg-accent/10 shadow-[0_0_14px_var(--color-accent-glow)] ring-1 ring-accent/30'
                : 'border-edge bg-well/70 hover:border-accent/40 hover:shadow-[0_0_14px_var(--color-accent-glow)] hover:bg-well'
            "
            @click="selectCuratedTheme(curated)"
          >
            <!-- Visual Swatch Token -->
            <div
              class="w-8 h-8 rounded-lg shrink-0 border border-slate-700/80 p-1 flex items-center justify-center relative shadow-sm"
              :style="{ backgroundColor: curated.bg }"
            >
              <div
                class="w-5 h-5 rounded-md flex items-center justify-center"
                :style="{ backgroundColor: curated.card }"
              >
                <span
                  class="w-2.5 h-2.5 rounded-full"
                  :style="{ backgroundColor: curated.accent, boxShadow: `0 0 6px ${curated.accent}` }"
                ></span>
              </div>
            </div>

            <div class="min-w-0 flex-1">
              <div
                class="text-xs font-bold truncate transition-colors"
                :class="activeCuratedId === curated.id ? 'text-white' : 'text-slate-200 group-hover:text-white'"
              >
                {{ curated.name }}
              </div>
              <div class="text-[10px] text-slate-400 truncate mt-0.5">
                {{ curated.subtitle }}
              </div>
            </div>

            <svg
              v-if="activeCuratedId === curated.id"
              class="w-4 h-4 text-accent shrink-0"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
              stroke-width="3"
            >
              <polyline points="20 6 9 17 4 12" />
            </svg>
          </button>
        </div>

        <!-- Quick Background Canvas & Motion Picker (Always Visible) -->
        <div class="pt-1">
          <div class="flex items-center justify-between mb-2">
            <span class="text-xs font-semibold text-slate-300">Background Engine</span>
            <span class="text-[10px] text-accent font-mono uppercase font-bold tracking-wider">DexPad + Zircon</span>
          </div>
          <div class="grid grid-cols-2 sm:grid-cols-3 gap-2">
            <button
              v-for="mPreset in BACKGROUND_MOTION_PRESETS"
              :key="'top-' + mPreset.id"
              type="button"
              class="flex items-center gap-2 p-2 rounded-xl border text-left transition-all cursor-pointer"
              :class="
                settings.motionPreset === mPreset.id
                  ? 'border-accent bg-accent/15 shadow-[0_0_12px_var(--color-accent-glow)]'
                  : 'border-edge bg-well/60 hover:border-accent/40 hover:bg-well'
              "
              @click="selectMotionPreset(mPreset.id)"
            >
              <div class="min-w-0 flex-1">
                <div
                  class="text-xs font-semibold truncate"
                  :class="settings.motionPreset === mPreset.id ? 'text-white' : 'text-slate-300'"
                >
                  {{ mPreset.name }}
                </div>
                <div class="text-[10px] text-slate-500 truncate capitalize">{{ mPreset.category }}</div>
              </div>
              <svg
                v-if="settings.motionPreset === mPreset.id"
                class="w-3.5 h-3.5 text-accent shrink-0"
                fill="none"
                viewBox="0 0 24 24"
                stroke="currentColor"
                stroke-width="3"
              >
                <polyline points="20 6 9 17 4 12" />
              </svg>
            </button>
          </div>
        </div>

        <!-- Collapsible Dropdown for Advanced UI Customization -->
        <div class="pt-1">
          <button
            type="button"
            class="w-full flex items-center justify-between p-2.5 rounded-xl bg-well/80 border border-edge hover:border-slate-700 text-slate-300 hover:text-white transition-all select-none cursor-pointer group"
            @click="showAdvancedTheme = !showAdvancedTheme"
          >
            <div class="flex items-center gap-2.5">
              <svg class="w-4 h-4 text-accent shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <circle cx="12" cy="12" r="3" />
                <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z" />
              </svg>
              <span class="text-xs font-bold text-slate-200 group-hover:text-white">
                {{ $t('settings.theme.advanced_studio') }}
              </span>
              <span class="text-[10px] bg-slate-800/90 text-slate-400 border border-slate-700 px-2 py-0.5 rounded-md font-mono">
                Granular Hex &amp; Glass
              </span>
            </div>
            <svg
              class="w-4 h-4 text-slate-400 group-hover:text-accent transition-transform duration-200 shrink-0"
              :class="{ 'rotate-180': showAdvancedTheme }"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
            >
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" />
            </svg>
          </button>

          <!-- Collapsible Body -->
          <div v-show="showAdvancedTheme" class="mt-3.5 space-y-4 p-3.5 rounded-xl bg-well/40 border border-edge/80">
            <!-- Granular 1: Accent Color -->
            <div>
              <span class="text-xs font-semibold text-slate-300 block mb-2">Accent Highlight Color</span>
              <div class="grid grid-cols-2 sm:grid-cols-4 gap-2 mb-2.5">
                <button
                  v-for="preset in THEME_PRESETS"
                  :key="preset.id"
                  type="button"
                  class="flex items-center gap-2 p-2 rounded-xl border text-left transition-all group relative overflow-hidden cursor-pointer"
                  :class="
                    settings.theme === preset.id
                      ? 'border-accent bg-accent/15 shadow-[0_0_12px_var(--color-accent-glow)]'
                      : 'border-edge bg-well/60 hover:border-accent/40 hover:shadow-[0_0_12px_var(--color-accent-glow)] hover:bg-well'
                  "
                  @click="selectTheme(preset.id)"
                >
                  <span
                    class="w-3.5 h-3.5 rounded-full shrink-0 shadow-sm transition-transform group-hover:scale-110"
                    :style="{ backgroundColor: preset.hex, boxShadow: `0 0 8px ${preset.hex}80` }"
                  ></span>
                  <div class="min-w-0 flex-1">
                    <div
                      class="text-xs font-semibold truncate transition-colors"
                      :class="settings.theme === preset.id ? 'text-white' : 'text-slate-300 group-hover:text-white'"
                    >
                      {{ preset.name.split(' ')[1] || preset.name }}
                    </div>
                  </div>
                  <svg
                    v-if="settings.theme === preset.id"
                    class="w-3.5 h-3.5 text-accent shrink-0"
                    fill="none"
                    viewBox="0 0 24 24"
                    stroke="currentColor"
                    stroke-width="3"
                  >
                    <polyline points="20 6 9 17 4 12" />
                  </svg>
                </button>

                <!-- Custom Accent Card -->
                <button
                  type="button"
                  class="flex items-center gap-2 p-2 rounded-xl border text-left transition-all group relative overflow-hidden cursor-pointer"
                  :class="
                    settings.theme === 'custom'
                      ? 'border-accent bg-accent/15 shadow-[0_0_12px_var(--color-accent-glow)]'
                      : 'border-edge bg-well/60 hover:border-accent/40 hover:shadow-[0_0_12px_var(--color-accent-glow)] hover:bg-well'
                  "
                  @click="selectCustomTheme"
                >
                  <span
                    class="w-3.5 h-3.5 rounded-full shrink-0 shadow-sm transition-transform group-hover:scale-110"
                    :style="{ backgroundColor: settings.customAccent || '#47d2c9', boxShadow: `0 0 8px ${settings.customAccent || '#47d2c9'}80` }"
                  ></span>
                  <div class="min-w-0 flex-1">
                    <div
                      class="text-xs font-semibold truncate transition-colors"
                      :class="settings.theme === 'custom' ? 'text-white' : 'text-slate-300 group-hover:text-white'"
                    >
                      Custom
                    </div>
                  </div>
                  <svg
                    v-if="settings.theme === 'custom'"
                    class="w-3.5 h-3.5 text-accent shrink-0"
                    fill="none"
                    viewBox="0 0 24 24"
                    stroke="currentColor"
                    stroke-width="3"
                  >
                    <polyline points="20 6 9 17 4 12" />
                  </svg>
                </button>
              </div>

              <!-- Custom Accent Hex Input -->
              <div v-if="settings.theme === 'custom'" class="flex items-center gap-3 p-2.5 rounded-xl bg-well border border-edge mb-3">
                <input
                  type="color"
                  :value="settings.customAccent || '#47d2c9'"
                  class="w-8 h-8 rounded-lg cursor-pointer bg-transparent border-0 p-0"
                  @input="onCustomColorInput"
                />
                <div class="flex-1">
                  <span class="text-[10px] text-slate-400 font-mono block">Custom Accent Hex</span>
                  <input
                    v-model="settings.customAccent"
                    type="text"
                    maxlength="7"
                    placeholder="#47d2c9"
                    class="z-input font-mono text-xs py-1 px-2 mt-0.5"
                    @input="onCustomColorInput"
                  />
                </div>
              </div>
            </div>

            <!-- Granular 2: Background Canvas & Surface Theme -->
            <div class="pt-3 border-t border-edge/60">
              <span class="text-xs font-semibold text-slate-300 block mb-2">Background &amp; Surface Tone</span>
              <div class="grid grid-cols-2 sm:grid-cols-3 gap-2 mb-2.5">
                <button
                  v-for="bgPreset in visibleBgPresets"
                  :key="bgPreset.id"
                  type="button"
                  class="flex items-center gap-2.5 p-2 rounded-xl border text-left transition-all group relative overflow-hidden cursor-pointer"
                  :class="
                    settings.bgTheme === bgPreset.id
                      ? 'border-accent bg-accent/10 shadow-[0_0_12px_var(--color-accent-glow)]'
                      : 'border-edge bg-well/60 hover:border-accent/40 hover:shadow-[0_0_12px_var(--color-accent-glow)] hover:bg-well'
                  "
                  @click="selectBgTheme(bgPreset.id)"
                >
                  <div
                    class="w-4 h-4 rounded-md shrink-0 border border-slate-700/80 p-0.5 flex items-center justify-center shadow-sm"
                    :style="{ backgroundColor: bgPreset.bg }"
                  >
                    <div class="w-2 h-2 rounded-sm" :style="{ backgroundColor: bgPreset.card }"></div>
                  </div>
                  <div class="min-w-0 flex-1">
                    <div
                      class="text-xs font-semibold truncate transition-colors"
                      :class="settings.bgTheme === bgPreset.id ? 'text-white' : 'text-slate-300 group-hover:text-white'"
                    >
                      {{ bgPreset.name }}
                    </div>
                  </div>
                  <svg
                    v-if="settings.bgTheme === bgPreset.id"
                    class="w-3.5 h-3.5 text-accent shrink-0"
                    fill="none"
                    viewBox="0 0 24 24"
                    stroke="currentColor"
                    stroke-width="3"
                  >
                    <polyline points="20 6 9 17 4 12" />
                  </svg>
                </button>

                <!-- Custom Background Card -->
                <button
                  type="button"
                  class="flex items-center gap-2.5 p-2 rounded-xl border text-left transition-all group relative overflow-hidden cursor-pointer"
                  :class="
                    settings.bgTheme === 'custom'
                      ? 'border-accent bg-accent/10 shadow-[0_0_12px_var(--color-accent-glow)]'
                      : 'border-edge bg-well/60 hover:border-accent/40 hover:shadow-[0_0_12px_var(--color-accent-glow)] hover:bg-well'
                  "
                  @click="selectCustomBgTheme"
                >
                  <div
                    class="w-4 h-4 rounded-md shrink-0 border border-slate-700/80 p-0.5 flex items-center justify-center shadow-sm"
                    :style="{ backgroundColor: settings.customBg || '#070b0f' }"
                  >
                    <div class="w-2 h-2 rounded-sm" :style="{ backgroundColor: settings.customCardBg || '#0e1622' }"></div>
                  </div>
                  <div class="min-w-0 flex-1">
                    <div
                      class="text-xs font-semibold truncate transition-colors"
                      :class="settings.bgTheme === 'custom' ? 'text-white' : 'text-slate-300 group-hover:text-white'"
                    >
                      Custom Canvas
                    </div>
                  </div>
                  <svg
                    v-if="settings.bgTheme === 'custom'"
                    class="w-3.5 h-3.5 text-accent shrink-0"
                    fill="none"
                    viewBox="0 0 24 24"
                    stroke="currentColor"
                    stroke-width="3"
                  >
                    <polyline points="20 6 9 17 4 12" />
                  </svg>
                </button>
              </div>

              <!-- Custom Background Picker Expandable Row -->
              <div v-if="settings.bgTheme === 'custom'" class="flex items-center gap-3 p-2.5 rounded-xl bg-well border border-edge mb-3">
                <div class="flex items-center gap-2">
                  <input
                    type="color"
                    :value="settings.customBg || '#070b0f'"
                    class="w-7 h-7 rounded-lg cursor-pointer bg-transparent border-0 p-0"
                    @input="onCustomBgInput"
                  />
                  <span class="text-[10px] text-slate-400 font-mono">Base</span>
                </div>
                <div class="flex items-center gap-2">
                  <input
                    type="color"
                    :value="settings.customCardBg || '#0e1622'"
                    class="w-7 h-7 rounded-lg cursor-pointer bg-transparent border-0 p-0"
                    @input="onCustomCardBgInput"
                  />
                  <span class="text-[10px] text-slate-400 font-mono">Cards</span>
                </div>
                <div class="flex-1">
                  <input
                    v-model="settings.customBg"
                    type="text"
                    maxlength="7"
                    placeholder="#070b0f"
                    class="z-input font-mono text-xs py-1 px-2"
                    @input="onCustomBgInput"
                  />
                </div>
              </div>
            </div>

            <!-- Granular 3: Component Geometry & Glassmorphism Options -->
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-3 border-t border-edge/60">
              <!-- Button Corner Radius -->
              <div>
                <span class="text-xs font-semibold text-slate-300 block mb-1.5">Button &amp; Component Shape</span>
                <div class="flex p-1 rounded-xl bg-well border border-edge gap-1">
                  <button
                    v-for="bStyle in BUTTON_STYLES"
                    :key="bStyle.id"
                    type="button"
                    class="flex-1 py-1.5 text-xs font-semibold text-center transition-all cursor-pointer select-none"
                    :class="
                      settings.buttonStyle === bStyle.id
                        ? 'bg-accent text-accent-ink font-bold shadow-[0_0_10px_var(--color-accent-glow)]'
                        : 'text-slate-400 hover:text-white'
                    "
                    :style="{ borderRadius: bStyle.btnRadius }"
                    @click="selectButtonStyle(bStyle.id)"
                  >
                    {{ bStyle.name }}
                  </button>
                </div>
              </div>

              <!-- Glassmorphism Effect -->
              <div>
                <span class="text-xs font-semibold text-slate-300 block mb-1.5">Glassmorphism &amp; Blur</span>
                <div class="flex p-1 rounded-xl bg-well border border-edge gap-1">
                  <button
                    v-for="gEffect in GLASS_EFFECTS"
                    :key="gEffect.id"
                    type="button"
                    class="flex-1 py-1.5 text-xs font-semibold text-center transition-all cursor-pointer select-none"
                    :class="
                      settings.glassEffect === gEffect.id
                        ? 'bg-accent text-accent-ink font-bold shadow-[0_0_10px_var(--color-accent-glow)]'
                        : 'text-slate-400 hover:text-white'
                    "
                    :style="{ borderRadius: 'var(--border-radius-btn)' }"
                    @click="selectGlassEffect(gEffect.id)"
                  >
                    {{ gEffect.name.split(' ')[0] }}
                  </button>
                </div>
              </div>
            </div>

            <!-- Granular 4: Animated Background & Motion Studio -->
            <div class="pt-3 border-t border-edge/60">
              <div class="flex items-center justify-between mb-2">
                <span class="text-xs font-semibold text-slate-300">Animated Motion &amp; Wallpaper</span>
                <span class="text-[10px] text-accent font-mono uppercase font-bold tracking-wider">GPU Accelerated</span>
              </div>

              <!-- Motion Presets Grid -->
              <div class="grid grid-cols-2 sm:grid-cols-4 gap-2 mb-3">
                <button
                  v-for="mPreset in BACKGROUND_MOTION_PRESETS"
                  :key="mPreset.id"
                  type="button"
                  class="flex items-center gap-2 p-2 rounded-xl border text-left transition-all group relative overflow-hidden cursor-pointer"
                  :class="
                    settings.motionPreset === mPreset.id
                      ? 'border-accent bg-accent/10 shadow-[0_0_12px_var(--color-accent-glow)]'
                      : 'border-edge bg-well/60 hover:border-accent/40 hover:bg-well'
                  "
                  @click="selectMotionPreset(mPreset.id)"
                >
                  <div class="min-w-0 flex-1">
                    <div
                      class="text-xs font-semibold truncate transition-colors"
                      :class="settings.motionPreset === mPreset.id ? 'text-white' : 'text-slate-300 group-hover:text-white'"
                    >
                      {{ mPreset.name }}
                    </div>
                    <div class="text-[10px] text-slate-500 truncate capitalize">{{ mPreset.category }}</div>
                  </div>
                  <svg
                    v-if="settings.motionPreset === mPreset.id"
                    class="w-3.5 h-3.5 text-accent shrink-0"
                    fill="none"
                    viewBox="0 0 24 24"
                    stroke="currentColor"
                    stroke-width="3"
                  >
                    <polyline points="20 6 9 17 4 12" />
                  </svg>
                </button>
              </div>

              <!-- Rethought Custom Wallpaper Studio UI -->
              <div
                v-if="settings.motionPreset === 'custom-wallpaper'"
                class="p-4 rounded-xl bg-well/90 border border-edge mb-3 space-y-4 shadow-sm"
              >
                <!-- Active Wallpaper Showcase with In-Situ Contrast Tester -->
                <div v-if="settings.wallpaperSrc" class="space-y-3">
                  <div class="relative aspect-video w-full max-h-48 rounded-xl overflow-hidden border border-edge/80 shadow-inner group bg-black">
                    <!-- Media Preview -->
                    <video
                      v-if="settings.wallpaperType === 'video'"
                      :src="settings.wallpaperSrc"
                      autoplay
                      loop
                      muted
                      class="w-full h-full object-cover"
                    ></video>
                    <div
                      v-else
                      class="w-full h-full bg-cover bg-center"
                      :style="{ backgroundImage: `url('${settings.wallpaperSrc}')` }"
                    ></div>

                    <!-- Live Dimmer Overlay Preview -->
                    <div
                      class="absolute inset-0 bg-black pointer-events-none transition-opacity"
                      :style="{ opacity: settings.wallpaperDim || 0.65 }"
                    ></div>

                    <!-- Mini UI Mock Card in Center to show actual readability -->
                    <div class="absolute inset-0 flex items-center justify-center pointer-events-none p-4">
                      <div class="px-3 py-1.5 rounded-lg bg-card/90 border border-edge shadow-lg backdrop-blur-sm text-center">
                        <span class="text-[11px] font-bold text-white block">Readability Preview</span>
                        <span class="text-[9px] text-accent block">Dimmer: {{ Math.round((settings.wallpaperDim || 0.65) * 100) }}%</span>
                      </div>
                    </div>

                    <!-- Media Type Badge -->
                    <div class="absolute top-2 left-2 z-10 px-2 py-0.5 rounded-md bg-black/70 backdrop-blur-md border border-white/10 text-[10px] font-mono font-bold uppercase text-slate-200">
                      {{ settings.wallpaperType === 'video' ? '🎬 Looping Video' : '🖼️ Custom Image' }}
                    </div>

                    <!-- Action Hover Pills -->
                    <div class="absolute bottom-2 right-2 z-10 flex items-center gap-1.5 opacity-90 group-hover:opacity-100 transition-opacity">
                      <label class="z-btn z-btn-secondary text-[11px] py-1 px-2.5 cursor-pointer shadow-md bg-card/80 hover:bg-card">
                        <span>Change File</span>
                        <input
                          type="file"
                          accept="image/png,image/jpeg,image/webp,video/mp4,video/webm"
                          class="hidden"
                          @change="onWallpaperFileChange"
                        />
                      </label>
                      <button
                        type="button"
                        class="z-btn z-btn-danger text-[11px] py-1 px-2.5 shadow-md"
                        @click="clearCustomWallpaper"
                      >
                        Remove
                      </button>
                    </div>
                  </div>
                </div>

                <!-- Empty State Dropzone -->
                <div v-else>
                  <label class="border border-white/15 hover:border-accent/60 bg-card/40 hover:bg-card/70 transition-all rounded-xl p-5 flex flex-col items-center justify-center text-center cursor-pointer group">
                    <div class="w-10 h-10 rounded-full bg-accent/15 border border-accent/30 flex items-center justify-center text-accent mb-2 group-hover:scale-110 transition-transform shadow-[0_0_12px_var(--color-accent-glow)]">
                      <svg class="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                        <path stroke-linecap="round" stroke-linejoin="round" d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" />
                      </svg>
                    </div>
                    <span class="text-xs font-bold text-white group-hover:text-accent transition-colors">Choose Image or Video Wallpaper</span>
                    <span class="text-[11px] text-slate-400 mt-0.5">Supports PNG, JPG, WebP images or MP4, WebM looping videos</span>
                    <span class="mt-2.5 z-btn z-btn-secondary text-[11px] py-1 px-3">Browse File...</span>
                    <input
                      type="file"
                      accept="image/png,image/jpeg,image/webp,video/mp4,video/webm"
                      class="hidden"
                      @change="onWallpaperFileChange"
                    />
                  </label>
                </div>

                <!-- Contrast Dimmer Slider -->
                <div class="space-y-1.5 pt-1 border-t border-edge/60">
                  <div class="flex items-center justify-between text-xs">
                    <div class="flex items-center gap-1.5">
                      <svg class="w-3.5 h-3.5 text-accent" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                        <path stroke-linecap="round" stroke-linejoin="round" d="M12 3v1m0 16v1m9-9h-1M4 12H3m15.364 6.364l-.707-.707M6.343 6.343l-.707-.707m12.728 0l-.707.707M6.343 17.657l-.707.707M16 12a4 4 0 11-8 0 4 4 0 018 0z" />
                      </svg>
                      <span class="font-semibold text-slate-200">Contrast Dimmer</span>
                    </div>
                    <div class="flex items-center gap-2">
                      <button
                        type="button"
                        class="text-[10px] text-slate-400 hover:text-accent transition-colors underline"
                        @click="resetWallpaperDim"
                      >
                        Reset (65%)
                      </button>
                      <span class="font-mono tabular-nums text-accent font-bold px-1.5 py-0.5 rounded bg-accent/10 border border-accent/20 text-[11px]">
                        {{ Math.round((settings.wallpaperDim || 0.65) * 100) }}%
                      </span>
                    </div>
                  </div>
                  <ZSlider
                    :model-value="settings.wallpaperDim || 0.65"
                    :min="0.2"
                    :max="0.9"
                    :step="0.05"
                    @update:model-value="onWallpaperDimValue"
                  />
                  <div class="flex justify-between text-[10px] text-slate-500 font-mono">
                    <span>Bright (20%)</span>
                    <span>Balanced (65%)</span>
                    <span>Deep Shadow (90%)</span>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- ================= SECTION: ACCESSIBILITY & ERGONOMICS ================= -->
      <div
        v-show="activeCategory === 'all' || activeCategory === 'accessibility'"
        data-setting-section="accessibility"
        class="mb-4 p-4 rounded-2xl bg-well/40 border border-slate-800/80 space-y-4 transition-all"
        :class="highlightedSection === 'accessibility' ? 'ring-2 ring-accent shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
      >
        <div class="flex items-center justify-between pb-2 border-b border-slate-800/60">
          <div class="flex items-center gap-2">
            <div class="w-6 h-6 rounded-lg bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright shadow-[0_0_12px_var(--color-accent-glow)]">
              <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
                <path stroke-linecap="round" stroke-linejoin="round" d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z" />
              </svg>
            </div>
            <div>
              <span class="text-xs font-bold text-white block">{{ $t('accessibility.title') }}</span>
              <span class="text-[10px] text-slate-400">{{ $t('accessibility.subtitle') }}</span>
            </div>
          </div>
          <span class="text-[9px] bg-accent/15 text-accent-bright border border-accent/30 px-2 py-0.5 rounded-full font-bold uppercase tracking-wider font-mono">
            A11Y
          </span>
        </div>

        <!-- Language Selector -->
        <div>
          <div class="flex items-center justify-between mb-1.5">
            <span class="z-label font-semibold text-slate-200 text-xs">{{ $t('settings.language_label') }}</span>
            <span class="text-[10px] font-mono text-cyan-300">{{ currentLocale }}</span>
          </div>
          <select
            :value="currentLocale"
            class="z-input w-full text-xs py-2 px-3 cursor-pointer"
            @change="onLocaleChange($event.target.value)"
          >
            <option v-for="loc in AVAILABLE_LOCALES" :key="loc.code" :value="loc.code">
              {{ loc.flag }} {{ loc.native }} ({{ loc.name }})
            </option>
          </select>
          <p class="z-label mt-1 text-slate-400 text-[11px]">
            {{ $t('settings.language_desc') }}
          </p>
        </div>

        <!-- Typography / Font Preference -->
        <div class="pt-3 border-t border-slate-800/60">
          <div class="flex items-center justify-between mb-2">
            <span class="z-label font-semibold text-slate-200 text-xs">{{ $t('accessibility.font_family_label') }}</span>
          </div>
          <div class="grid grid-cols-1 sm:grid-cols-3 gap-2 mb-2">
            <button
              type="button"
              class="p-2.5 rounded-xl border text-left transition-all cursor-pointer flex flex-col justify-between"
              :class="settings.fontFamily === 'default'
                ? 'border-accent bg-accent/15 text-white shadow-[0_0_12px_var(--color-accent-glow)] font-bold'
                : 'border-edge bg-well/60 text-slate-400 hover:text-white hover:border-accent/40'"
              @click="setFontFamily('default')"
            >
              <span class="text-xs font-semibold block">{{ $t('accessibility.font_default') }}</span>
              <span class="text-[10px] text-slate-400 mt-1">{{ $t('accessibility.font_default_sub') }}</span>
            </button>
            <button
              type="button"
              class="p-2.5 rounded-xl border text-left transition-all cursor-pointer flex flex-col justify-between font-dyslexic"
              :class="settings.fontFamily === 'open-dyslexic'
                ? 'border-accent bg-accent/15 text-white shadow-[0_0_12px_var(--color-accent-glow)] font-bold'
                : 'border-edge bg-well/60 text-slate-400 hover:text-white hover:border-accent/40'"
              @click="setFontFamily('open-dyslexic')"
            >
              <span class="text-xs font-semibold block">{{ $t('accessibility.font_dyslexic') }}</span>
              <span class="text-[10px] text-slate-400 mt-1">{{ $t('accessibility.font_dyslexic_sub') }}</span>
            </button>
            <button
              type="button"
              class="p-2.5 rounded-xl border text-left transition-all cursor-pointer flex flex-col justify-between font-lexend"
              :class="settings.fontFamily === 'lexend'
                ? 'border-accent bg-accent/15 text-white shadow-[0_0_12px_var(--color-accent-glow)] font-bold'
                : 'border-edge bg-well/60 text-slate-400 hover:text-white hover:border-accent/40'"
              @click="setFontFamily('lexend')"
            >
              <span class="text-xs font-semibold block">{{ $t('accessibility.font_lexend') }}</span>
              <span class="text-[10px] text-slate-400 mt-1">{{ $t('accessibility.font_lexend_sub') }}</span>
            </button>
          </div>

          <!-- Typography Live Preview Box -->
          <div class="p-2.5 rounded-xl bg-well/80 border border-edge text-slate-300 text-xs">
            <span class="text-[10px] text-cyan-400 font-mono block mb-1">{{ $t('accessibility.font_preview_label') }}</span>
            <p :class="{ 'font-dyslexic': settings.fontFamily === 'open-dyslexic', 'font-lexend': settings.fontFamily === 'lexend' }">
              {{ $t('accessibility.font_preview') }}
            </p>
          </div>
          <p class="z-label mt-1.5 text-slate-400 text-[11px] leading-relaxed">
            {{ $t('accessibility.font_hint') }}
          </p>
        </div>

        <!-- UI Scaling -->
        <div class="pt-3 border-t border-slate-800/60">
          <div class="flex items-center justify-between mb-1.5">
            <span class="z-label font-semibold text-slate-200 text-xs">{{ $t('accessibility.ui_scale_label') }}</span>
            <span class="text-[10px] font-mono text-cyan-300">{{ Math.round((settings.uiScale || 1.0) * 100) }}%</span>
          </div>
          <div class="grid grid-cols-4 gap-2">
            <button
              v-for="scale in [1.0, 1.15, 1.25, 1.4]"
              :key="scale"
              type="button"
              class="py-1.5 px-2 rounded-xl text-xs font-semibold border text-center transition-all cursor-pointer"
              :class="(settings.uiScale || 1.0) === scale
                ? 'border-accent bg-accent text-accent-ink font-bold shadow-[0_0_10px_var(--color-accent-glow)]'
                : 'border-edge bg-well/60 text-slate-400 hover:text-white hover:border-accent/40'"
              @click="setUiScale(scale)"
            >
              {{ Math.round(scale * 100) }}%
            </button>
          </div>
          <p class="z-label mt-1 text-slate-400 text-[11px]">
            {{ $t('accessibility.ui_scale_desc') }}
          </p>
        </div>

        <!-- High Contrast Mode Toggle -->
        <div class="pt-3 border-t border-slate-800/60">
          <label class="flex items-start gap-3 cursor-pointer select-none group">
            <input
              v-model="settings.highContrast"
              type="checkbox"
              class="zircon-check mt-0.5"
              @change="applyAccessibilitySettings"
            />
            <div>
              <span class="z-label font-semibold text-slate-200 group-hover:text-cyan-300 transition-colors text-xs flex items-center gap-1.5">
                {{ $t('accessibility.high_contrast_label') }}
              </span>
              <p class="z-label mt-1 text-slate-400 text-[11px] leading-relaxed">
                {{ $t('accessibility.high_contrast_desc') }}
              </p>
            </div>
          </label>
        </div>

        <!-- Reduced Motion Toggle -->
        <div class="pt-3 border-t border-slate-800/60">
          <label class="flex items-start gap-3 cursor-pointer select-none group">
            <input
              v-model="settings.reduceMotion"
              type="checkbox"
              class="zircon-check mt-0.5"
              @change="applyAccessibilitySettings"
            />
            <div>
              <span class="z-label font-semibold text-slate-200 group-hover:text-cyan-300 transition-colors text-xs flex items-center gap-1.5">
                {{ $t('accessibility.reduce_motion_label') }}
              </span>
              <p class="z-label mt-1 text-slate-400 text-[11px] leading-relaxed">
                {{ $t('accessibility.reduce_motion_desc') }}
              </p>
            </div>
          </label>
        </div>

        <!-- Colorblind Status Icons Toggle -->
        <div class="pt-3 border-t border-slate-800/60">
          <label class="flex items-start gap-3 cursor-pointer select-none group">
            <input
              v-model="settings.colorblindBadges"
              type="checkbox"
              class="zircon-check mt-0.5"
              @change="applyAccessibilitySettings"
            />
            <div>
              <span class="z-label font-semibold text-slate-200 group-hover:text-cyan-300 transition-colors text-xs flex items-center gap-1.5">
                {{ $t('accessibility.colorblind_badges_label') }}
              </span>
              <p class="z-label mt-1 text-slate-400 text-[11px] leading-relaxed">
                {{ $t('accessibility.colorblind_badges_desc') }}
              </p>
            </div>
          </label>
        </div>
      </div>

      <!-- ================= SECTION: KEYBINDS ================= -->
      <div
        v-show="activeCategory === 'all' || activeCategory === 'keybinds'"
        data-setting-section="keybinds"
        class="mb-4 p-4 rounded-2xl bg-well/40 border border-slate-800/80 space-y-3 transition-all"
        :class="highlightedSection === 'keybinds' ? 'ring-2 ring-accent shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
      >
        <div class="flex items-center justify-between pb-2 border-b border-slate-800/60">
          <div class="flex items-center gap-2">
            <div class="w-6 h-6 rounded-lg bg-cyan-500/15 border border-cyan-400/40 flex items-center justify-center text-cyan-300 shadow-[0_0_12px_rgba(71,210,201,0.2)]">
              <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M12 6V4m0 2a2 2 0 100 4m0-4a2 2 0 110 4m-6 8a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4m6 6v10m6-2a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4" />
              </svg>
            </div>
            <div>
              <span class="text-xs font-bold text-white block">Keybind Library &amp; Sync</span>
              <span class="text-[10px] text-slate-400">Manage control presets and synchronize across all instances</span>
            </div>
          </div>
          <button
            type="button"
            class="px-3 py-1 rounded-xl bg-cyan-500/20 hover:bg-cyan-500/30 text-cyan-300 border border-cyan-400/40 text-xs font-bold transition flex items-center gap-1.5 cursor-pointer shadow-sm"
            @click="showKeybindModal = true"
          >
            <span>Open Keybind Manager</span>
            <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5l7 7-7 7" />
            </svg>
          </button>
        </div>
        <p class="text-[11px] text-slate-400 leading-relaxed">
          Create named keybind layouts (e.g. Competitive FPS, Standard Modded, Handedness presets) and apply them to any instance in one click with automated non-destructive options backup.
        </p>
      </div>

      <!-- ================= SECTION 4B: ZIRKY AI ================= -->
      <div
        v-show="activeCategory === 'all' || activeCategory === 'zirky'"
        data-setting-section="zirky"
        class="mb-4 p-4 rounded-2xl bg-well/40 border border-slate-800/80 space-y-4 transition-all"
        :class="highlightedSection === 'zirky' ? 'ring-2 ring-accent shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
      >
        <div class="flex items-center justify-between pb-2 border-b border-slate-800/60">
          <div class="flex items-center gap-2.5">
            <ZirkyAvatar state="idle" :size="32" />
            <div>
              <span class="text-xs font-bold text-white block">Zirky AI Engine</span>
              <span class="text-[10px] text-slate-400">OpenRouter (live multi-provider catalog) or local Ollama / LM Studio</span>
            </div>
          </div>
          <span
            class="text-[9px] px-2 py-0.5 rounded-full font-bold uppercase tracking-wider font-mono border"
            :class="zirkyConfig.hasApiKey || zirkyConfig.provider === 'ollama' || zirkyConfig.provider === 'lmstudio'
              ? 'bg-accent/15 text-accent-bright border-accent/30'
              : 'bg-well/70 text-slate-400 border-slate-800/80'"
          >
            {{
              zirkyConfig.provider === 'ollama' || zirkyConfig.provider === 'lmstudio'
                ? 'Local'
                : zirkyConfig.hasApiKey
                  ? 'Key Saved'
                  : 'Auth Required'
            }}
          </span>
        </div>

        <!-- Enable / Disable Zirky AI -->
        <div
          class="p-3 rounded-xl bg-well/70 border border-slate-800/80 flex items-center justify-between gap-3 transition-all"
          :class="zirkyFocus === 'disable' ? 'ring-2 ring-accent shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
        >
          <div class="text-[11px] text-slate-300">
            <strong class="text-white block">Enable Zirky AI</strong>
            <span class="text-slate-400">Turn off to completely disable AI features and hide the floating Zirky button.</span>
          </div>
          <button
            type="button"
            class="px-3 py-1.5 rounded-lg text-xs font-bold cursor-pointer border transition-colors shrink-0"
            :class="zirkyForm.enabled
              ? 'bg-accent/20 text-accent-bright border-accent/40'
              : 'bg-well/80 text-slate-400 border-slate-800/80 hover:text-white'"
            @click="zirkyForm.enabled = !zirkyForm.enabled; saveZirkyConfig(false)"
          >
            {{ zirkyForm.enabled ? 'Enabled' : 'Disabled' }}
          </button>
        </div>

        <div
          class="space-y-3 rounded-xl p-2 -m-2 transition-all"
          :class="zirkyFocus === 'provider' || zirkyFocus === 'local' ? 'ring-2 ring-accent bg-accent/5 shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
        >
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <div>
            <label class="text-[11px] font-semibold text-slate-300 block mb-1">Provider</label>
            <div class="flex items-center gap-1 p-1 rounded-xl bg-well/80 border border-slate-800/80">
              <button
                type="button"
                class="flex-1 px-2.5 py-1.5 rounded-lg text-[11px] font-semibold transition-all cursor-pointer"
                :class="zirkyForm.provider === 'openrouter' ? 'bg-accent text-accent-ink shadow-sm' : 'text-slate-300 hover:text-white'"
                @click="selectLauncherZirkyProvider('openrouter')"
              >
                OpenRouter
              </button>
              <button
                type="button"
                class="flex-1 px-2.5 py-1.5 rounded-lg text-[11px] font-semibold transition-all cursor-pointer"
                :class="zirkyForm.provider === 'ollama' ? 'bg-accent text-accent-ink shadow-sm' : 'text-slate-300 hover:text-white'"
                @click="selectLauncherZirkyProvider('ollama')"
              >
                Ollama (Local)
              </button>
              <button
                type="button"
                class="flex-1 px-2.5 py-1.5 rounded-lg text-[11px] font-semibold transition-all cursor-pointer"
                :class="zirkyForm.provider === 'lmstudio' ? 'bg-accent text-accent-ink shadow-sm' : 'text-slate-300 hover:text-white'"
                @click="selectLauncherZirkyProvider('lmstudio')"
              >
                LM Studio
              </button>
            </div>
          </div>
          <div>
            <div class="flex items-center justify-between mb-1">
              <label class="text-[11px] font-semibold text-slate-300">Selected Model</label>
              <button
                type="button"
                class="text-[10px] text-accent-bright hover:text-white font-semibold cursor-pointer"
                :disabled="zirkyModelsLoading"
                @click="fetchZirkyModels"
              >
                {{ zirkyModelsLoading ? 'Refreshing...' : 'Refresh list' }}
              </button>
            </div>
            <select v-model="zirkySelectedDropdown" class="z-input w-full text-xs font-mono" @change="onZirkyDropdownChange">
              <option value="">Provider Default</option>
              <option v-for="m in dropdownZirkyModels" :key="m.id" :value="m.id">
                {{ m.name }}{{ m.pricingLabel ? ` (${m.pricingLabel})` : '' }}
              </option>
              <option value="__custom__">Custom model ID...</option>
            </select>
            <input
              v-if="zirkySelectedDropdown === '__custom__'"
              v-model="zirkyForm.model"
              type="text"
              placeholder="Enter custom model ID"
              class="z-input w-full text-xs font-mono mt-1.5"
            />
          </div>
        </div>

        <!-- OpenRouter One-Click PKCE Connect -->
        <div
          v-if="zirkyForm.provider === 'openrouter'"
          class="p-3 rounded-xl bg-well/70 border border-slate-800/80 flex flex-wrap items-center justify-between gap-2.5"
        >
          <div class="text-[11px] text-slate-300">
            <strong class="text-white block">Connect OpenRouter Account</strong>
            <span class="text-slate-400">Authorize via browser PKCE to auto-provision a user-scoped API key, or paste one below.</span>
          </div>
          <div class="flex items-center gap-2 shrink-0">
            <button
              type="button"
              class="z-btn-accent px-3.5 py-1.5 rounded-lg text-xs font-bold cursor-pointer"
              :disabled="zirkyOauthBusy"
              @click="connectOpenRouterSso"
            >
              {{ zirkyOauthBusy ? 'Waiting for browser...' : 'Connect OpenRouter' }}
            </button>
          </div>
        </div>

        <!-- Live Model Browser -->
        <div class="p-3 rounded-xl bg-well/60 border border-slate-800/80 space-y-2.5">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <span class="text-[11px] font-bold text-slate-200">
              Live Model Browser
              <span class="text-slate-500 font-normal">({{ filteredZirkyModels.length }} shown)</span>
            </span>
            <div class="flex items-center gap-2">
              <label v-if="zirkyForm.provider === 'openrouter'" class="flex items-center gap-1.5 text-[11px] text-slate-300 cursor-pointer">
                <input v-model="zirkyFreeOnly" type="checkbox" class="zircon-check" />
                Free only
              </label>
              <button
                type="button"
                class="px-2.5 py-1 rounded-lg text-[11px] bg-well/70 border border-slate-800/80 text-slate-300 hover:text-white hover:border-slate-700 cursor-pointer"
                :disabled="zirkyModelsLoading"
                @click="fetchZirkyModels"
              >
                {{ zirkyModelsLoading ? 'Loading...' : 'Refresh Models' }}
              </button>
            </div>
          </div>

          <input
            v-model="zirkyModelSearch"
            type="text"
            placeholder="Search live models (e.g. claude, gpt, llama, :free)..."
            class="z-input w-full text-xs"
          />

          <div v-if="zirkyModelsError" class="text-[11px] text-amber-300">
            {{ zirkyModelsError }}
          </div>

          <div v-else-if="filteredZirkyModels.length" class="max-h-44 overflow-y-auto space-y-1 pr-1">
            <button
              v-for="m in filteredZirkyModels"
              :key="m.id"
              type="button"
              class="w-full text-left px-2.5 py-1.5 rounded-lg text-xs flex items-center justify-between gap-2 transition-colors cursor-pointer border"
              :class="zirkyForm.model === m.id
                ? 'bg-accent/20 border-accent/50 text-white'
                : 'bg-well/70 border-slate-800/80 text-slate-300 hover:border-accent/40 hover:text-white'"
              @click="zirkyForm.model = m.id"
            >
              <div class="min-w-0 truncate">
                <span class="font-semibold">{{ m.name }}</span>
                <span v-if="m.name !== m.id" class="text-[10px] text-slate-500 font-mono ml-1.5">{{ m.id }}</span>
              </div>
              <div class="flex items-center gap-1.5 shrink-0">
                <span
                  v-if="m.pricingLabel"
                  class="text-[10px] px-1.5 py-0.5 rounded font-mono"
                  :class="m.isFree ? 'bg-emerald-500/20 text-emerald-300' : 'bg-well/80 border border-slate-800/80 text-slate-300'"
                >
                  {{ m.pricingLabel }}
                </span>
                <span v-if="m.contextLength" class="text-[10px] text-slate-500 font-mono">
                  {{ Math.round(m.contextLength / 1000) }}k
                </span>
              </div>
            </button>
          </div>
        </div>

        <div v-if="zirkyForm.provider !== 'ollama' && zirkyForm.provider !== 'lmstudio'">
          <label class="text-[11px] font-semibold text-slate-300 block mb-1">
            API Key
            <span v-if="zirkyConfig.hasApiKey" class="text-[10px] text-accent-bright font-mono ml-1.5">
              (Saved: {{ zirkyConfig.apiKeyMasked }})
            </span>
          </label>
          <input
            v-model="zirkyForm.apiKey"
            type="password"
            placeholder="Paste API key or use OAuth connect above"
            class="z-input w-full text-xs font-mono"
          />
        </div>

        <div v-if="zirkyForm.provider === 'ollama' || zirkyForm.provider === 'lmstudio'">
          <label class="text-[11px] font-semibold text-slate-300 block mb-1">Custom Base URL (optional)</label>
          <input
            v-model="zirkyForm.baseUrl"
            type="text"
            :placeholder="zirkyForm.provider === 'ollama' ? 'http://127.0.0.1:11434/v1' : 'http://127.0.0.1:1234/v1'"
            class="z-input w-full text-xs font-mono"
          />
        </div>

        <div class="flex items-center justify-between pt-1">
          <span class="text-[11px] text-accent-bright">{{ zirkySaveStatus }}</span>
          <div class="flex items-center gap-2">
            <button
              v-if="zirkyConfig.hasApiKey"
              type="button"
              class="px-3 py-1.5 rounded-lg text-xs border border-rose-500/40 text-rose-300 hover:bg-rose-500/15 cursor-pointer"
              @click="saveZirkyConfig(true)"
            >
              Clear Key
            </button>
            <button
              type="button"
              class="z-btn-accent px-3.5 py-1.5 rounded-lg text-xs font-bold cursor-pointer"
              :disabled="zirkySaving"
              @click="saveZirkyConfig(false)"
            >
              {{ zirkySaving ? 'Saving...' : 'Save Zirky AI' }}
            </button>
          </div>
        </div>
        </div>
      </div>

      <!-- ================= SECTION 4: CLOUD & INTEGRATIONS ================= -->
      <div
        v-show="activeCategory === 'all' || activeCategory === 'integrations'"
        data-setting-section="integrations"
        class="mb-4 p-4 rounded-2xl bg-well/40 border border-slate-800/80 space-y-4 transition-all"
        :class="highlightedSection === 'integrations' ? 'ring-2 ring-accent shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
      >
        <div class="flex items-center justify-between pb-2 border-b border-slate-800/60">
          <div class="flex items-center gap-2">
            <div class="w-6 h-6 rounded-lg bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright shadow-[0_0_12px_var(--color-accent-glow)]">
              <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M3 15a4 4 0 004 4h9a5 5 0 10-.1-9.999 5.002 5.002 0 00-9.78 2.096A4.001 4.001 0 003 15z" />
              </svg>
            </div>
            <div>
              <span class="text-xs font-bold text-white block">Cloud &amp; Integrations</span>
              <span class="text-[10px] text-slate-400">OneDrive synchronization and Discord RPC presence</span>
            </div>
          </div>
          <span class="text-[9px] bg-accent/15 text-accent-bright border border-accent/30 px-2 py-0.5 rounded-full font-bold uppercase tracking-wider font-mono">
            Connected
          </span>
        </div>

        <!-- OneDrive Cloud Sync & Universal Backup -->
        <div class="space-y-3">
          <div class="flex items-center justify-between">
            <div class="flex items-center gap-2">
              <span class="z-label font-semibold text-slate-200 text-xs">{{ $t('settings.onedrive.title') }}</span>
              <span
                class="text-[9px] font-mono px-2 py-0.5 rounded-full font-bold uppercase tracking-wider"
                :class="cloudSyncStatus?.available ? 'bg-accent/15 text-accent-bright border border-accent/30 shadow-[0_0_8px_var(--color-accent-glow)]' : 'bg-slate-800 text-slate-400 border border-slate-700'"
              >
                {{ cloudSyncStatus?.available ? $t('settings.onedrive.connected') : $t('settings.onedrive.not_detected') }}
              </span>
            </div>

            <button
              v-if="cloudSyncStatus?.available"
              type="button"
              class="text-[11px] font-semibold text-slate-400 hover:text-white flex items-center gap-1.5 transition-colors cursor-pointer"
              @click="fetchCloudSyncStatus"
              :title="$t('settings.onedrive.refresh')"
            >
              <svg class="w-3.5 h-3.5 text-slate-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
              </svg>
              <span>{{ $t('settings.onedrive.refresh') }}</span>
            </button>
          </div>

          <p class="z-label text-slate-400 text-[11px] leading-relaxed">
            {{ $t('settings.onedrive.desc') }}
          </p>

          <!-- Primary Backup Action Button -->
          <div class="flex items-center gap-3 pt-0.5">
            <button
              type="button"
              class="z-btn-accent text-xs px-4 py-2.5 rounded-xl font-bold flex items-center gap-2 shadow-md hover:shadow-[0_0_16px_var(--color-accent-glow)] transition-all cursor-pointer active:scale-95 disabled:opacity-50 disabled:pointer-events-none"
              :disabled="syncingCloud || !cloudSyncStatus?.available"
              @click="triggerCloudBackup"
            >
              <span v-if="syncingCloud" class="w-3.5 h-3.5 border-2 border-accent-ink border-t-transparent rounded-full animate-spin"></span>
              <svg v-else class="w-4 h-4 fill-none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2.2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M3 15a4 4 0 004 4h9a5 5 0 10-.1-9.999 5.002 5.002 0 00-9.78 2.096A4.001 4.001 0 003 15z" />
                <path stroke-linecap="round" stroke-linejoin="round" d="M12 12v6m0-6l-2.5 2.5m2.5-2.5l2.5 2.5" />
              </svg>
              <span>{{ syncingCloud ? $t('settings.onedrive.backing_up') : $t('settings.onedrive.backup_now') }}</span>
            </button>

            <span v-if="cloudSyncStatus?.lastSyncTimestamp" class="text-[11px] font-mono text-slate-400">
              {{ $t('settings.onedrive.last_backup', { time: formatRelativeTime(cloudSyncStatus.lastSyncTimestamp) }) }}
            </span>
          </div>

          <!-- Status & Sync Folder Readout -->
          <div v-if="cloudSyncStatus?.available" class="bg-well/70 border border-slate-800 rounded-xl p-3 mb-2 text-xs space-y-2">
            <div class="flex items-center justify-between text-[11px] text-slate-400">
              <span class="flex items-center gap-1.5">
                <span class="w-2 h-2 rounded-full bg-emerald-400 animate-pulse"></span>
                {{ $t('settings.onedrive.local_dir') }}
                <strong class="text-slate-200 font-mono select-all">{{ cloudSyncStatus.syncDir }}</strong>
              </span>
              <span v-if="cloudSyncStatus.lastSyncTimestamp" class="font-mono text-slate-500">
                {{ $t('settings.onedrive.last_backup', { time: formatRelativeTime(cloudSyncStatus.lastSyncTimestamp) }) }}
              </span>
            </div>

            <!-- Cloud Backups List -->
            <div v-if="cloudBackups.length > 0" class="pt-2 border-t border-slate-800/80 space-y-1.5">
              <div class="text-[10px] uppercase font-bold text-slate-400 font-mono tracking-wider flex items-center justify-between">
                <span>{{ $t('settings.onedrive.history_title', { count: cloudBackups.length }) }}</span>
                <span>{{ fmtBytes(cloudSyncStatus.totalCloudBytes) }} Total</span>
              </div>
              <div class="max-h-36 overflow-y-auto space-y-1 pr-1 custom-scrollbar">
                <div
                  v-for="b in cloudBackups"
                  :key="b.filename"
                  class="bg-slate-950/70 border border-slate-800/80 rounded-lg px-2.5 py-1.5 flex items-center justify-between text-xs hover:border-slate-700 transition"
                >
                  <div class="flex items-center gap-2 min-w-0">
                    <svg class="w-3.5 h-3.5 text-accent-bright shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                      <path stroke-linecap="round" stroke-linejoin="round" d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" />
                    </svg>
                    <span class="font-mono text-[11px] text-slate-200 truncate">{{ b.filename }}</span>
                    <span class="text-[10px] text-slate-500 font-mono shrink-0">{{ fmtBytes(b.sizeBytes) }}</span>
                  </div>
                  <button
                    class="text-[10px] font-bold text-accent-bright hover:text-white bg-accent/15 hover:bg-accent/25 border border-accent/30 px-2.5 py-1 rounded-lg transition shrink-0 cursor-pointer shadow-sm active:scale-95"
                    :disabled="restoringCloud"
                    @click="restoreCloudBackup(b.filename)"
                  >
                    {{ restoringCloud ? $t('settings.onedrive.restoring') : $t('settings.onedrive.restore_btn') }}
                  </button>
                </div>
              </div>
            </div>
            <div v-else class="text-[11px] text-slate-500 italic pt-1">
              {{ $t('settings.onedrive.no_backups') }}
            </div>
          </div>

          <div v-else class="bg-amber-950/20 border border-amber-500/30 rounded-xl p-3 text-xs text-amber-300 flex items-start gap-2">
            <svg class="w-4 h-4 text-amber-400 shrink-0 mt-0.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
            </svg>
            <div>
              <strong>{{ $t('settings.onedrive.not_detected_title') }}</strong>
              {{ $t('settings.onedrive.not_detected_desc') }}
            </div>
          </div>
        </div>

        <!-- Discord Rich Presence & Privacy Modes -->
        <div class="pt-3 border-t border-slate-800/60">
          <div class="flex items-center justify-between mb-2">
            <div class="flex items-center gap-2">
              <div class="w-6 h-6 rounded-lg bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright shadow-[0_0_12px_var(--color-accent-glow)]">
                <svg class="w-3.5 h-3.5 fill-current" viewBox="0 0 24 24">
                  <path d="M20.317 4.37a19.791 19.791 0 0 0-4.885-1.515.074.074 0 0 0-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 0 0-5.487 0 12.64 12.64 0 0 0-.617-1.25.077.077 0 0 0-.079-.037A19.736 19.736 0 0 0 3.677 4.37a.07.07 0 0 0-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 0 0 .031.057 19.9 19.9 0 0 0 5.993 3.03.078.078 0 0 0 .084-.028c.462-.63.874-1.295 1.226-1.994.021-.041.001-.09-.041-.106a13.107 13.107 0 0 1-1.872-.892.077.077 0 0 1-.008-.128 10.2 10.2 0 0 0 .372-.292.074.074 0 0 1 .077-.01c3.929 1.793 8.18 1.793 12.061 0a.074.074 0 0 1 .078.01c.12.098.246.198.373.292a.077.077 0 0 1-.006.127 12.299 12.299 0 0 1-1.873.894.077.077 0 0 0-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 0 0 .084.028 19.839 19.839 0 0 0 6.002-3.03.077.077 0 0 0 .032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 0 0-.031-.028zM8.02 15.33c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.956-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.956 2.418-2.157 2.418zm7.975 0c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.955-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.946 2.418-2.157 2.418z" />
                </svg>
              </div>
              <span class="z-label font-semibold text-slate-200 text-xs">{{ $t('settings.discord.enable_label') }}</span>
            </div>
            <label class="flex items-center gap-2 cursor-pointer select-none">
              <span class="text-xs text-slate-400 font-medium">{{ settings.discordRpc ? $t('settings.discord.status_enabled') : $t('settings.discord.status_disabled') }}</span>
              <input
                v-model="settings.discordRpc"
                type="checkbox"
                class="zircon-check"
              />
            </label>
          </div>
          <p class="z-label text-slate-400 text-[11px] mb-2.5">
            {{ $t('settings.discord.desc') }}
          </p>

          <!-- Privacy Modes (when enabled) -->
          <div v-if="settings.discordRpc" class="space-y-2">
            <!-- Public Mode -->
            <button
              type="button"
              class="w-full flex items-start gap-3 p-3 rounded-xl border text-left transition-all cursor-pointer group"
              :class="settings.discordRpcMode === 'public'
                ? 'border-accent bg-accent/10 shadow-[0_0_12px_var(--color-accent-glow)] ring-1 ring-accent/30'
                : 'border-slate-800/80 bg-well/70 hover:border-accent/40 hover:bg-well'"
              @click="settings.discordRpcMode = 'public'"
            >
              <div
                class="mt-0.5 w-4 h-4 rounded-full border flex items-center justify-center shrink-0 transition-colors"
                :class="settings.discordRpcMode === 'public' ? 'border-accent bg-accent/20' : 'border-slate-600'"
              >
                <div v-if="settings.discordRpcMode === 'public'" class="w-2 h-2 rounded-full bg-accent shadow-[0_0_6px_var(--color-accent-glow)]"></div>
              </div>
              <div class="flex-1 min-w-0">
                <div class="flex items-center gap-2">
                  <span class="text-xs font-bold transition-colors" :class="settings.discordRpcMode === 'public' ? 'text-white' : 'text-slate-300 group-hover:text-white'">
                    {{ $t('settings.discord.mode_public_title') }}
                  </span>
                  <span class="text-[9px] font-bold text-cyan-300 font-mono bg-cyan-500/15 border border-cyan-500/30 px-1.5 py-0.2 rounded">
                    {{ $t('settings.discord.mode_public_badge') }}
                  </span>
                </div>
                <div class="text-[11px] text-slate-400 mt-0.5">
                  {{ $t('settings.discord.mode_public_desc') }}
                </div>
              </div>
            </button>

            <!-- Presence Only Mode -->
            <button
              type="button"
              class="w-full flex items-start gap-3 p-3 rounded-xl border text-left transition-all cursor-pointer group"
              :class="settings.discordRpcMode === 'presence_only'
                ? 'border-accent bg-accent/10 shadow-[0_0_12px_var(--color-accent-glow)] ring-1 ring-accent/30'
                : 'border-slate-800/80 bg-well/70 hover:border-accent/40 hover:bg-well'"
              @click="settings.discordRpcMode = 'presence_only'"
            >
              <div
                class="mt-0.5 w-4 h-4 rounded-full border flex items-center justify-center shrink-0 transition-colors"
                :class="settings.discordRpcMode === 'presence_only' ? 'border-accent bg-accent/20' : 'border-slate-600'"
              >
                <div v-if="settings.discordRpcMode === 'presence_only'" class="w-2 h-2 rounded-full bg-accent shadow-[0_0_6px_var(--color-accent-glow)]"></div>
              </div>
              <div class="flex-1 min-w-0">
                <span class="text-xs font-bold transition-colors" :class="settings.discordRpcMode === 'presence_only' ? 'text-white' : 'text-slate-300 group-hover:text-white'">
                  {{ $t('settings.discord.mode_presence_title') }}
                </span>
                <div class="text-[11px] text-slate-400 mt-0.5">
                  {{ $t('settings.discord.mode_presence_desc') }}
                </div>
              </div>
            </button>

            <!-- Incognito Mode -->
            <button
              type="button"
              class="w-full flex items-start gap-3 p-3 rounded-xl border text-left transition-all cursor-pointer group"
              :class="settings.discordRpcMode === 'incognito'
                ? 'border-accent bg-accent/10 shadow-[0_0_12px_var(--color-accent-glow)] ring-1 ring-accent/30'
                : 'border-slate-800/80 bg-well/70 hover:border-accent/40 hover:bg-well'"
              @click="settings.discordRpcMode = 'incognito'"
            >
              <div
                class="mt-0.5 w-4 h-4 rounded-full border flex items-center justify-center shrink-0 transition-colors"
                :class="settings.discordRpcMode === 'incognito' ? 'border-accent bg-accent/20' : 'border-slate-600'"
              >
                <div v-if="settings.discordRpcMode === 'incognito'" class="w-2 h-2 rounded-full bg-accent shadow-[0_0_6px_var(--color-accent-glow)]"></div>
              </div>
              <div class="flex-1 min-w-0">
                <span class="text-xs font-bold transition-colors" :class="settings.discordRpcMode === 'incognito' ? 'text-white' : 'text-slate-300 group-hover:text-white'">
                  {{ $t('settings.discord.mode_incognito_title') }}
                </span>
                <div class="text-[11px] text-slate-400 mt-0.5">
                  {{ $t('settings.discord.mode_incognito_desc') }}
                </div>
              </div>
            </button>
          </div>
        </div>

        <!-- Anonymous Telemetry & Crash Reports -->
        <div class="pt-3 border-t border-slate-800/60">
          <div class="flex items-center justify-between mb-1.5">
            <div class="flex items-center gap-2">
              <div class="w-6 h-6 rounded-lg bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright shadow-[0_0_12px_var(--color-accent-glow)]">
                <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
                </svg>
              </div>
              <span class="z-label font-semibold text-slate-200 text-xs">Anonymous Telemetry &amp; Crash Reports</span>
            </div>
            <label class="flex items-center gap-2 cursor-pointer select-none">
              <span class="text-xs text-slate-400 font-medium">{{ settings.telemetryEnabled ? 'Enabled' : 'Disabled' }}</span>
              <input
                v-model="settings.telemetryEnabled"
                type="checkbox"
                class="zircon-check"
              />
            </label>
          </div>
          <p class="z-label text-slate-400 text-[11px] mb-2.5">
            Sends anonymous 24h usage heartbeats and scrubbed crash reports to telemetry.zirconmc.net. All OS usernames, passwords, IPs, and tokens are stripped locally before sending, and logs auto-expire after 90 days.
          </p>
          <div class="flex flex-wrap items-center gap-2">
            <button
              type="button"
              class="px-2.5 py-1 rounded-lg text-[11px] font-medium text-slate-300 bg-white/5 hover:bg-white/10 border border-white/10 transition-colors cursor-pointer"
              @click="toggleSampleTelemetry"
            >
              {{ showSampleTelemetry ? 'Hide sample payload' : 'View sample payload' }}
            </button>
            <button
              type="button"
              class="px-2.5 py-1 rounded-lg text-[11px] font-medium text-rose-300 bg-rose-500/10 hover:bg-rose-500/20 border border-rose-500/30 transition-colors cursor-pointer disabled:opacity-50"
              :disabled="deletingTelemetry"
              @click="deleteMyTelemetry"
            >
              {{ deletingTelemetry ? 'Deleting...' : 'Reset & Delete My Data' }}
            </button>
            <a
              href="https://zirconmc.net/privacy"
              target="_blank"
              rel="noopener noreferrer"
              class="text-[11px] text-accent-bright hover:underline ml-auto"
            >
              Privacy Policy
            </a>
          </div>
          <pre
            v-if="showSampleTelemetry"
            class="mt-2.5 p-2.5 rounded-xl bg-black/40 border border-slate-800/80 text-[11px] text-slate-300 font-mono overflow-x-auto"
          >{{ sampleTelemetryJson }}</pre>
          <p v-if="telemetryActionMsg" class="mt-1.5 text-[11px] text-accent-bright">
            {{ telemetryActionMsg }}
          </p>
        </div>
      </div>

      <!-- ================= SECTION 5: ADVANCED JAVA & ENGINE ================= -->
      <div
        v-show="activeCategory === 'all' || activeCategory === 'java'"
        data-setting-section="java"
        class="mb-4 p-4 rounded-2xl bg-well/40 border border-slate-800/80 space-y-4 transition-all"
        :class="highlightedSection === 'java' ? 'ring-2 ring-accent shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
      >
        <div class="flex items-center justify-between pb-2 border-b border-slate-800/60">
          <div class="flex items-center gap-2">
            <div class="w-6 h-6 rounded-lg bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright shadow-[0_0_12px_var(--color-accent-glow)]">
              <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M10 20l4-16m4 4l4 4-4 4M6 16l-4-4 4-4" />
              </svg>
            </div>
            <div>
              <span class="text-xs font-bold text-white block">{{ $t('settings.java.title') }}</span>
              <span class="text-[10px] text-slate-400">{{ $t('settings.java.subtitle') }}</span>
            </div>
          </div>
          <span class="text-[9px] bg-accent/15 text-accent-bright border border-accent/30 px-2 py-0.5 rounded-full font-bold uppercase tracking-wider font-mono">
            JVM / GC
          </span>
        </div>

        <!-- Java Path Override -->
        <div>
          <div class="flex items-center justify-between mb-1.5">
            <span class="z-label font-semibold text-slate-300 text-xs">{{ $t('settings.java.custom_path_label') }}</span>
            <button
              v-if="settings.javaPathOverride"
              class="text-[10px] text-cyan-400 hover:text-cyan-300 transition-colors cursor-pointer"
              @click="settings.javaPathOverride = ''"
            >
              {{ $t('settings.java.reset_auto') }}
            </button>
          </div>
          <div class="flex gap-2">
            <input
              v-model="settings.javaPathOverride"
              class="z-input flex-1 font-mono text-xs"
              :placeholder="$t('settings.java.auto_placeholder')"
            />
            <button
              type="button"
              class="z-btn-ghost text-xs px-3 py-1.5 rounded-xl border border-slate-700 hover:border-cyan-400 hover:text-cyan-300 shrink-0 cursor-pointer"
              @click="browseJavaPath"
            >
              {{ $t('settings.java.browse_btn') }}
            </button>
          </div>
          <p class="z-label mt-1 text-slate-400 text-[11px]">
            {{ $t('settings.java.custom_path_desc') }}
          </p>
        </div>

        <!-- JVM Arguments & GC Presets -->
        <div class="pt-3 border-t border-slate-800/60">
          <div class="flex items-center justify-between mb-1.5">
            <span class="z-label font-semibold text-slate-300 text-xs">{{ $t('settings.java.custom_args_label') }}</span>
            <button
              class="text-[10px] text-cyan-400 hover:text-cyan-300 font-mono transition-colors cursor-pointer"
              @click="applyJvmPreset('clear')"
            >
              {{ $t('settings.java.clear_custom_args') }}
            </button>
          </div>
          <div class="flex flex-wrap gap-1.5 mb-2">
            <button
              type="button"
              class="px-2.5 py-1 rounded-lg text-[10px] font-bold bg-accent/20 text-accent-bright border border-accent/40 hover:bg-accent/30 shadow-[0_0_10px_var(--color-accent-glow)] flex items-center gap-1.5 transition-all cursor-pointer"
              :title="$t('settings.java.autotune_tooltip')"
              @click="applyJvmPreset('autotune')"
            >
              <svg class="w-3 h-3 fill-current" viewBox="0 0 24 24">
                <path d="M13 10V3L4 14h7v7l9-11h-7z" />
              </svg>
              <span>{{ $t('settings.java.autotune_btn') }}</span>
            </button>
            <button
              type="button"
              class="z-btn-ghost text-[10px] px-2 py-0.5 rounded-lg border border-slate-700/80 hover:border-cyan-400/50 hover:text-cyan-300 cursor-pointer"
              @click="applyJvmPreset('zgc')"
            >
              {{ $t('settings.java.zgc_btn') }}
            </button>
            <button
              type="button"
              class="z-btn-ghost text-[10px] px-2 py-0.5 rounded-lg border border-slate-700/80 hover:border-cyan-400/50 hover:text-cyan-300 cursor-pointer"
              @click="applyJvmPreset('aikar')"
            >
              {{ $t('settings.java.aikar_btn') }}
            </button>
            <button
              type="button"
              class="z-btn-ghost text-[10px] px-2 py-0.5 rounded-lg border border-slate-700/80 hover:border-emerald-400/50 hover:text-emerald-300 flex items-center gap-1 cursor-pointer"
              @click="applyJvmPreset('battery')"
            >
              <svg class="w-3 h-3 text-emerald-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                <rect x="2" y="7" width="16" height="10" rx="2" />
                <path d="M22 11v2" stroke-linecap="round" />
              </svg>
              <span>{{ $t('settings.java.battery_btn') }}</span>
            </button>
            <button
              type="button"
              class="z-btn-ghost text-[10px] px-2 py-0.5 rounded-lg border border-slate-700/80 hover:border-cyan-400/50 hover:text-cyan-300 cursor-pointer"
              @click="applyJvmPreset('default')"
            >
              {{ $t('settings.java.default_btn') }}
            </button>
          </div>
          <textarea
            v-model="settings.customJvmArgs"
            rows="2"
            class="z-input w-full font-mono text-xs p-2 leading-relaxed resize-y"
            :placeholder="$t('settings.java.custom_args_placeholder')"
          ></textarea>
          <p class="z-label mt-1 text-slate-400 text-[11px]">
            {{ $t('settings.java.custom_args_hint') }}
          </p>
        </div>

        <!-- OS-Level Mod Sandboxing (AppContainer / Seatbelt / Bubblewrap) -->
        <div class="pt-3 border-t border-slate-800/60">
          <label class="flex items-start gap-3 cursor-pointer select-none group">
            <input
              v-model="settings.sandboxMode"
              type="checkbox"
              class="zircon-check mt-0.5"
              :disabled="!sandboxStatus.supported"
            />
            <div>
              <span class="z-label font-semibold text-slate-200 group-hover:text-accent-bright transition-colors text-xs flex items-center gap-1.5 flex-wrap">
                OS Mod Sandbox
                <span class="text-[9px] font-mono bg-accent/15 text-accent-bright border border-accent/35 px-1.5 py-0.5 rounded font-semibold">
                  {{ sandboxStatus.backend }}
                </span>
                <span class="text-[9px] font-mono bg-slate-800 text-slate-300 border border-slate-700 px-1.5 py-0.5 rounded">
                  EXPERIMENTAL
                </span>
              </span>
              <p class="z-label mt-1 text-slate-400 text-[11px] leading-relaxed">
                {{ sandboxStatus.detail }}
              </p>
            </div>
          </label>
        </div>

        <!-- P2P Join-by-Code Custom Mods Developer Mode Toggle -->
        <div class="pt-3 border-t border-slate-800/60">
          <label class="flex items-start gap-3 cursor-pointer select-none group">
            <input
              v-model="settings.allowUnverifiedP2pMods"
              type="checkbox"
              class="zircon-check mt-0.5"
            />
            <div>
              <span class="z-label font-semibold text-slate-200 group-hover:text-amber-300 transition-colors text-xs flex items-center gap-1.5">
                {{ $t('settings.java.developer_mode') }}
                <span class="text-[9px] font-mono bg-amber-500/10 text-amber-400 border border-amber-500/30 px-1 py-0.2 rounded font-semibold">{{ $t('settings.java.developer_mode_badge') }}</span>
              </span>
              <p class="z-label mt-1 text-slate-400 text-[11px] leading-relaxed">
                {{ $t('settings.java.developer_mode_desc') }}
              </p>
            </div>
          </label>
        </div>
      </div>

      <!-- ================= SECTION 6: LAUNCHER DIAGNOSTICS & LOGS ================= -->
      <div
        v-show="activeCategory === 'all' || activeCategory === 'diagnostics'"
        data-setting-section="diagnostics"
        class="mb-4 p-4 rounded-2xl bg-well/40 border border-slate-800/80 space-y-3 transition-all"
        :class="highlightedSection === 'diagnostics' ? 'ring-2 ring-accent shadow-[0_0_20px_var(--color-accent-glow)]' : ''"
      >
        <div class="flex items-center justify-between pb-2 border-b border-slate-800/60">
          <div class="flex items-center gap-2">
            <div class="w-6 h-6 rounded-lg bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright shadow-[0_0_12px_var(--color-accent-glow)]">
              <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
              </svg>
            </div>
            <div>
              <span class="text-xs font-bold text-white block">{{ $t('settings.diagnostics.title') }}</span>
              <span class="text-[10px] text-slate-400">{{ $t('settings.diagnostics.subtitle') }}</span>
            </div>
          </div>
          <div class="flex gap-1.5">
            <button class="z-btn-ghost text-[10px] px-2 py-0.5 rounded cursor-pointer" @click="refreshLogs">{{ $t('settings.diagnostics.refresh') }}</button>
            <button class="z-btn-ghost text-[10px] px-2 py-0.5 rounded cursor-pointer" @click="copyLogs">{{ $t('common.copy') }}</button>
            <button class="z-btn-ghost text-[10px] px-2 py-0.5 rounded hover:text-red-400 cursor-pointer" @click="clearLogs">{{ $t('common.clear') }}</button>
          </div>
        </div>

        <pre class="bg-black/40 backdrop-blur-md border border-slate-800/80 rounded-xl p-3 text-[10px] font-mono leading-relaxed text-slate-300 h-40 overflow-y-auto whitespace-pre-wrap select-text shadow-inner">{{ logText || $t('settings.diagnostics.empty') }}</pre>
        <p v-if="copiedAt" class="z-label text-cyan-300 font-medium text-xs">{{ copiedAt }}</p>
      </div>

      <!-- Legal & EULA Information -->
      <div class="mb-4 p-4 rounded-2xl bg-well/40 border border-slate-800/80 flex items-center justify-between">
        <div class="flex items-center gap-2.5">
          <div class="w-6 h-6 rounded-lg bg-cyan-500/15 border border-cyan-500/40 flex items-center justify-center text-cyan-400 shrink-0">
            <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
              <path stroke-linecap="round" stroke-linejoin="round" d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" />
            </svg>
          </div>
          <div>
            <span class="text-xs font-bold text-white block">Licensing &amp; Legal Terms</span>
            <span class="text-[10px] text-slate-400">Business Source License 1.1 (BSL-1.1)</span>
          </div>
        </div>
        <button
          type="button"
          class="z-btn-ghost text-xs px-3 py-1.5 rounded-xl border border-slate-700/80 hover:border-cyan-500/40 text-cyan-300 hover:text-white transition cursor-pointer"
          @click="openEulaModal"
        >
          View EULA
        </button>
      </div>

    </div>

    <!-- Right Column: Last Played Minecraft Instance Log -->
    <div class="z-piece-right w-full xl:flex-1 z-card flex flex-col p-6 min-w-[360px]">
      <div class="flex items-center justify-between mb-3">
        <div>
          <h3 class="text-white font-bold text-base">{{ $t('settings.mc_log.title') }}</h3>
          <p class="text-xs text-slate-400 mt-0.5">
            <span v-if="mcLog" class="inline-flex items-center gap-1.5">
              <span class="text-cyan-300 font-bold">{{ mcLog.instanceName }}</span>
              <span class="bg-slate-900 text-[10px] px-2 py-0.5 rounded-md text-slate-300 border border-slate-800 uppercase font-mono font-bold">{{ mcLog.instanceType }}</span>
            </span>
            <span v-else>{{ $t('settings.mc_log.no_log') }}</span>
          </p>
        </div>
        <div class="flex gap-2">
          <button class="z-btn-ghost text-[11px] px-2.5 py-1 rounded-lg" @click="refreshMcLog">{{ $t('common.refresh') }}</button>
          <button class="z-btn-ghost text-[11px] px-2.5 py-1 rounded-lg" @click="copyMcLogs">{{ $t('common.copy') }}</button>
          <button class="z-btn-ghost text-[11px] px-2.5 py-1 rounded-lg hover:text-red-400" @click="clearMcLogs">{{ $t('common.clear') }}</button>
        </div>
      </div>

      <!-- Filters (Info, Warnings, Errors + Search) -->
      <div class="flex flex-wrap items-center gap-3 mt-1 pt-3 border-t border-slate-800/80">
        <input
          v-model="mcSearchQuery"
          type="text"
          :placeholder="$t('settings.mc_log.filter_placeholder')"
          class="z-input px-3.5 py-1.5 text-xs text-white placeholder-slate-500 flex-1 min-w-[160px]"
        />
        <div class="flex items-center gap-3 text-xs">
          <label class="flex items-center gap-1.5 cursor-pointer text-slate-300 hover:text-white select-none">
            <input type="checkbox" v-model="mcFilters.info" class="zircon-check" /> {{ $t('settings.mc_log.filter_info') }}
          </label>
          <label class="flex items-center gap-1.5 cursor-pointer text-yellow-400 hover:text-yellow-300 select-none">
            <input type="checkbox" v-model="mcFilters.warnings" class="zircon-check" /> {{ $t('settings.mc_log.filter_warnings') }}
          </label>
          <label class="flex items-center gap-1.5 cursor-pointer text-red-400 hover:text-red-300 select-none">
            <input type="checkbox" v-model="mcFilters.errors" class="zircon-check" /> {{ $t('settings.mc_log.filter_errors') }}
          </label>
          <label class="flex items-center gap-1.5 cursor-pointer text-slate-400 hover:text-slate-200 select-none ml-auto">
            <input type="checkbox" v-model="autoScroll" class="zircon-check" /> {{ $t('settings.mc_log.auto_scroll') }}
          </label>
        </div>
      </div>

      <!-- Log Terminal Box -->
      <div
        ref="mcLogBox"
        class="bg-black/40 backdrop-blur-md border border-slate-800/80 rounded-xl p-4 text-[11px] font-mono leading-relaxed min-h-[300px] max-h-[440px] overflow-y-auto whitespace-pre-wrap space-y-1 mt-3.5 select-text shadow-inner"
      >
        <template v-if="filteredMcLogLines.length > 0">
          <div
            v-for="(line, idx) in filteredMcLogLines"
            :key="idx"
            :class="mcLogColor(line)"
          >{{ line }}</div>
        </template>
        <p v-else-if="mcLogLines.length > 0" class="text-slate-500 text-xs italic">
          No log lines match current filters.
        </p>
        <p v-else class="text-slate-500 text-xs italic">
          No log output captured yet. Launch a server or offline instance to view logs.
        </p>
      </div>

      <div class="flex items-center justify-between text-[10px] text-slate-500 font-mono mt-2 px-1">
        <span>Showing {{ filteredMcLogLines.length }} of {{ mcLogLines.length }} lines</span>
        <span v-if="copiedMcAt" class="text-cyan-400 font-sans font-medium">{{ copiedMcAt }}</span>
      </div>
    </div>

    <Teleport to="body">
      <KeybindManagerModal
        :open="showKeybindModal"
        @close="showKeybindModal = false"
      />
    </Teleport>
  </div>
</template>

<script setup>
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { usePageStagger } from '../lib/useStagger';
const { staggerActive } = usePageStagger();
import { ZSlider, ZirkyAvatar } from '@zircon/ui';
import { invoke } from '@tauri-apps/api/core';
import { api, onGameOutput, pickFile, EXE_FILTER, fmtBytes } from '../lib/api';
import { check as checkUpdate } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { THEME_PRESETS, BG_THEME_PRESETS, BUTTON_STYLES, GLASS_EFFECTS, BACKGROUND_MOTION_PRESETS, getSavedWallpaperConfig, CURATED_THEMES, detectCuratedTheme, applyTheme } from '../lib/theme';
import { applyAccessibilitySettings as applyAccessibilityHelper } from '../lib/accessibility';
import { t, currentLocale, setLocale, AVAILABLE_LOCALES } from '../lib/i18n';
import { askConfirm } from '../lib/confirm';
import KeybindManagerModal from '../components/KeybindManagerModal.vue';

// OneDrive Cloud Sync state & helpers
const cloudSyncStatus = ref(null);
const cloudBackups = ref([]);
const syncingCloud = ref(false);
const restoringCloud = ref(false);
const showKeybindModal = ref(false);

function formatRelativeTime(timestamp) {
  if (!timestamp) return 'Never';
  const diff = Math.max(0, Date.now() - Number(timestamp));
  const mins = Math.floor(diff / 60000);
  if (mins < 1) return 'Just now';
  if (mins < 60) return `${mins}m ago`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.floor(hours / 24);
  return `${days}d ago`;
}

async function fetchCloudSyncStatus() {
  try {
    const status = await api.getCloudSyncStatus();
    cloudSyncStatus.value = status;
    if (status?.available) {
      const backups = await api.listCloudBackups();
      cloudBackups.value = backups || [];
    }
  } catch (err) {
    console.warn('Could not load cloud sync status:', err);
  }
}

async function triggerCloudBackup() {
  syncingCloud.value = true;
  try {
    const entry = await api.triggerCloudBackup();
    window.dispatchEvent(
      new CustomEvent('zircon-status', {
        detail: `OneDrive Cloud Backup created: ${entry.filename} (${fmtBytes(entry.sizeBytes)})`,
      })
    );
    await fetchCloudSyncStatus();
  } catch (err) {
    window.dispatchEvent(
      new CustomEvent('zircon-status', { detail: `Cloud backup failed: ${err}` })
    );
  } finally {
    syncingCloud.value = false;
  }
}

async function restoreCloudBackup(filename) {
  const ok = await askConfirm({
    title: 'Restore Cloud Backup',
    message: `Restore settings and configuration from '${filename}'? This will restore your saved launcher options and servers.`,
    confirmText: 'Restore Backup',
    isDanger: false,
  });
  if (!ok) return;
  restoringCloud.value = true;
  try {
    await api.restoreFromCloudBackup(filename);
    window.dispatchEvent(
      new CustomEvent('zircon-status', { detail: `Settings successfully restored from ${filename}!` })
    );
    const loaded = await api.getSettings();
    if (loaded) settings.value = { ...settings.value, ...loaded };
    await fetchCloudSyncStatus();
  } catch (err) {
    window.dispatchEvent(
      new CustomEvent('zircon-status', { detail: `Restore from cloud failed: ${err}` })
    );
  } finally {
    restoringCloud.value = false;
  }
}

const settings = ref({
  memoryGb: 4,
  discordRpc: true,
  discordRpcMode: 'public',
  telemetryEnabled: true,
  telemetryNoticeDismissed: false,
  gpuPreference: 'dedicated',
  customJvmArgs: '',
  javaPathOverride: '',
  windowWidth: 0,
  windowHeight: 0,
  startFullscreen: false,
  allowUnverifiedP2pMods: false,
  sandboxMode: false,
  theme: 'zircon-cyan',
  customAccent: '#47d2c9',
  bgTheme: 'deep-void',
  customBg: '#070b0f',
  customCardBg: '#0e1622',
  buttonStyle: 'rounded',
  glassEffect: 'standard',
  motionPreset: 'cyber-orbs',
  wallpaperDim: 0.65,
  wallpaperSrc: null,
  wallpaperType: 'image',
  // Accessibility
  fontFamily: (typeof localStorage !== 'undefined' && localStorage.getItem('zircon_font')) || 'default',
  uiScale: (typeof localStorage !== 'undefined' && Number(localStorage.getItem('zircon_ui_scale'))) || 1.0,
  reduceMotion: typeof localStorage !== 'undefined' && localStorage.getItem('zircon_reduce_motion') === 'true',
  highContrast: typeof localStorage !== 'undefined' && localStorage.getItem('zircon_high_contrast') === 'true',
  colorblindBadges: typeof localStorage !== 'undefined' && localStorage.getItem('zircon_colorblind') === 'true',
  soundCues: typeof localStorage !== 'undefined' && localStorage.getItem('zircon_sound_cues') !== 'false',
});

const showSampleTelemetry = ref(false);
const sampleTelemetryJson = ref('');
const deletingTelemetry = ref(false);
const telemetryActionMsg = ref('');

async function toggleSampleTelemetry() {
  showSampleTelemetry.value = !showSampleTelemetry.value;
  if (showSampleTelemetry.value && !sampleTelemetryJson.value) {
    try {
      sampleTelemetryJson.value = await invoke('get_telemetry_sample_payload');
    } catch {
      sampleTelemetryJson.value = JSON.stringify({ installId: '<uuid>', version: '0.9.12', os: 'windows', arch: 'x86_64' }, null, 2);
    }
  }
}

async function deleteMyTelemetry() {
  deletingTelemetry.value = true;
  telemetryActionMsg.value = '';
  try {
    await invoke('delete_telemetry_data');
    settings.value.telemetryEnabled = false;
    settings.value.telemetryNoticeDismissed = true;
    await api.saveSettings(settings.value);
    sampleTelemetryJson.value = '';
    telemetryActionMsg.value = 'Your remote telemetry records and local ID have been deleted.';
  } catch (e) {
    telemetryActionMsg.value = 'Could not delete remote records: ' + (e?.message || e);
  } finally {
    deletingTelemetry.value = false;
  }
}
const sandboxStatus = ref({
  supported: true,
  backend: 'OS Sandbox',
  detail: 'Isolates Minecraft & mods from personal files, browsers, and credentials.',
});
const saving = ref(false);
const savedAt = ref('');
const logText = ref('');
const copiedAt = ref('');

const systemRamInfo = ref({ totalRamGb: 16, recommendedRamGb: 6 });
const sliderMax = computed(() => Math.min(32, Math.max(8, systemRamInfo.value.totalRamGb || 16)));
const isHighRam = computed(() => {
  const total = systemRamInfo.value.totalRamGb || 16;
  return settings.value.memoryGb > (total * 0.8);
});

const gpuInfo = ref({ supported: false, adapters: [], preferred: 'dedicated', activeGpuName: null });
const dedicatedGpu = computed(() => gpuInfo.value.adapters?.find(a => a.isDedicated));
const integratedGpu = computed(() => gpuInfo.value.adapters?.find(a => !a.isDedicated));
const activeGpuLabel = computed(() => {
  if (settings.value.gpuPreference === 'dedicated') {
    return dedicatedGpu.value ? dedicatedGpu.value.name : 'Dedicated GPU';
  }
  if (settings.value.gpuPreference === 'integrated') {
    return integratedGpu.value ? integratedGpu.value.name : 'Integrated GPU';
  }
  return 'System Default';
});

const activeCategory = ref('all');
const settingsSearchQuery = ref('');
const highlightedSection = ref('');
let highlightTimeout = null;

const SETTINGS_SEARCH_INDEX = [
  { id: 'ram', section: 'performance', categoryLabel: 'Performance', title: 'RAM / Memory Allocation', description: 'Adjust gigabytes of memory allocated to Minecraft', keywords: 'ram memory allocation gb heap xmx xms lag stutter crash out of memory' },
  { id: 'gpu', section: 'performance', categoryLabel: 'Performance', title: 'Graphics Processor & GPU Preference', description: 'Choose Dedicated GPU, Integrated GPU, or System Default', keywords: 'gpu graphics card nvidia amd intel dedicated integrated fps performance lag' },
  { id: 'display', section: 'display', categoryLabel: 'Display', title: 'Game Window & Resolution', description: 'Fullscreen, window width/height, and display mode', keywords: 'display window resolution width height fullscreen borderless screen monitor' },
  { id: 'themes', section: 'appearance', categoryLabel: 'Appearance', title: 'Themes, Accent Color & Wallpaper', description: 'Curated themes, background presets, glass effects, and motion', keywords: 'theme color accent wallpaper background glass blur motion dark light' },
  { id: 'language', section: 'appearance', categoryLabel: 'Appearance', title: 'Language & Localization', description: 'Change launcher interface language', keywords: 'language locale translation english spanish french german' },
  { id: 'accessibility', section: 'accessibility', categoryLabel: 'Accessibility', title: 'Accessibility & Ergonomics', description: 'OpenDyslexic font, text size, high contrast, and reduced motion', keywords: 'accessibility dyslexia opendyslexic font text scale size contrast reduce motion readability' },
  { id: 'keybinds', section: 'keybinds', categoryLabel: 'Keybinds', title: 'Keyboard Shortcuts & Keybinds', description: 'Customize launcher and studio keyboard shortcuts', keywords: 'keybind shortcut hotkey keyboard controls' },
  { id: 'zirky', section: 'zirky', categoryLabel: 'Zirky AI', title: 'Zirky AI Engine & Models', description: 'Enable/disable AI, OpenRouter, Ollama, LM Studio, and API keys', keywords: 'zirky ai assistant llm openrouter ollama lmstudio model api key' },
  { id: 'integrations', section: 'integrations', categoryLabel: 'Cloud & Discord', title: 'Cloud Sync, OneDrive & Discord Rich Presence', description: 'Backups, cloud sync, and Discord activity status', keywords: 'cloud onedrive backup sync discord rpc rich presence integration' },
  { id: 'java', section: 'java', categoryLabel: 'Java & Engine', title: 'Java Executable & JVM Arguments', description: 'Custom Java path, garbage collector, and JVM flags', keywords: 'java jdk jre jvm args flags garbage collector aikar engine path' },
  { id: 'diagnostics', section: 'diagnostics', categoryLabel: 'Diagnostics', title: 'Launcher Diagnostics, Logs & Repair', description: 'View Minecraft logs, filter errors, and run audit/repair', keywords: 'diagnostics logs crash error warning audit repair debug console' },
];

const settingsSearchResults = computed(() => {
  const raw = settingsSearchQuery.value.trim().toLowerCase();
  if (!raw) return [];
  const tokens = raw.split(/\s+/).filter(Boolean);
  return SETTINGS_SEARCH_INDEX
    .map((item) => {
      const title = item.title.toLowerCase();
      const desc = item.description.toLowerCase();
      const kw = item.keywords.toLowerCase();
      let score = 0;
      for (const tok of tokens) {
        if (title.includes(tok)) score += 10;
        else if (desc.includes(tok)) score += 5;
        else if (kw.includes(tok)) score += 3;
      }
      return { item, score };
    })
    .filter((entry) => entry.score > 0)
    .sort((a, b) => b.score - a.score)
    .map((entry) => entry.item);
});

async function jumpToSettingSection(item) {
  activeCategory.value = item.section;
  settingsSearchQuery.value = '';
  await nextTick();
  const el = document.querySelector(`[data-setting-section="${item.section}"]`);
  if (el) {
    el.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }
  highlightedSection.value = item.section;
  if (highlightTimeout) clearTimeout(highlightTimeout);
  highlightTimeout = setTimeout(() => {
    highlightedSection.value = '';
  }, 2200);
}
const categories = [
  { id: 'all', label: 'All Settings', icon: 'M4 6h16M4 12h16M4 18h16' },
  { id: 'keybinds', label: 'Keybinds', icon: 'M12 6V4m0 2a2 2 0 100 4m0-4a2 2 0 110 4m-6 8a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4m6 6v10m6-2a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4' },
  { id: 'performance', label: 'Performance', icon: 'M13 10V3L4 14h7v7l9-11h-7z' },
  { id: 'display', label: 'Display', icon: 'M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z' },
  { id: 'appearance', label: 'Appearance', icon: 'M7 21a4 4 0 01-4-4V5a2 2 0 012-2h4a2 2 0 012 2v12a4 4 0 01-4 4zm0 0h12a2 2 0 002-2v-4a2 2 0 00-2-2h-2.343M11 7.343l1.657-1.657a2 2 0 012.828 0l2.829 2.829a2 2 0 010 2.828l-8.486 8.485M7 17h.01' },
  { id: 'accessibility', label: 'Accessibility', icon: 'M15 12a3 3 0 11-6 0 3 3 0 016 0z M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z' },
  { id: 'integrations', label: 'Cloud & Discord', icon: 'M3 15a4 4 0 004 4h9a5 5 0 10-.1-9.999 5.002 5.002 0 00-9.78 2.096A4.001 4.001 0 003 15z' },
  { id: 'zirky', label: 'Zirky AI', icon: 'M9.75 3a2.25 2.25 0 00-2.25 2.25v.75H6a3 3 0 00-3 3v6a3 3 0 003 3h12a3 3 0 003-3V9a3 3 0 00-3-3h-1.5v-.75A2.25 2.25 0 0014.25 3h-4.5z' },
  { id: 'java', label: 'Java & Engine', icon: 'M10 20l4-16m4 4l4 4-4 4M6 16l-4-4 4-4' },
  { id: 'diagnostics', label: 'Diagnostics', icon: 'M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z' },
];

const showAdvancedTheme = ref(false);

const visibleCuratedThemes = computed(() => {
  return CURATED_THEMES.filter(c => c.id !== 'zircon-light' && !c.isLight);
});

const visibleBgPresets = computed(() => {
  return BG_THEME_PRESETS.filter(b => b.id !== 'zircon-light' && !b.isLight);
});

const activeCuratedId = computed(() => {
  return detectCuratedTheme(settings.value.theme, settings.value.bgTheme);
});

const activeCuratedThemeName = computed(() => {
  const match = CURATED_THEMES.find(c => c.id === activeCuratedId.value);
  return match ? match.name : 'Custom Studio';
});

function selectCuratedTheme(curated) {
  settings.value.theme = curated.theme;
  settings.value.bgTheme = curated.bgTheme;
  settings.value.buttonStyle = curated.buttonStyle;
  settings.value.glassEffect = curated.glassEffect;
  applyActiveTheme();
}

function applyActiveTheme() {
  applyTheme({
    theme: settings.value.theme,
    customAccent: settings.value.customAccent,
    bgTheme: settings.value.bgTheme,
    customBg: settings.value.customBg,
    customCardBg: settings.value.customCardBg,
    buttonStyle: settings.value.buttonStyle,
    glassEffect: settings.value.glassEffect,
    motionPreset: settings.value.motionPreset,
    wallpaperDim: settings.value.wallpaperDim,
    wallpaperSrc: settings.value.wallpaperSrc,
    wallpaperType: settings.value.wallpaperType,
  });
}

function onLocaleChange(code) {
  setLocale(code);
}

function setFontFamily(font) {
  settings.value.fontFamily = font;
  applyAccessibilitySettings();
}

function setUiScale(scale) {
  settings.value.uiScale = scale;
  applyAccessibilitySettings();
}

function applyAccessibilitySettings() {
  applyAccessibilityHelper(settings.value);
}

function selectTheme(themeId) {
  settings.value.theme = themeId;
  applyActiveTheme();
}

function onCustomColorInput(e) {
  settings.value.customAccent = e.target.value;
  if (settings.value.theme === 'custom') {
    applyActiveTheme();
  }
}

function selectCustomTheme() {
  settings.value.theme = 'custom';
  if (!settings.value.customAccent) {
    settings.value.customAccent = '#47d2c9';
  }
  applyActiveTheme();
}

function selectBgTheme(bgId) {
  settings.value.bgTheme = bgId;
  applyActiveTheme();
}

function onCustomBgInput(e) {
  settings.value.customBg = e.target.value;
  if (settings.value.bgTheme === 'custom') {
    applyActiveTheme();
  }
}

function onCustomCardBgInput(e) {
  settings.value.customCardBg = e.target.value;
  if (settings.value.bgTheme === 'custom') {
    applyActiveTheme();
  }
}

function selectCustomBgTheme() {
  settings.value.bgTheme = 'custom';
  if (!settings.value.customBg) {
    settings.value.customBg = '#070b0f';
  }
  if (!settings.value.customCardBg) {
    settings.value.customCardBg = '#0e1622';
  }
  applyActiveTheme();
}

function selectButtonStyle(styleId) {
  settings.value.buttonStyle = styleId;
  applyActiveTheme();
}

function selectGlassEffect(effectId) {
  settings.value.glassEffect = effectId;
  applyActiveTheme();
}

function selectMotionPreset(presetId) {
  settings.value.motionPreset = presetId;
  applyActiveTheme();
}

function onWallpaperDimInput(e) {
  settings.value.wallpaperDim = parseFloat(e.target.value);
  applyActiveTheme();
}

function onWallpaperDimValue(val) {
  settings.value.wallpaperDim = Number(val);
  applyActiveTheme();
}

function resetWallpaperDim() {
  settings.value.wallpaperDim = 0.65;
  applyActiveTheme();
}

function onWallpaperFileChange(e) {
  const file = e.target.files?.[0];
  if (!file) return;
  const isVideo = file.type.startsWith('video/');
  settings.value.wallpaperType = isVideo ? 'video' : 'image';
  settings.value.motionPreset = 'custom-wallpaper';
  const reader = new FileReader();
  reader.onload = (ev) => {
    settings.value.wallpaperSrc = ev.target.result;
    applyActiveTheme();
  };
  reader.readAsDataURL(file);
}

function clearCustomWallpaper() {
  settings.value.wallpaperSrc = null;
  settings.value.motionPreset = 'cyber-orbs';
  applyActiveTheme();
}

function applyJvmPreset(preset) {
  if (preset === 'default') {
    settings.value.customJvmArgs = '-XX:+UseG1GC';
  } else if (preset === 'aikar') {
    settings.value.customJvmArgs =
      '-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200 -XX:+UnlockExperimentalVMOptions -XX:+DisableExplicitGC -XX:+AlwaysPreTouch -XX:G1NewSizePercent=30 -XX:G1MaxNewSizePercent=40 -XX:G1ReservePercent=20 -XX:G1HeapWastePercent=5 -XX:G1MixedGCCountTarget=4 -XX:InitiatingHeapOccupancyPercent=15 -XX:G1MixedGCLiveThresholdPercent=90 -XX:G1RSetUpdatingPauseTimePercent=5 -XX:SurvivorRatio=32 -XX:+PerfDisableSharedMem -XX:MaxTenuringThreshold=1';
  } else if (preset === 'zgc') {
    settings.value.customJvmArgs = '-XX:+UseZGC -XX:+ZGenerational';
  } else if (preset === 'battery') {
    settings.value.customJvmArgs = '-XX:+UseG1GC -XX:MaxGCPauseMillis=400 -XX:ConcGCThreads=1 -XX:ParallelGCThreads=2';
  } else if (preset === 'autotune') {
    const totalRam = systemRamInfo.value.totalRamGb || 16;
    if (totalRam >= 16) {
      settings.value.memoryGb = 8;
    } else if (totalRam >= 8) {
      settings.value.memoryGb = 6;
    } else {
      settings.value.memoryGb = 4;
    }
    settings.value.customJvmArgs = '-XX:+UseZGC -XX:+ZGenerational';
    window.dispatchEvent(
      new CustomEvent('zircon-status', {
        detail: `Auto-Tuned: Allocated ${settings.value.memoryGb} GB RAM & Generational ZGC for optimal performance.`,
      })
    );
  } else if (preset === 'clear') {
    settings.value.customJvmArgs = '';
  }
}

function setResolution(w, h) {
  settings.value.windowWidth = w;
  settings.value.windowHeight = h;
}

async function browseJavaPath() {
  try {
    const picked = await pickFile(EXE_FILTER);
    if (picked) {
      settings.value.javaPathOverride = picked;
    }
  } catch (err) {
    console.warn('File picker error:', err);
  }
}


// Launcher Version & Updates
const launcherVersion = ref('');
const checkingUpdate = ref(false);
const updating = ref(false);
const updateProgress = ref(0);
const updateInfo = ref(null);
const updateStatusMessage = ref('');
const updateStatusClass = ref('');
let rawUpdateInstance = null;

// Minecraft Instance Log state
const mcLog = ref(null);
const mcLogLines = ref([]);
const mcSearchQuery = ref('');
const mcFilters = ref({ info: true, warnings: true, errors: true });
const autoScroll = ref(true);
const mcLogBox = ref(null);
const copiedMcAt = ref('');

const zirkyConfig = ref({
  enabled: false,
  provider: 'openrouter',
  model: '',
  baseUrl: '',
  hasApiKey: false,
  apiKeyMasked: '',
  hasOpenaiOauth: false,
  openaiOauthExpiresAt: null,
});
const zirkyForm = ref({ enabled: false, provider: 'openrouter', model: '', apiKey: '', baseUrl: '' });
const zirkyFocus = ref(null);
const zirkySaving = ref(false);
const zirkyOauthBusy = ref(false);
const zirkySaveStatus = ref('');
const zirkyModels = ref([]);
const zirkyModelsLoading = ref(false);
const zirkyModelsError = ref('');
const zirkyModelSearch = ref('');
const zirkyFreeOnly = ref(false);

const FALLBACK_MODELS_BY_PROVIDER = {
  openrouter: [
    { id: 'openrouter/auto', name: 'OpenRouter Auto (Best Available)', pricingLabel: 'Auto' },
  ],
  lmstudio: [
    { id: 'local-model', name: 'Loaded LM Studio Model', pricingLabel: 'Local' },
  ],
  ollama: [
    { id: 'llama3.2', name: 'llama3.2', pricingLabel: 'Local' },
  ],
};

const dropdownZirkyModels = computed(() => {
  const list = zirkyModels.value.length
    ? zirkyModels.value
    : (FALLBACK_MODELS_BY_PROVIDER[zirkyForm.value.provider] || []);
  const current = (zirkyForm.value.model || '').trim();
  if (current && !list.some((m) => m.id === current)) {
    return [{ id: current, name: current }, ...list];
  }
  return list;
});

const zirkySelectedDropdown = ref('');

watch(
  () => zirkyForm.value.model,
  (val) => {
    const trimmed = (val || '').trim();
    if (!trimmed) {
      zirkySelectedDropdown.value = '';
    } else if (dropdownZirkyModels.value.some((m) => m.id === trimmed)) {
      zirkySelectedDropdown.value = trimmed;
    } else {
      zirkySelectedDropdown.value = '__custom__';
    }
  },
  { immediate: true }
);

function onZirkyDropdownChange() {
  if (zirkySelectedDropdown.value !== '__custom__') {
    zirkyForm.value.model = zirkySelectedDropdown.value;
  }
}

const filteredZirkyModels = computed(() => {
  const q = zirkyModelSearch.value.trim().toLowerCase();
  return zirkyModels.value
    .filter((m) => {
      if (zirkyFreeOnly.value && !m.isFree) return false;
      if (!q) return true;
      return m.id.toLowerCase().includes(q) || m.name.toLowerCase().includes(q);
    })
    .slice(0, 80);
});

async function fetchZirkyModels() {
  zirkyModelsLoading.value = true;
  zirkyModelsError.value = '';
  try {
    zirkyModels.value = await invoke('zirky_list_models', {
      provider: zirkyForm.value.provider || null,
      baseUrl: zirkyForm.value.baseUrl || null,
      apiKey: zirkyForm.value.apiKey || null,
    });
  } catch (e) {
    zirkyModels.value = [];
    zirkyModelsError.value = String(e);
  } finally {
    zirkyModelsLoading.value = false;
  }
}

function selectLauncherZirkyProvider(nextProvider) {
  if (zirkyForm.value.provider === nextProvider) return;
  zirkyForm.value.provider = nextProvider;
  zirkyForm.value.model = '';
  if (nextProvider === 'openrouter') {
    zirkyForm.value.baseUrl = '';
  }
  fetchZirkyModels();
}

async function connectOpenRouterSso() {
  zirkyOauthBusy.value = true;
  zirkySaveStatus.value = '';
  try {
    const cfg = await invoke('zirky_connect_openrouter');
    zirkyConfig.value = cfg;
    zirkyForm.value.provider = cfg.provider;
    zirkySaveStatus.value = 'Connected OpenRouter account!';
    await fetchZirkyModels();
  } catch (e) {
    zirkySaveStatus.value = String(e);
  } finally {
    zirkyOauthBusy.value = false;
  }
}

async function loadZirkyConfig() {
  try {
    const cfg = await invoke('zirky_get_config');
    zirkyConfig.value = cfg;
    zirkyForm.value.enabled = cfg.enabled === true;
    const prov = cfg.provider || 'openrouter';
    zirkyForm.value.provider = prov === 'openai' ? 'openrouter' : prov;
    zirkyForm.value.model = cfg.model || '';
    const savedBase = cfg.baseUrl || '';
    zirkyForm.value.baseUrl =
      zirkyForm.value.provider === 'openrouter' && savedBase.includes('api.openai.com') ? '' : savedBase;
    zirkyForm.value.apiKey = '';
    fetchZirkyModels();
  } catch (e) {
    console.warn('zirky_get_config failed:', e);
  }
}

async function saveZirkyConfig(clearApiKey = false) {
  zirkySaving.value = true;
  zirkySaveStatus.value = '';
  try {
    const cfg = await invoke('zirky_save_config', {
      input: {
        enabled: zirkyForm.value.enabled,
        provider: zirkyForm.value.provider,
        model: zirkyForm.value.model || null,
        apiKey: zirkyForm.value.apiKey || null,
        baseUrl: zirkyForm.value.baseUrl || null,
        clearApiKey,
      },
    });
    zirkyConfig.value = cfg;
    zirkyForm.value.enabled = cfg.enabled === true;
    zirkyForm.value.apiKey = '';
    zirkySaveStatus.value = clearApiKey ? 'API key cleared.' : 'Zirky AI settings saved.';
    window.dispatchEvent(new Event('zircon:zirky-updated'));
  } catch (e) {
    zirkySaveStatus.value = String(e);
  } finally {
    zirkySaving.value = false;
  }
}

onMounted(async () => {
  loadZirkyConfig();
  window.addEventListener('zircon:focus-zirky', (e) => {
    const focus = e?.detail?.focus || null;
    activeCategory.value = 'zirky';
    zirkyFocus.value = focus;
    if (focus === 'local' && zirkyForm.value.provider === 'openrouter') {
      selectLauncherZirkyProvider('ollama');
    } else if (focus === 'provider') {
      selectLauncherZirkyProvider('openrouter');
    }
  });
  try {
    const savedWp = getSavedWallpaperConfig();
    settings.value.motionPreset = savedWp.motionPreset;
    settings.value.wallpaperDim = savedWp.wallpaperDim;
    settings.value.wallpaperSrc = savedWp.wallpaperSrc;
    settings.value.wallpaperType = savedWp.wallpaperType;

    const activeBg = (typeof window !== 'undefined' && typeof URLSearchParams !== 'undefined')
      ? (new URLSearchParams(window.location.search).get('bg') || localStorage.getItem('zircon-bg-theme') || 'deep-void')
      : (localStorage.getItem('zircon-bg-theme') || 'deep-void');

    const loaded = await api.getSettings().catch(() => null);
    if (loaded) {
      settings.value = {
        ...settings.value,
        ...loaded,
        theme: loaded.theme || localStorage.getItem('zircon-theme') || 'zircon-cyan',
        bgTheme: loaded.bgTheme || activeBg,
        buttonStyle: loaded.buttonStyle || localStorage.getItem('zircon-button-style') || 'rounded',
        glassEffect: loaded.glassEffect || localStorage.getItem('zircon-glass-effect') || 'standard',
        motionPreset: savedWp.motionPreset,
        wallpaperDim: savedWp.wallpaperDim,
        wallpaperSrc: savedWp.wallpaperSrc,
        wallpaperType: savedWp.wallpaperType,
      };
    } else {
      settings.value.bgTheme = activeBg;
    }
    applyActiveTheme();
    applyAccessibilitySettings();
  } catch {
    const activeBg = (typeof window !== 'undefined' && typeof URLSearchParams !== 'undefined')
      ? (new URLSearchParams(window.location.search).get('bg') || localStorage.getItem('zircon-bg-theme') || 'deep-void')
      : (localStorage.getItem('zircon-bg-theme') || 'deep-void');
    settings.value.bgTheme = activeBg;
    const savedWp = getSavedWallpaperConfig();
    settings.value.motionPreset = savedWp.motionPreset;
    settings.value.wallpaperDim = savedWp.wallpaperDim;
    settings.value.wallpaperSrc = savedWp.wallpaperSrc;
    settings.value.wallpaperType = savedWp.wallpaperType;
    applyActiveTheme();
    applyAccessibilitySettings();
  }
  try {
    launcherVersion.value = await api.getLauncherVersion();
  } catch {
    launcherVersion.value = '0.4.2';
  }
  try {
    const ram = await api.getSystemRamInfo();
    if (ram) systemRamInfo.value = ram;
  } catch (e) {
    console.warn('Could not load system RAM info:', e);
  }
  try {
    const gpu = await api.getGpuInfo();
    if (gpu) {
      gpuInfo.value = gpu;
      if (!settings.value.gpuPreference) {
        settings.value.gpuPreference = gpu.preferred || 'dedicated';
      }
    }
  } catch (e) {
    console.warn('Could not load GPU info:', e);
  }
  try {
    const sb = await invoke('get_sandbox_status');
    if (sb) sandboxStatus.value = sb;
  } catch {
    /* ignore */
  }
  fetchCloudSyncStatus();
  refreshLogs();
  refreshMcLog();

  onGameOutput((line) => {
    mcLogLines.value.push(line);
    if (autoScroll.value) {
      scrollToBottom();
    }
  });
});

async function checkForUpdates() {
  checkingUpdate.value = true;
  updateStatusMessage.value = '';
  updateInfo.value = null;
  rawUpdateInstance = null;
  updateProgress.value = 0;
  api.logDebug('Manual launcher update check started...');
  try {
    const update = await checkUpdate();
    if (update?.available) {
      rawUpdateInstance = update;
      updateInfo.value = {
        version: update.version,
        currentVersion: update.currentVersion || launcherVersion.value,
        notes: update.body || '',
      };
      updateStatusMessage.value = `Update available: v${update.version} (current: v${update.currentVersion || launcherVersion.value})`;
      updateStatusClass.value = 'bg-cyan-500/10 border-cyan-500/30 text-cyan-300';
      api.logDebug(`Manual check: update available -> v${update.version}`);
    } else {
      updateStatusMessage.value = `You are on the latest version (v${launcherVersion.value || '0.4.2'}).`;
      updateStatusClass.value = 'bg-emerald-500/10 border-emerald-500/30 text-emerald-300';
      api.logDebug(`Manual check: up to date (v${launcherVersion.value})`);
    }
  } catch (err) {
    updateStatusMessage.value = `Update check error: ${err?.message || err}`;
    updateStatusClass.value = 'bg-red-500/10 border-red-500/30 text-red-300';
    api.logDebug(`Manual check error: ${err?.message || err}`);
  } finally {
    checkingUpdate.value = false;
    refreshLogs();
  }
}

async function installUpdate() {
  if (!rawUpdateInstance) return;
  updating.value = true;
  updateProgress.value = 0;
  const targetVer = rawUpdateInstance.version;
  updateStatusMessage.value = `Downloading update v${targetVer}...`;
  api.logDebug(`Starting download of v${targetVer}...`);
  try {
    let totalBytes = 0;
    let downloadedBytes = 0;
    await rawUpdateInstance.downloadAndInstall((event) => {
      if (event.event === 'Started') {
        totalBytes = event.data.contentLength || 0;
      } else if (event.event === 'Progress') {
        downloadedBytes += event.data.chunkLength || 0;
        const percent = totalBytes > 0 ? Math.min(100, Math.round((downloadedBytes / totalBytes) * 100)) : 0;
        updateProgress.value = percent / 100;
        updateStatusMessage.value = `Downloading update v${targetVer}... ${percent}%`;
      } else if (event.event === 'Finished') {
        updateProgress.value = 1;
        updateStatusMessage.value = 'Update downloaded. Restarting application...';
        api.logDebug('Launcher update downloaded. Restarting application...');
      }
    });
    refreshLogs();
    await relaunch();
  } catch (err) {
    updating.value = false;
    updateStatusMessage.value = `Failed to install update: ${err?.message || err}`;
    updateStatusClass.value = 'bg-red-500/10 border-red-500/30 text-red-300';
    api.logDebug(`Update install error: ${err?.message || err}`);
    refreshLogs();
  }
}

async function save() {
  saving.value = true;
  try {
    await api.saveSettings(settings.value);
    savedAt.value = 'Settings saved.';
    setTimeout(() => {
      savedAt.value = '';
    }, 2500);
  } catch (e) {
    savedAt.value = `Save error: ${e}`;
  } finally {
    saving.value = false;
  }
}

async function refreshLogs() {
  try {
    const logs = await api.getDebugLogs();
    logText.value = logs.join('\n');
  } catch (e) {
    logText.value = `Unable to fetch debug logs: ${e}`;
  }
}

async function copyLogs() {
  if (!logText.value) return;
  try {
    await navigator.clipboard.writeText(logText.value);
    copiedAt.value = 'Copied to clipboard!';
    setTimeout(() => {
      copiedAt.value = '';
    }, 2000);
  } catch {
    copiedAt.value = 'Failed to copy.';
  }
}

async function clearLogs() {
  try {
    await api.clearDebugLogs();
    logText.value = '';
  } catch (e) {
    console.warn('Failed to clear logs:', e);
  }
}

// -------------------------------------------------------------
// Minecraft Instance Log logic
// -------------------------------------------------------------

async function refreshMcLog() {
  try {
    const logInfo = await api.getLastInstanceLog();
    if (logInfo) {
      mcLog.value = logInfo;
      mcLogLines.value = logInfo.lines || [];
      if (autoScroll.value) {
        scrollToBottom();
      }
    } else {
      mcLog.value = null;
      mcLogLines.value = [];
    }
  } catch (err) {
    console.warn('Failed to load last instance log:', err);
  }
}

function scrollToBottom() {
  nextTick(() => {
    if (mcLogBox.value) {
      mcLogBox.value.scrollTop = mcLogBox.value.scrollHeight;
    }
  });
}

const filteredMcLogLines = computed(() => {
  const q = mcSearchQuery.value.toLowerCase().trim();
  return mcLogLines.value.filter((line) => {
    const lower = line.toLowerCase();
    const isErr = lower.includes('error') || lower.includes('exception') || lower.includes('fatal');
    const isWarn = !isErr && (lower.includes('warn') || lower.includes('warning'));
    const isInfo = !isErr && !isWarn;

    if (isErr && !mcFilters.value.errors) return false;
    if (isWarn && !mcFilters.value.warnings) return false;
    if (isInfo && !mcFilters.value.info) return false;

    if (q && !lower.includes(q)) return false;

    return true;
  });
});

function mcLogColor(line) {
  const lower = line.toLowerCase();
  if (lower.includes('error') || lower.includes('exception') || lower.includes('fatal')) {
    return 'text-[#f87171] font-semibold';
  }
  if (lower.includes('warn') || lower.includes('warning')) {
    return 'text-[#fbbf24]';
  }
  if (lower.includes('info')) {
    return 'text-slate-300';
  }
  if (lower.includes('debug')) {
    return 'text-slate-500';
  }
  return 'text-slate-400';
}

async function copyMcLogs() {
  if (!mcLogLines.value.length) return;
  try {
    await navigator.clipboard.writeText(filteredMcLogLines.value.join('\n'));
    copiedMcAt.value = 'Copied to clipboard!';
    setTimeout(() => {
      copiedMcAt.value = '';
    }, 2000);
  } catch {
    copiedMcAt.value = 'Failed to copy.';
  }
}

function clearMcLogs() {
  mcLogLines.value = [];
}

function openEulaModal() {
  window.dispatchEvent(new CustomEvent('zircon-open-eula'));
}
</script>

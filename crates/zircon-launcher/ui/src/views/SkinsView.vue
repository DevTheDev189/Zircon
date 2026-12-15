<template>
  <div class="z-stagger-scope h-full flex flex-col overflow-hidden transition-all duration-150" :class="[activeTab === 'studio' ? 'p-2.5' : 'p-5', { 'is-staggering': staggerActive }]">
    <!-- Top Navigation & Controls Bar -->
    <div class="z-piece-top flex items-center justify-between flex-wrap gap-2.5 shrink-0" :class="activeTab === 'studio' ? 'mb-2' : 'mb-4'">
      <!-- Segmented Tab Switcher -->
      <div class="z-segmented-track p-1">
        <button
          type="button"
          class="z-segmented-pill cursor-pointer"
          :class="{ 'active': activeTab === 'saved' }"
          @click="activeTab = 'saved'"
        >
          {{ $t('skins.tab_saved', { count: skins.length }) }}
        </button>
        <button
          type="button"
          class="z-segmented-pill cursor-pointer"
          :class="{ 'active': activeTab === 'library' }"
          @click="onSelectLibraryTab"
        >
          {{ $t('skins.tab_library') }}
        </button>
        <button
          type="button"
          class="z-segmented-pill cursor-pointer"
          :class="{ 'active': activeTab === 'capes' }"
          @click="onSelectCapesTab"
        >
          {{ $t('skins.tab_capes') }}
        </button>
        <button
          type="button"
          class="z-segmented-pill cursor-pointer"
          :class="{ 'active': activeTab === 'studio' }"
          @click="openStudio(selectedSkin)"
        >
          {{ $t('skins.tab_studio') }}
        </button>
        <button
          v-if="ENABLE_AI_STUDIO"
          type="button"
          class="z-segmented-pill cursor-pointer"
          :class="{ 'active': activeTab === 'ai' }"
          @click="activeTab = 'ai'"
        >
          {{ $t('skins.tab_ai') }}
        </button>
      </div>

      <div class="flex items-center gap-2">
        <button
          v-if="activeTab === 'saved'"
          type="button"
          class="z-btn-ghost text-xs px-3.5 py-1.5 rounded-xl font-semibold flex items-center gap-1.5 border border-white/12 bg-white/5 hover:border-accent/45 hover:text-accent-bright cursor-pointer"
          @click="openStudioNew"
        >
          <svg class="w-3.5 h-3.5 text-accent-bright" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M12 5v14M5 12h14" />
          </svg>
          {{ $t('skins.create_studio') }}
        </button>

        <button
          v-if="activeTab === 'saved'"
          type="button"
          class="z-btn-accent text-xs px-3.5 py-1.5 rounded-xl font-bold flex items-center gap-1.5 shadow-sm cursor-pointer"
          @click="addSkin"
        >
          <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5">
            <line x1="12" y1="5" x2="12" y2="19" />
            <line x1="5" y1="12" x2="19" y2="12" />
          </svg>
          {{ $t('skins.import_png') }}
        </button>

        <button
          v-if="activeTab === 'saved' || activeTab === 'library'"
          type="button"
          class="z-btn-ghost text-xs px-2.5 py-1.5 rounded-xl border border-white/12 bg-white/5 hover:border-white/25 text-slate-300 hover:text-white cursor-pointer"
          :title="activeTab === 'saved' ? $t('skins.refresh_saved_tooltip') : $t('skins.refresh_library_tooltip')"
          @click="activeTab === 'saved' ? refreshGallery() : reloadCurrentCommunityPage()"
        >
          <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="M21.5 2v6h-6M21.34 15.57a10 10 0 1 1-.57-8.38l5.67-5.67" />
          </svg>
        </button>
      </div>
    </div>

    <!-- TAB 4: AI SKIN STUDIO -->
    <div v-if="ENABLE_AI_STUDIO && activeTab === 'ai'" class="z-piece-bottom flex-1 min-h-0">
      <SkinAiStudio
        @edit-in-studio="onAiConceptSelected"
        @skin-saved="refreshGallery"
      />
    </div>

    <!-- TAB 3: PAINT STUDIO -->
    <div v-if="activeTab === 'studio'" class="z-piece-bottom flex-1 min-h-0">
      <SkinStudio
        :studio="studioInstance"
        :session="session"
        @open-ai-modal="activeTab = 'ai'"
        @skin-saved="onStudioSkinSaved"
        @skin-applied="onStudioSkinApplied"
      />
    </div>

    <!-- PERSISTENT 3D STAGE + RIGHT GALLERY TABS (v-show avoids WebGL teardown flicker) -->
    <div
      v-show="activeTab !== 'studio' && activeTab !== 'ai'"
      class="z-scroll-pane flex-1 min-h-0 flex gap-5 overflow-hidden"
    >
      <!-- Left: Specular 3D Character Stage & Actions -->
      <div class="z-piece-left w-[320px] xl:w-[340px] z-card flex flex-col p-3.5 shrink-0">
        <div class="flex items-center justify-between gap-2 mb-2.5">
          <div class="min-w-0">
            <div class="text-[10px] font-bold uppercase tracking-wider text-slate-400">
              {{ $t('skins.preview_title') }}
            </div>
            <div class="text-xs font-bold text-white truncate mt-0.5">
              {{ selectedSkin?.label || 'Active Skin' }}
            </div>
          </div>
          <span
            v-if="selectedSkin?.isActive"
            class="text-[9px] font-black uppercase px-2 py-0.5 rounded-full bg-accent/15 text-accent-bright border border-accent/40 shadow-[0_0_10px_var(--color-accent-glow)] shrink-0"
          >
            {{ $t('skins.active_badge') }}
          </span>
        </div>

        <!-- 3D Canvas Pedestal Container (fixed flex space; status notice overlaid to avoid height-shift resizes) -->
        <div
          class="flex-1 min-h-0 rounded-2xl overflow-hidden border border-white/10 relative shadow-inner"
          style="background: radial-gradient(circle at 50% 82%, rgba(var(--color-accent-comma, 71, 210, 201), 0.16), transparent 62%), rgb(var(--color-well-rgb, 7 11 16) / 0.58);"
        >
          <Player3DPreview ref="previewRef" :image-uri="previewUrl" :variant="variant" :cape-uri="activeCapeUrl" />

          <!-- Subtle non-reflowing feedback toast inside stage -->
          <transition name="fade-fast">
            <div
              v-if="statusText"
              class="pointer-events-none absolute bottom-2.5 inset-x-2.5 z-10 px-3 py-1.5 rounded-xl bg-black/65 backdrop-blur-md border border-white/15 text-center text-[11px] font-medium text-slate-200 shadow-lg"
            >
              {{ statusText }}
            </div>
          </transition>
        </div>

        <!-- Controls below 3D Stage -->
        <div class="mt-3 flex flex-col gap-2">
          <!-- Arm Model Pill Toggle -->
          <div class="flex items-center justify-between gap-3 px-2.5 py-2 rounded-xl z-well">
            <span class="text-xs font-semibold text-slate-300">{{ $t('skins.model_type') }}</span>
            <div class="z-segmented-track p-0.5">
              <button
                type="button"
                class="z-segmented-pill text-[11px] px-2.5 py-1 cursor-pointer"
                :class="{ 'active': variant === 'classic' }"
                @click="selectVariant('classic')"
              >
                {{ $t('skins.model_classic') }}
              </button>
              <button
                type="button"
                class="z-segmented-pill text-[11px] px-2.5 py-1 cursor-pointer"
                :class="{ 'active': variant === 'slim' }"
                @click="selectVariant('slim')"
              >
                {{ $t('skins.model_slim') }}
              </button>
            </div>
          </div>

          <!-- Primary Apply & Sync CTA -->
          <button
            type="button"
            class="z-btn-accent w-full py-2.5 px-3 text-xs font-bold rounded-xl flex items-center justify-center gap-2 shadow-sm transition-all cursor-pointer"
            :disabled="saving || !previewUrl"
            @click="saveAction"
          >
            <svg v-if="!saving" class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5">
              <polyline points="20 6 9 17 4 12" />
            </svg>
            <span v-if="saving" class="inline-block w-3.5 h-3.5 border-2 border-accent-ink border-t-transparent rounded-full animate-spin"></span>
            {{
              saving
                ? (session?.username ? $t('skins.applying_sync') : $t('skins.applying'))
                : (selectedSkin?.isActive
                    ? $t('skins.update_sync')
                    : (session?.username ? $t('skins.apply_sync') : $t('skins.apply_active')))
            }}
          </button>

          <!-- Guest Mojang Sync Link -->
          <button
            v-if="!session && previewUrl"
            type="button"
            class="w-full text-center text-[11px] text-accent-bright hover:text-white font-semibold py-1 transition-colors cursor-pointer flex items-center justify-center gap-1.5"
            @click="emit('request-auth', { title: 'Sign in to Sync Skin', reason: 'Sign in with your Microsoft account to upload and wear this custom skin on official Minecraft servers.', action: () => saveAction() })"
          >
            <svg class="w-3 h-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
              <polyline points="17 8 12 3 7 8" />
              <line x1="12" y1="3" x2="12" y2="15" />
            </svg>
            <span>Sign in to wear on Minecraft</span>
          </button>

          <!-- Secondary Studio & Library Actions -->
          <div class="flex items-center gap-2">
            <button
              type="button"
              class="flex-1 py-2 px-3 text-xs font-semibold rounded-xl border border-white/12 bg-white/5 hover:border-accent/45 hover:text-accent-bright text-slate-200 flex items-center justify-center gap-1.5 transition-all cursor-pointer"
              @click="openStudio(selectedSkin)"
            >
              <svg class="w-3.5 h-3.5 text-accent-bright" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M17 3a2.828 2.828 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5L17 3z" />
              </svg>
              <span>{{ $t('skins.edit_studio') }}</span>
            </button>

            <button
              v-if="canDelete"
              type="button"
              class="px-3 py-2 text-xs font-semibold rounded-xl border border-rose-500/35 bg-rose-500/10 text-rose-300 hover:bg-rose-500/20 hover:border-rose-400/50 transition-all cursor-pointer"
              :title="$t('skins.delete_saved')"
              @click="deleteAction"
            >
              <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
              </svg>
            </button>
          </div>

          <button
            v-if="selectedSkin?.isLibrary"
            type="button"
            class="w-full py-2 px-3 text-xs font-semibold rounded-xl border border-white/12 bg-white/5 hover:border-accent/45 hover:text-accent-bright text-slate-200 flex items-center justify-center gap-1.5 transition-all cursor-pointer"
            @click="saveLibrarySkinToGallery"
          >
            <svg class="w-3.5 h-3.5 text-accent-bright" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z" />
              <polyline points="17 21 17 13 7 13 7 21" />
              <polyline points="7 3 7 8 15 8" />
            </svg>
            {{ $t('skins.save_my_skins') }}
          </button>
        </div>
      </div>

      <!-- Right: Animated Gallery Pane (Saved / Community Library / Official Capes) -->
      <div class="z-scroll-pane flex-1 min-w-0 flex flex-col overflow-hidden">
        <Transition name="z-pane-slide" mode="out-in">
          <!-- TAB 1: SAVED SKINS -->
          <div v-if="activeTab === 'saved'" key="saved" class="z-scroll-pane flex-1 min-h-0 overflow-y-auto pr-2 pb-2">
            <TransitionGroup name="z-grid-flip" tag="div" class="grid grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4 gap-4 p-1">
              <!-- Import Skin Tile (Matches Offline Add Instance Tile) -->
              <button
                key="import-skin-tile"
                type="button"
                class="z-card-stagger group relative z-card z-card-interactive border border-white/15 hover:border-accent/60 p-5 flex flex-col items-center justify-center min-h-[246px] h-full text-center transition-all duration-300 hover:shadow-[0_8px_30px_var(--color-accent-glow)] hover:-translate-y-0.5 cursor-pointer"
                style="--z-stagger: 0;"
                :title="$t('skins.import_tooltip')"
                @click="addSkin"
              >
                <div class="w-12 h-12 rounded-2xl bg-accent/10 border border-accent/30 flex items-center justify-center text-accent-bright group-hover:scale-110 group-hover:bg-accent/20 transition-all shadow-[0_0_16px_var(--color-accent-glow)] mb-3">
                  <svg class="w-6 h-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5">
                    <line x1="12" y1="5" x2="12" y2="19" />
                    <line x1="5" y1="12" x2="19" y2="12" />
                  </svg>
                </div>
                <div class="text-xs font-bold text-white group-hover:text-accent-bright transition-colors">
                  {{ $t('skins.import_custom_skin') }}
                </div>
                <span class="text-[11px] text-slate-400 font-mono mt-1">{{ $t('skins.png_dimensions') }}</span>
              </button>

              <!-- 2-Zone Saved Skin Cards (Cohesive with Server & Offline Cards) -->
              <div
                v-for="(skin, sIdx) in skins"
                :key="skin.id"
                class="z-card-stagger group z-card p-0 overflow-hidden flex flex-col cursor-pointer transition-all duration-300 hover:-translate-y-0.5"
                :class="
                  isSelected(skin)
                    ? 'border-accent ring-1 ring-accent/60 shadow-[0_14px_30px_-8px_rgba(0,0,0,0.5),0_0_24px_-4px_var(--color-accent-glow)]'
                    : 'hover:border-accent/45 hover:shadow-[0_14px_30px_-8px_rgba(0,0,0,0.5),0_0_22px_-6px_var(--color-accent-glow)]'
                "
                :style="{ '--z-stagger': sIdx + 1 }"
                @click="selectSkin(skin)"
              >
                <!-- Top Zone: 3D Isometric Skin Artwork -->
                <div
                  class="relative h-36 w-full flex items-center justify-center overflow-hidden bg-well/65 shrink-0"
                  style="background: radial-gradient(circle at 50% 65%, rgba(var(--color-accent-comma, 71, 210, 201), 0.14), transparent 65%), rgb(var(--color-well-rgb, 7 11 16) / 0.58);"
                >
                  <img
                    :src="skin.renderUrl || skin.dataUrl"
                    class="h-32 object-contain drop-shadow-[0_6px_16px_rgba(0,0,0,0.65)] transition-transform duration-300 group-hover:scale-105"
                    alt=""
                  />

                  <!-- Top-Left Badge -->
                  <span
                    v-if="skin.isActive"
                    class="absolute top-2.5 left-2.5 text-[9px] font-black uppercase tracking-wider px-2 py-0.5 rounded-full bg-accent text-accent-ink shadow-sm"
                  >
                    {{ $t('skins.badge_active') }}
                  </span>
                  <span
                    v-else-if="skin.isPreset"
                    class="absolute top-2.5 left-2.5 text-[9px] font-bold uppercase tracking-wider px-2 py-0.5 rounded-full bg-black/55 backdrop-blur-md text-accent-bright border border-accent/35"
                  >
                    {{ $t('skins.badge_default') }}
                  </span>
                  <span
                    v-else
                    class="absolute top-2.5 left-2.5 text-[9px] font-mono uppercase px-2 py-0.5 rounded-full bg-black/55 backdrop-blur-md text-slate-300 border border-white/15"
                  >
                    {{ skin.variant || 'classic' }}
                  </span>

                  <!-- Top-Right Hover Quick Actions -->
                  <div class="absolute top-2.5 right-2.5 flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                    <button
                      type="button"
                      class="w-6 h-6 rounded-full bg-black/60 backdrop-blur-md border border-white/15 text-slate-300 hover:text-accent-bright flex items-center justify-center cursor-pointer"
                      :title="$t('skins.edit_studio')"
                      @click.stop="openStudio(skin)"
                    >
                      <svg class="w-3 h-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <path d="M17 3a2.828 2.828 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5L17 3z" />
                      </svg>
                    </button>
                    <button
                      v-if="!skin.isActive && skin.filename"
                      type="button"
                      class="w-6 h-6 rounded-full bg-black/60 backdrop-blur-md border border-white/15 text-slate-300 hover:text-rose-400 flex items-center justify-center cursor-pointer"
                      :title="$t('skins.delete_skin_tooltip')"
                      @click.stop="deleteSingleSkin(skin)"
                    >
                      <svg class="w-3 h-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <path d="M3 6h18" />
                        <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
                      </svg>
                    </button>
                  </div>
                </div>

                <!-- Bottom Zone: Title & Inline Rename -->
                <div class="p-3 border-t border-white/10 flex items-center justify-between gap-2 min-h-[50px]">
                  <div
                    v-if="editingSkinId === skin.id"
                    class="flex items-center gap-1 w-full"
                    @click.stop
                  >
                    <input
                      :id="`skin-rename-${skin.id}`"
                      v-model="editingName"
                      class="z-input !py-1 !px-2 text-xs font-bold w-full"
                      placeholder="skin_name.png"
                      @keyup.enter="saveRename(skin)"
                      @keyup.esc="cancelRename"
                      @blur="saveRename(skin)"
                    />
                  </div>
                  <div
                    v-else
                    class="flex items-center justify-between w-full group/name gap-1.5 min-w-0"
                    :title="'Click to rename ' + skin.label"
                    @click.stop="startRename(skin)"
                  >
                    <div class="text-xs font-bold text-white truncate flex-1 min-w-0 group-hover/name:text-accent-bright transition-colors">
                      {{ skin.label }}
                    </div>
                    <button
                      v-if="!skin.isPreset"
                      type="button"
                      class="opacity-0 group-hover/name:opacity-100 text-slate-400 hover:text-accent-bright p-0.5 rounded transition-opacity shrink-0 cursor-pointer"
                      :title="$t('skins.rename_tooltip')"
                    >
                      <svg class="w-3 h-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7" />
                        <path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z" />
                      </svg>
                    </button>
                  </div>
                </div>
              </div>
            </TransitionGroup>

            <div v-if="skins.length === 0" class="z-card-stagger text-slate-400 text-sm py-12 text-center flex flex-col items-center gap-3" style="--z-stagger: 0;">
              <div class="w-12 h-12 rounded-2xl bg-accent/10 border border-accent/30 flex items-center justify-center text-accent-bright">
                <svg class="w-6 h-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
                  <path d="M20.38 3.46 16 2a4 4 0 0 1-8 0L3.62 3.46a2 2 0 0 0-1.34 2.23l.58 3.47a1 1 0 0 0 .99.84H6v10a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V10h2.15a1 1 0 0 0 .99-.84l.58-3.47a2 2 0 0 0-1.34-2.23z" />
                </svg>
              </div>
              <div class="text-white font-bold text-sm">{{ $t('skins.no_saved_title') }}</div>
              <div class="text-slate-400 text-xs max-w-xs">{{ $t('skins.no_saved_desc') }}</div>
            </div>
          </div>

          <!-- TAB 2: BROWSE LIBRARY (Clone by Username & Community Skins) -->
          <div v-else-if="activeTab === 'library'" key="library" class="z-scroll-pane flex-1 min-h-0 overflow-y-auto pr-2 pb-2 flex flex-col gap-4">
            <!-- 1. Clone by Minecraft Username -->
            <div class="z-piece-top z-card p-4">
              <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                  <div class="z-section text-white font-bold text-sm">{{ $t('skins.clone_title') }}</div>
                  <p class="text-xs text-slate-400 mt-0.5">{{ $t('skins.clone_desc') }}</p>
                </div>
                <div class="flex gap-2 sm:w-80 shrink-0">
                  <input
                    v-model="cloneUsername"
                    class="z-input flex-1 text-xs py-2 px-3"
                    :placeholder="$t('skins.clone_placeholder')"
                    @keydown.enter="cloneSkinByUsername"
                  />
                  <button
                    type="button"
                    class="z-btn-accent text-xs px-4 py-2 rounded-xl font-bold shrink-0 cursor-pointer"
                    :disabled="cloning || !cloneUsername.trim()"
                    @click="cloneSkinByUsername"
                  >
                    <span v-if="cloning" class="inline-flex items-center gap-1.5">
                      <span class="inline-block w-3 h-3 border-2 border-accent-ink border-t-transparent rounded-full animate-spin"></span>
                      {{ $t('skins.fetching') }}
                    </span>
                    <span v-else>{{ $t('skins.grab_skin') }}</span>
                  </button>
                </div>
              </div>
            </div>

            <!-- 2. Community Skin Library Header & Pagination -->
            <div class="z-piece-top flex items-center justify-between flex-wrap gap-2.5 px-1">
              <div>
                <div class="z-section text-white font-bold text-sm">{{ $t('skins.community_title') }}</div>
                <p class="text-xs text-slate-400 mt-0.5">{{ $t('skins.community_desc') }}</p>
              </div>
              <div class="flex items-center gap-2">
                <button
                  type="button"
                  class="px-3 py-1.5 rounded-xl border border-white/12 bg-white/5 hover:border-white/25 text-xs font-bold text-slate-300 hover:text-white disabled:opacity-40 cursor-pointer"
                  :disabled="communityLoading || currentPageIndex <= 0"
                  @click="onPrevPage"
                >
                  {{ $t('skins.prev_page') }}
                </button>
                <span class="text-xs font-mono text-accent-bright font-bold z-well px-3 py-1 rounded-xl">
                  {{ $t('skins.page_indicator', { page: currentPageIndex + 1 }) }}
                </span>
                <button
                  type="button"
                  class="px-3 py-1.5 rounded-xl border border-white/12 bg-white/5 hover:border-white/25 text-xs font-bold text-slate-300 hover:text-white disabled:opacity-40 cursor-pointer"
                  :disabled="communityLoading || !nextCursor"
                  @click="onNextPage"
                >
                  {{ $t('skins.next_page') }}
                </button>
              </div>
            </div>

            <!-- Loading State -->
            <div v-if="communityLoading" class="z-card-stagger py-16 text-center text-slate-400 text-xs flex flex-col items-center gap-3 z-card" style="--z-stagger: 0;">
              <span class="inline-block w-6 h-6 border-2 border-accent border-t-transparent rounded-full animate-spin"></span>
              <span>{{ $t('skins.loading_community') }}</span>
            </div>

            <!-- Error / Empty State -->
            <div v-else-if="communitySkins.length === 0" class="z-card-stagger py-12 text-center text-slate-400 text-xs z-card" style="--z-stagger: 0;">
              {{ $t('skins.no_community') }}
            </div>

            <!-- 2-Zone Community Skin Cards -->
            <div v-else class="grid grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4 gap-4 p-1">
              <div
                v-for="(skin, cIdx) in communitySkins"
                :key="skin.id"
                class="z-card-stagger group z-card p-0 overflow-hidden flex flex-col cursor-pointer transition-all duration-300 hover:-translate-y-0.5"
                :class="
                  isSelected(skin)
                    ? 'border-accent ring-1 ring-accent/60 shadow-[0_14px_30px_-8px_rgba(0,0,0,0.5),0_0_24px_-4px_var(--color-accent-glow)]'
                    : 'hover:border-accent/45 hover:shadow-[0_14px_30px_-8px_rgba(0,0,0,0.5),0_0_22px_-6px_var(--color-accent-glow)]'
                "
                :style="{ '--z-stagger': cIdx }"
                @click="selectCommunitySkin(skin)"
              >
                <div
                  class="relative h-36 w-full flex items-center justify-center overflow-hidden bg-well/65 shrink-0"
                  style="background: radial-gradient(circle at 50% 65%, rgba(var(--color-accent-comma, 71, 210, 201), 0.14), transparent 65%), rgb(var(--color-well-rgb, 7 11 16) / 0.58);"
                >
                  <img
                    :src="skin.renderUrl || skin.textureUrl"
                    class="h-32 object-contain drop-shadow-[0_6px_16px_rgba(0,0,0,0.65)] transition-transform duration-300 group-hover:scale-105"
                    alt=""
                  />
                  <span class="absolute top-2.5 left-2.5 text-[9px] font-mono uppercase px-2 py-0.5 rounded-full bg-black/55 backdrop-blur-md text-slate-300 border border-white/15">
                    {{ skin.variant || 'classic' }}
                  </span>
                  <button
                    type="button"
                    class="absolute top-2.5 right-2.5 w-6 h-6 rounded-full bg-black/60 backdrop-blur-md border border-white/15 text-slate-300 hover:text-accent-bright opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center cursor-pointer"
                    title="Open and edit in Paint Studio"
                    @click.stop="openCommunityInStudio(skin)"
                  >
                    <svg class="w-3 h-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <path d="M17 3a2.828 2.828 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5L17 3z" />
                    </svg>
                  </button>
                </div>

                <div class="p-3 border-t border-white/10 flex items-center justify-between gap-2">
                  <div class="text-xs font-bold text-white truncate flex-1 min-w-0" :title="skin.name">{{ skin.name }}</div>
                  <button
                    type="button"
                    class="px-2.5 py-1 rounded-xl border border-white/12 bg-white/5 hover:border-accent/45 hover:text-accent-bright text-[11px] font-semibold text-slate-300 shrink-0 cursor-pointer transition-all"
                    @click.stop="selectCommunitySkin(skin)"
                  >
                    {{ $t('common.preview') }}
                  </button>
                </div>
              </div>
            </div>
          </div>

          <!-- TAB 3: OFFICIAL MOJANG CAPES -->
          <div v-else-if="activeTab === 'capes'" key="capes" class="z-scroll-pane flex-1 min-h-0 overflow-y-auto pr-2 pb-2 flex flex-col gap-4">
            <div class="z-piece-top z-card p-4 flex items-center justify-between gap-3">
              <div>
                <h3 class="text-white font-bold text-sm flex items-center gap-2">
                  <span class="w-2 h-2 rounded-full bg-accent animate-pulse"></span>
                  {{ $t('skins.capes_title') }}
                </h3>
                <p class="text-slate-400 text-xs mt-0.5">{{ $t('skins.capes_subtitle') }}</p>
              </div>
              <button
                type="button"
                class="px-3 py-1.5 rounded-xl border border-white/12 bg-white/5 hover:border-accent/45 text-slate-300 hover:text-white text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
                :disabled="loadingCapes"
                @click="loadCapes"
              >
                <svg class="w-3.5 h-3.5 text-accent-bright" :class="{ 'animate-spin': loadingCapes }" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
                </svg>
                <span>{{ $t('common.refresh') }}</span>
              </button>
            </div>

            <div v-if="loadingCapes" class="z-card-stagger py-16 text-center text-slate-400 text-xs flex flex-col items-center gap-3 z-card" style="--z-stagger: 0;">
              <span class="inline-block w-6 h-6 border-2 border-accent border-t-transparent rounded-full animate-spin"></span>
              <span>{{ $t('skins.loading_capes') }}</span>
            </div>

            <div v-else-if="capes.length === 0" class="z-card-stagger py-16 text-center flex flex-col items-center justify-center p-6 z-card" style="--z-stagger: 0;">
              <div class="w-12 h-12 rounded-2xl bg-accent/10 border border-accent/30 flex items-center justify-center text-accent-bright mb-3 shadow-[0_0_15px_var(--color-accent-glow)]">
                <svg class="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
                </svg>
              </div>
              <h4 class="text-white font-bold text-sm mb-1">{{ $t('skins.no_capes_title') }}</h4>
              <p class="text-slate-400 text-xs max-w-md leading-relaxed">{{ $t('skins.no_capes_desc') }}</p>
            </div>

            <div v-else class="grid grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4 gap-4 p-1">
              <div
                v-for="(cape, capeIdx) in capes"
                :key="cape.id"
                class="z-card-stagger group z-card p-0 overflow-hidden flex flex-col cursor-pointer transition-all duration-300 hover:-translate-y-0.5"
                :class="
                  cape.state === 'ACTIVE' || selectedCape?.id === cape.id
                    ? 'border-accent ring-1 ring-accent/60 shadow-[0_14px_30px_-8px_rgba(0,0,0,0.5),0_0_24px_-4px_var(--color-accent-glow)]'
                    : 'hover:border-accent/45 hover:shadow-[0_14px_30px_-8px_rgba(0,0,0,0.5),0_0_22px_-6px_var(--color-accent-glow)]'
                "
                :style="{ '--z-stagger': capeIdx }"
                @click="selectCape(cape)"
              >
                <div
                  class="relative h-36 w-full flex items-center justify-center overflow-hidden bg-well/65 shrink-0"
                  style="background: radial-gradient(circle at 50% 65%, rgba(var(--color-accent-comma, 71, 210, 201), 0.14), transparent 65%), rgb(var(--color-well-rgb, 7 11 16) / 0.58);"
                >
                  <img
                    :src="cape.url"
                    class="h-28 object-contain image-render-pixel drop-shadow-[0_6px_16px_rgba(0,0,0,0.65)] transition-transform duration-300 group-hover:scale-105"
                    alt="Cape texture"
                  />
                  <span
                    v-if="cape.state === 'ACTIVE'"
                    class="absolute top-2.5 right-2.5 text-[9px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-emerald-500/85 text-slate-950 shadow-sm"
                  >
                    {{ $t('skins.equipped_badge') }}
                  </span>
                </div>

                <div class="p-3 border-t border-white/10 flex items-center justify-between gap-2">
                  <span class="text-xs font-bold text-white truncate">
                    {{ cape.alias || 'Official Cape' }}
                  </span>
                  <button
                    v-if="cape.state !== 'ACTIVE'"
                    type="button"
                    class="z-btn-accent px-3 py-1 rounded-xl text-[11px] font-bold shrink-0 cursor-pointer"
                    :disabled="equippingCape"
                    @click.stop="equipCape(cape)"
                  >
                    {{ $t('skins.equip_cape') }}
                  </button>
                  <button
                    v-else
                    type="button"
                    class="px-3 py-1 rounded-xl text-[11px] font-bold border border-rose-500/40 bg-rose-500/15 text-rose-300 hover:bg-rose-500/25 shrink-0 cursor-pointer"
                    :disabled="equippingCape"
                    @click.stop="unequipCapeAction()"
                  >
                    {{ $t('skins.unequip_cape') }}
                  </button>
                </div>
              </div>
            </div>
          </div>
        </Transition>
      </div>
    </div>
  </div>
</template>

<script setup>
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { usePageStagger } from '../lib/useStagger';
const { staggerActive } = usePageStagger();
import Player3DPreview from '../components/Player3DPreview.vue';
import SkinStudio from '../components/studio/SkinStudio.vue';
import SkinAiStudio from '../components/studio/SkinAiStudio.vue';
import { createStudioState } from '../components/studio/skinStudioState';
import {
  api,
  createDefaultSteveDataUrl,
  getCachedActiveSkin,
  onSkinUpdated,
  pickFile,
  PNG_FILTER,
  renderSkinIsometric3D,
} from '../lib/api';

const emit = defineEmits(['request-auth']);

const props = defineProps({
  session: { type: Object, default: null },
});

const initialSkin = getCachedActiveSkin();
const previewRef = ref(null);
const previewUrl = ref(initialSkin?.dataUrl || null);
const skins = ref([]);
const statusText = ref('');
const variant = ref(initialSkin?.variant || 'classic');
const selectedSkinId = ref(initialSkin ? 'active_skin' : null);
const selectedSkin = ref(null);
const saving = ref(false);
const activeTab = ref('saved'); // 'saved' | 'library' | 'capes' | 'studio'
const showAiStudioModal = ref(false);

// Capes state
const capes = ref([]);
const selectedCape = ref(null);
const activeCapeUrl = ref(null);
const loadingCapes = ref(false);
const equippingCape = ref(false);

async function onSelectCapesTab() {
  activeTab.value = 'capes';
  await loadCapes();
}

async function loadCapes() {
  loadingCapes.value = true;
  try {
    const list = await api.getUserCapes();
    capes.value = list || [];
    const active = capes.value.find((c) => c.state === 'ACTIVE');
    if (active) {
      selectedCape.value = active;
      activeCapeUrl.value = active.url;
    }
  } catch (err) {
    console.error('Failed to load user capes:', err);
    capes.value = [];
  } finally {
    loadingCapes.value = false;
  }
}

function selectCape(cape) {
  selectedCape.value = cape;
  activeCapeUrl.value = cape.url;
}

async function equipCape(cape) {
  equippingCape.value = true;
  try {
    await api.setActiveCape(cape.id);
    await loadCapes();
    statusText.value = 'Cape equipped successfully!';
    setTimeout(() => {
      statusText.value = '';
    }, 3000);
  } catch (err) {
    console.error('Failed to equip cape:', err);
    statusText.value = `Failed to equip cape: ${err}`;
  } finally {
    equippingCape.value = false;
  }
}

async function unequipCapeAction() {
  equippingCape.value = true;
  try {
    await api.unequipCape();
    activeCapeUrl.value = null;
    selectedCape.value = null;
    await loadCapes();
    statusText.value = 'Cape removed.';
    setTimeout(() => {
      statusText.value = '';
    }, 3000);
  } catch (err) {
    console.error('Failed to remove cape:', err);
    statusText.value = `Failed to remove cape: ${err}`;
  } finally {
    equippingCape.value = false;
  }
}

// Feature flag: set to true when AI studio is ready for production
const ENABLE_AI_STUDIO = false;

// Paint Studio instance
const studioInstance = createStudioState();

async function onAiConceptSelected(concept) {
  showAiStudioModal.value = false;
  if (studioInstance && concept.dataUrl) {
    await studioInstance.loadFromDataUrl(concept.dataUrl, concept.name || 'ai_concept_draft.png', concept.variant || 'classic');
    activeTab.value = 'studio';
    statusText.value = 'Loaded AI concept draft into Paint Studio.';
  }
}

function openStudio(skin = null) {
  const target = skin || selectedSkin.value || skins.value[0];
  if (target && target.dataUrl) {
    studioInstance.loadFromDataUrl(target.dataUrl, target.label || 'custom_skin.png', target.variant || 'classic');
  } else {
    studioInstance.loadTemplate('steve');
  }
  activeTab.value = 'studio';
}

function openStudioNew() {
  studioInstance.loadTemplate('steve');
  activeTab.value = 'studio';
}

async function openCommunityInStudio(skin) {
  statusText.value = `Loading '${skin.name}' for Studio…`;
  try {
    const fetched = await api.fetchSkinByUrl(skin.textureUrl, skin.name);
    if (fetched && fetched.dataUrl) {
      await studioInstance.loadFromDataUrl(fetched.dataUrl, `${skin.name}.png`, skin.variant || 'classic');
      activeTab.value = 'studio';
      statusText.value = '';
    }
  } catch (err) {
    console.error('Failed to load community skin into studio:', err);
    statusText.value = `Failed to load skin for studio: ${err}`;
  }
}

async function onStudioSkinSaved() {
  await refreshGallery();
}

async function onStudioSkinApplied() {
  await refreshGallery();
}

// Username cloning
const cloneUsername = ref('');
const cloning = ref(false);

// Community Library API with cursor-based pagination
const communitySkins = ref([]);
const cursorStack = ref([null]); // stack of cursor tokens for previous/next navigation
const currentPageIndex = ref(0);
const nextCursor = ref(null);
const communityLoading = ref(false);

// Inline rename
const editingSkinId = ref(null);
const editingName = ref('');

let unlistenSkin = null;

const canDelete = computed(() => {
  if (!selectedSkin.value) return false;
  return !selectedSkin.value.isActive && !selectedSkin.value.isLibrary && selectedSkin.value.filename;
});

function isSelected(skin) {
  return skin.id === selectedSkinId.value;
}

onMounted(async () => {
  await refreshGallery();
  try {
    unlistenSkin = await onSkinUpdated(() => {
      refreshGallery();
    });
  } catch (err) {
    console.warn('Skin update listener unavailable:', err);
  }
});

watch(
  () => props.session,
  () => {
    refreshGallery();
  }
);

function onSelectLibraryTab() {
  activeTab.value = 'library';
  if (communitySkins.value.length === 0 && !communityLoading.value) {
    cursorStack.value = [null];
    currentPageIndex.value = 0;
    loadCommunitySkins(null);
  }
}

function reloadCurrentCommunityPage() {
  const currentCursor = cursorStack.value[currentPageIndex.value] || null;
  loadCommunitySkins(currentCursor);
}

function onNextPage() {
  if (!nextCursor.value || communityLoading.value) return;
  currentPageIndex.value++;
  cursorStack.value[currentPageIndex.value] = nextCursor.value;
  loadCommunitySkins(nextCursor.value);
}

function onPrevPage() {
  if (currentPageIndex.value <= 0 || communityLoading.value) return;
  currentPageIndex.value--;
  const prevCursor = cursorStack.value[currentPageIndex.value] || null;
  loadCommunitySkins(prevCursor);
}

async function loadCommunitySkins(afterCursor = null) {
  communityLoading.value = true;
  try {
    const res = await api.fetchCommunitySkins(afterCursor);
    if (res && Array.isArray(res.skins)) {
      nextCursor.value = res.nextAfter || null;
      // Pre-compute 3D isometric character body renders for all cards
      const enriched = await Promise.all(
        res.skins.map(async (s) => {
          let render = null;
          try {
            render = await renderSkinIsometric3D(s.textureUrl, s.variant || 'classic');
          } catch {
            render = s.textureUrl;
          }
          return {
            ...s,
            renderUrl: render || s.textureUrl,
            isLibrary: true,
          };
        })
      );
      communitySkins.value = enriched;
    }
  } catch (err) {
    console.error('Failed to load community skins:', err);
    statusText.value = `Failed to load community skins: ${err}`;
  } finally {
    communityLoading.value = false;
  }
}

async function refreshGallery() {
  try {
    const rawList = [];
    const seenDataUrls = new Set();

    // 1. Fetch current active skin (auto-pull from Mojang if logged in and not yet cached)
    let active = await api.getActiveSkin();
    if ((!active || !active.dataUrl) && props.session?.uuid) {
      try {
        active = await api.fetchMojangSkinActive(props.session.uuid);
      } catch (e) {
        console.warn('Failed to auto-pull Mojang skin:', e);
      }
    }
    let hasActive = false;
    if (active && active.dataUrl) {
      hasActive = true;
      seenDataUrls.add(active.dataUrl);
      const activeLabel = (active.name && active.name !== 'active_skin.png') ? active.name : 'Active Skin.png';
      rawList.push({
        id: 'active_skin',
        label: activeLabel,
        filename: null,
        dataUrl: active.dataUrl,
        variant: active.variant || 'classic',
        isActive: true,
      });
    }

    // 2. Fetch history skins
    const history = (await api.getSkinHistory()) || [];
    let savedIndex = 1;
    for (let i = 0; i < history.length; i++) {
      const h = history[i];
      if (!h.dataUrl || seenDataUrls.has(h.dataUrl)) continue;
      seenDataUrls.add(h.dataUrl);

      let cleanName = h.name ? h.name.replace(/^\d+-/, '') : `skin_${savedIndex}.png`;
      if (cleanName === 'active_skin.png' || cleanName === 'active_skin') {
        cleanName = `Saved Skin ${savedIndex}.png`;
      }
      savedIndex++;

      rawList.push({
        id: `history_${h.name || i}`,
        label: cleanName,
        filename: h.name,
        dataUrl: h.dataUrl,
        variant: h.variant || 'classic',
        isActive: false,
      });
    }

    // Always include Zircon-Steve as a built-in default character option
    const defaultDataUrl = createDefaultSteveDataUrl();
    if (!seenDataUrls.has(defaultDataUrl)) {
      rawList.push({
        id: 'default_steve',
        label: 'Zircon-Steve.png',
        filename: null,
        dataUrl: defaultDataUrl,
        variant: 'classic',
        isActive: rawList.length === 0,
        isPreset: true,
      });
    }

    // Pre-render 3D isometric character body renders for each skin card
    const enriched = await Promise.all(
      rawList.map(async (skin) => {
        let render = null;
        try {
          render = await renderSkinIsometric3D(skin.dataUrl, skin.variant || 'classic');
        } catch {
          render = skin.dataUrl;
        }
        return { ...skin, renderUrl: render };
      })
    );

    skins.value = enriched;

    // Maintain selection or default to active
    if (!selectedSkinId.value || !skins.value.some((s) => s.id === selectedSkinId.value)) {
      const activeItem = skins.value.find((s) => s.isActive) || skins.value[0];
      if (activeItem) {
        selectSkin(activeItem);
      }
    }
  } catch (err) {
    console.error('Failed to refresh skins gallery:', err);
    statusText.value = `Error loading skins: ${err}`;
  }
}

function selectSkin(skin) {
  selectedSkinId.value = skin.id;
  selectedSkin.value = skin;
  previewUrl.value = skin.dataUrl;
  variant.value = skin.variant || 'classic';
  statusText.value = '';
}

async function selectCommunitySkin(skin) {
  selectedSkinId.value = skin.id;
  statusText.value = `Loading '${skin.name}' for preview…`;
  try {
    const fetched = await api.fetchSkinByUrl(skin.textureUrl, skin.name);
    if (fetched && fetched.dataUrl) {
      const item = {
        id: skin.id,
        label: `${skin.name}.png`,
        dataUrl: fetched.dataUrl,
        variant: skin.variant || 'classic',
        isLibrary: true,
      };
      selectedSkin.value = item;
      previewUrl.value = fetched.dataUrl;
      variant.value = skin.variant || 'classic';
      statusText.value = `Selected '${skin.name}'. Click 'Apply & Sync' or 'Save to My Skins'.`;
    }
  } catch (err) {
    console.error('Failed to fetch community skin for preview:', err);
    statusText.value = `Failed to preview skin: ${err}`;
  }
}

watch(
  activeTab,
  (tab) => {
    if (tab !== 'studio' && tab !== 'ai') {
      nextTick(() => {
        previewRef.value?.resize?.();
      });
    }
  }
);

function selectVariant(next) {
  if (variant.value === next) return;
  variant.value = next;
  onVariantChange();
}

async function onVariantChange() {
  if (selectedSkin.value) {
    selectedSkin.value.variant = variant.value;
  }
  if (selectedSkin.value?.isActive) {
    try {
      await api.setActiveSkinVariant(variant.value);
      statusText.value = `Model variant updated to ${variant.value}`;
    } catch (err) {
      console.error('Failed to update variant:', err);
    }
  }
}

async function saveAction() {
  if (!previewUrl.value) return;
  saving.value = true;
  statusText.value = 'Applying skin…';
  try {
    const isMojangUser = !!props.session?.username;

    if (selectedSkin.value?.isLibrary || selectedSkin.value?.isPreset) {
      // Save preset/library/cloned skin to history & active
      const bytes = dataUrlToBytes(previewUrl.value);
      await api.saveSkinBytes(selectedSkin.value.label || 'zircon_steve.png', bytes, variant.value);
    } else if (selectedSkin.value?.filename && !selectedSkin.value.isActive) {
      // Activate history skin
      await api.activateHistorySkin(selectedSkin.value.filename, variant.value);
    } else if (selectedSkin.value?.isActive) {
      await api.setActiveSkinVariant(variant.value);
    }

    // Sync to Mojang if logged in
    if (isMojangUser) {
      statusText.value = 'Syncing skin to Mojang account…';
      try {
        await api.uploadSkinToMojang(variant.value);
        statusText.value = 'Skin successfully applied & synced to Minecraft!';
      } catch (uploadErr) {
        console.warn('Mojang skin upload failed:', uploadErr);
        statusText.value = `Applied locally (Mojang sync notice: ${uploadErr})`;
      }
    } else {
      statusText.value = 'Skin applied locally (sign in to sync to Minecraft)';
    }
    await refreshGallery();
  } catch (err) {
    console.error('Failed to save skin:', err);
    statusText.value = `Error applying skin: ${err}`;
  } finally {
    saving.value = false;
  }
}

async function saveLibrarySkinToGallery() {
  if (!previewUrl.value || !selectedSkin.value) return;
  try {
    statusText.value = 'Saving to your skin gallery…';
    const bytes = dataUrlToBytes(previewUrl.value);
    const skinName = selectedSkin.value.label || 'custom_skin.png';
    await api.saveSkinBytes(skinName, bytes, variant.value);
    statusText.value = `Saved '${skinName}' to your skin gallery!`;
    await refreshGallery();
    activeTab.value = 'saved';
  } catch (err) {
    console.error('Failed to save library skin:', err);
    statusText.value = `Error saving skin: ${err}`;
  }
}

async function cloneSkinByUsername() {
  const username = cloneUsername.value.trim();
  if (!username) return;
  cloning.value = true;
  statusText.value = `Fetching skin for '${username}'…`;
  try {
    const skin = await api.fetchSkinByUsername(username);
    if (skin && skin.dataUrl) {
      const render = await renderSkinIsometric3D(skin.dataUrl, skin.variant || 'classic');
      const clonedItem = {
        id: `cloned_${username}_${Date.now()}`,
        label: `${username}.png`,
        dataUrl: skin.dataUrl,
        renderUrl: render || skin.dataUrl,
        variant: skin.variant || 'classic',
        isLibrary: true,
      };
      selectedSkinId.value = clonedItem.id;
      selectedSkin.value = clonedItem;
      previewUrl.value = skin.dataUrl;
      variant.value = skin.variant || 'classic';
      statusText.value = `Cloned skin for '${username}'! Click 'Apply & Sync' or 'Save to My Skins'.`;
    }
  } catch (err) {
    console.error('Failed to clone skin:', err);
    statusText.value = `Could not find skin for '${username}' (${err})`;
  } finally {
    cloning.value = false;
  }
}

async function addSkin() {
  const path = await pickFile(PNG_FILTER);
  if (!path) return;
  try {
    statusText.value = 'Importing skin…';
    await api.saveSkin(path, variant.value);
    statusText.value = 'Skin imported successfully!';
    await refreshGallery();
  } catch (err) {
    console.error('Failed to import skin:', err);
    statusText.value = `Error importing skin: ${err}`;
  }
}

function startRename(skin) {
  editingSkinId.value = skin.id;
  editingName.value = skin.label;
  nextTick(() => {
    const input = document.getElementById(`skin-rename-${skin.id}`);
    if (input) {
      input.focus();
      input.select();
    }
  });
}

function cancelRename() {
  editingSkinId.value = null;
  editingName.value = '';
}

async function saveRename(skin) {
  if (editingSkinId.value !== skin.id) return;
  const rawNewName = editingName.value.trim();
  editingSkinId.value = null;
  if (!rawNewName || rawNewName === skin.label) return;

  try {
    statusText.value = 'Renaming skin…';
    const targetFilename = skin.isActive ? null : skin.filename;
    const updatedName = await api.renameSkin(targetFilename, rawNewName);
    statusText.value = `Renamed to ${updatedName}!`;
    await refreshGallery();
  } catch (err) {
    console.error('Failed to rename skin:', err);
    statusText.value = `Error renaming skin: ${err}`;
  }
}

async function deleteAction() {
  if (!selectedSkin.value?.filename) return;
  await deleteSingleSkin(selectedSkin.value);
}

async function deleteSingleSkin(skin) {
  if (!skin.filename || skin.isActive || skin.isLibrary) return;
  try {
    await api.deleteHistorySkin(skin.filename);
    selectedSkinId.value = null;
    await refreshGallery();
    statusText.value = 'Skin deleted.';
  } catch (err) {
    console.error('Failed to delete skin:', err);
    statusText.value = `Error deleting skin: ${err}`;
  }
}

function dataUrlToBytes(dataUrl) {
  const base64 = dataUrl.split(',')[1];
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return Array.from(bytes);
}
</script>

<style scoped>
.image-render-pixel {
  image-rendering: pixelated;
}
</style>

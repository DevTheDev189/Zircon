<template>
  <Teleport to="body">
    <Transition name="z-stage-overlay">
    <div
      v-if="open"
      class="z-modal-backdrop select-none"
      @click.self="close"
    >
      <div
        class="z-stage-card z-modal-dialog w-full max-w-4xl max-h-[90vh] flex flex-col p-6 relative overflow-hidden"
      >
        <!-- Connected Server Banner Specular Header Glow -->
        <div
          v-if="server?.banner || server?.bannerUrl"
          class="absolute inset-x-0 top-0 h-28 overflow-hidden pointer-events-none opacity-25 z-0"
        >
          <img
            :src="server.banner || server.bannerUrl"
            alt=""
            class="w-full h-full object-cover blur-sm"
          />
          <div class="absolute inset-0 bg-gradient-to-b from-transparent via-card/65 to-card" />
        </div>

      <!-- Modal Header -->

      <div class="relative z-40 flex items-center justify-between pb-4 border-b border-white/10 mb-4 shrink-0">

        <div class="min-w-0">

          <div class="flex items-center gap-2.5">

            <h3 class="text-white font-extrabold text-lg truncate">

              {{ server?.name || server?.address || $t('server_config.title') }}

            </h3>

            <span
              v-if="serverData?.hasBom"
              class="px-2 py-0.5 rounded-full text-[10px] font-extrabold uppercase tracking-wider bg-accent/15 text-accent-bright border border-accent/35"
            >

              {{ $t('server_config.managed_sync') }}

            </span>

          </div>

          <div class="flex items-center gap-2 mt-1 text-xs text-slate-400 font-mono">

            <span class="truncate text-slate-300">{{ server?.address }}</span>

            <template v-if="serverData?.minecraftVersion">

              <span class="text-slate-600">•</span>

              <span class="text-slate-300">MC {{ serverData.minecraftVersion }}</span>

            </template>

            <template v-if="serverData?.loaderType">

              <span class="text-slate-600">•</span>

              <span class="text-accent-bright capitalize">{{ serverData.loaderType }} {{ serverData.loaderVersion || '' }}</span>

            </template>

          </div>

        </div>



        <div class="flex items-center gap-2 shrink-0">

          <!-- Open Folder split-button dropdown -->
          <div class="relative inline-flex items-stretch rounded-xl overflow-visible border border-white/15 shadow-sm h-8 bg-white/5">
            <button
              class="hover:bg-white/10 hover:text-white text-xs px-3 font-semibold text-slate-200 flex items-center gap-1.5 transition-colors rounded-l-xl cursor-pointer"
              @click="openFolder(null)"
              title="Open Server Instance Folder (.minecraft)"
            >
              <svg class="w-3.5 h-3.5 text-accent-bright shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" />
              </svg>
              <span>{{ $t('server_config.folder_btn') }}</span>
            </button>
            <button
              class="hover:bg-white/10 hover:text-white text-xs px-2 border-l border-white/12 text-slate-400 hover:text-white flex items-center justify-center transition-colors rounded-r-xl cursor-pointer"
              @click="showOpenFolderDropdown = !showOpenFolderDropdown"
              title="Choose Subfolder"
            >
              <svg class="w-3 h-3 transition-transform" :class="{ 'rotate-180': showOpenFolderDropdown }" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" />
              </svg>
            </button>

            <!-- Dropdown Menu -->
            <transition name="dropdown-pop">
              <div
                v-if="showOpenFolderDropdown"
                class="z-popover-glass absolute right-0 top-full mt-1.5 w-52 rounded-2xl p-1.5 z-50 text-xs text-slate-200"
              >
                <button class="w-full text-left px-3 py-1.5 rounded-xl hover:bg-white/10 flex items-center justify-between transition-colors cursor-pointer" @click="openFolder(null)">

                <span>{{ $t('server_config.folder_root') }}</span>

                <span class="text-[10px] text-slate-500 font-mono">.minecraft</span>
              </button>
              <button class="w-full text-left px-3 py-1.5 rounded-xl hover:bg-white/10 flex items-center justify-between transition-colors cursor-pointer" @click="openFolder('mods')">
                <span>{{ $t('server_config.folder_mods') }}</span>
                <span class="text-[10px] text-slate-500 font-mono">mods/</span>
              </button>
              <button class="w-full text-left px-3 py-1.5 rounded-xl hover:bg-white/10 flex items-center justify-between transition-colors cursor-pointer" @click="openFolder('config')">
                <span>{{ $t('server_config.folder_config') }}</span>
                <span class="text-[10px] text-slate-500 font-mono">config/</span>
              </button>
              <button class="w-full text-left px-3 py-1.5 rounded-xl hover:bg-white/10 flex items-center justify-between transition-colors cursor-pointer" @click="openFolder('saves')">
                <span>{{ $t('server_config.folder_saves') }}</span>
                <span class="text-[10px] text-slate-500 font-mono">saves/</span>
              </button>
              <button class="w-full text-left px-3 py-1.5 rounded-xl hover:bg-white/10 flex items-center justify-between transition-colors cursor-pointer" @click="openFolder('screenshots')">
                <span>{{ $t('server_config.folder_screenshots') }}</span>
                <span class="text-[10px] text-slate-500 font-mono">screenshots/</span>
              </button>
              <button class="w-full text-left px-3 py-1.5 rounded-xl hover:bg-white/10 flex items-center justify-between transition-colors cursor-pointer" @click="openFolder('shaderpacks')">
                <span>{{ $t('server_config.folder_shaders') }}</span>
                <span class="text-[10px] text-slate-500 font-mono">shaderpacks/</span>
              </button>
              <button class="w-full text-left px-3 py-1.5 rounded-xl hover:bg-white/10 flex items-center justify-between transition-colors cursor-pointer" @click="openFolder('resourcepacks')">
                <span>{{ $t('server_config.folder_resourcepacks') }}</span>
                <span class="text-[10px] text-slate-500 font-mono">resourcepacks/</span>
              </button>
              <button class="w-full text-left px-3 py-1.5 rounded-xl hover:bg-white/10 flex items-center justify-between transition-colors cursor-pointer" @click="openFolder('logs')">
                <span>{{ $t('server_config.folder_logs') }}</span>
                <span class="text-[10px] text-slate-500 font-mono">logs/</span>
              </button>
              <div class="h-px bg-white/10 my-1 mx-2"></div>
              <button class="w-full text-left px-3 py-1.5 rounded-xl hover:bg-white/10 flex items-center justify-between text-accent-bright transition-colors cursor-pointer" @click="exportServer">
                <span class="flex items-center gap-1.5">
                  <svg class="w-3.5 h-3.5 text-accent-bright" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />
                  </svg>
                  <span>{{ $t('server_config.export_zip') }}</span>
                </span>
                <span class="text-[10px] text-accent-bright font-mono font-bold">ZIP</span>
              </button>
            </div>
            </transition>

          </div>

          <button
            class="text-slate-400 hover:text-white p-2 rounded-xl transition-colors hover:bg-white/10 shrink-0 cursor-pointer"
            title="Close (Esc)"
            @click="close"
          >

            <svg class="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">

              <line x1="18" y1="6" x2="6" y2="18" />

              <line x1="6" y1="6" x2="18" y2="18" />

            </svg>

          </button>

        </div>

      </div>





      <!-- Segmented Tab Navigation -->

      <div class="relative z-10 flex items-center mb-4 shrink-0">

        <div class="z-segmented-track">

          <button

            type="button"

            class="z-segmented-pill"

            :class="{ 'active': activeTab === 'mods' }"

            @click="switchTab('mods')"

          >

            {{ $t('server_config.tab_mods', { count: mods.length }) }}

          </button>

          <button

            type="button"

            class="z-segmented-pill"

            :class="{ 'active': activeTab === 'shaders' }"

            @click="switchTab('shaders')"

          >

            {{ $t('server_config.tab_shaders', { count: detailedPacks?.shaderpacks?.length || 0 }) }}

          </button>

          <button

            type="button"

            class="z-segmented-pill"

            :class="{ 'active': activeTab === 'resources' || activeTab === 'textures' }"

            @click="switchTab('resources')"

          >

            {{ $t('server_config.tab_resourcepacks', { count: detailedPacks?.resourcepacks?.length || 0 }) }}

          </button>

          <button

            type="button"

            class="z-segmented-pill"

            :class="{ 'active': activeTab === 'export' }"

            @click="switchTab('export')"

          >

            {{ $t('server_config.tab_export') }}

          </button>

        </div>

      </div>



      <!-- Animated Sliding Tab Stage -->

      <div class="relative z-10 flex-1 min-h-0">

        <ZPaneTransition :direction="tabDirection">

        <!-- ================= TAB: MODS ================= -->

        <div v-if="activeTab === 'mods'" key="mods" class="h-full overflow-y-auto pr-1 flex flex-col gap-4">

          <!-- Installed & BOM Mods -->

          <div class="z-well rounded-xl p-4">

            <div class="flex items-center justify-between mb-3">

              <div class="flex items-center gap-2.5">

                <span class="z-section text-white font-bold text-sm">{{ $t('server_config.installed_mods_title') }}</span>

                <span class="text-xs text-slate-500 font-mono">({{ filteredMods.length }})</span>

                <button

                  class="z-btn-ghost text-xs px-2.5 py-1 rounded-lg border border-slate-700 hover:border-slate-600 flex items-center gap-1.5 transition ml-1"

                  :disabled="checkingUpdates || updatingMods"

                  @click="checkModUpdates"

                  title="Check Modrinth for updates to installed mods"

                >

                  <span v-if="checkingUpdates" class="w-2.5 h-2.5 border-2 border-cyan-400 border-t-transparent rounded-full animate-spin"></span>

                  <span v-else class="text-cyan-400">⟳</span>

                  <span>{{ checkingUpdates ? $t('server_config.checking_updates') : $t('server_config.check_updates') }}</span>

                </button>



                <span

                  v-if="availableUpdates.length > 0"

                  class="px-2 py-0.5 rounded-full text-[11px] font-bold bg-amber-500/20 text-amber-300 border border-amber-500/30"

                >

                  {{ availableUpdates.length }} update{{ availableUpdates.length > 1 ? 's' : '' }}

                </span>

                <button

                  v-if="availableUpdates.length > 0"

                  class="z-btn text-xs px-3 py-1 rounded-lg font-bold bg-amber-500/20 hover:bg-amber-500/30 text-amber-200 border border-amber-500/40 shadow-sm flex items-center gap-1.5 transition"

                  :disabled="updatingMods"

                  @click="applyModUpdates(availableUpdates)"

                  title="Update all mods with automatic rollback backup"

                >

                  <span v-if="updatingMods" class="w-2.5 h-2.5 border-2 border-amber-400 border-t-transparent rounded-full animate-spin"></span>

                  <span>{{ updatingMods ? $t('server_config.updating_all') : $t('server_config.update_all') }}</span>

                </button>

              </div>



              <!-- Filter pills -->



              <div class="flex items-center gap-1 bg-slate-900 border border-slate-800/80 rounded-lg p-0.5 text-xs">

                <button

                  class="px-2.5 py-0.5 rounded-md font-semibold transition"

                  :class="modFilter === 'all' ? 'bg-cyan-500/20 text-cyan-300 font-bold' : 'text-slate-400 hover:text-white'"

                  @click="modFilter = 'all'"

                >

                  {{ $t('server_config.filter_all', { count: mods.length }) }}

                </button>

                <button

                  class="px-2.5 py-0.5 rounded-md font-semibold transition"

                  :class="modFilter === 'server' ? 'bg-cyan-500/20 text-cyan-300 font-bold' : 'text-slate-400 hover:text-white'"

                  @click="modFilter = 'server'"

                >

                  {{ $t('server_config.filter_server', { count: bomModsCount }) }}

                </button>

                <button

                  class="px-2.5 py-0.5 rounded-md font-semibold transition"

                  :class="modFilter === 'custom' ? 'bg-cyan-500/20 text-cyan-300 font-bold' : 'text-slate-400 hover:text-white'"

                  @click="modFilter = 'custom'"

                >

                  {{ $t('server_config.filter_custom', { count: customModsCount }) }}

                </button>

              </div>

            </div>



            <!-- Loading State -->

            <div v-if="loadingMods" class="py-12 flex flex-col items-center justify-center text-slate-400 gap-2">

              <span class="inline-block w-6 h-6 border-2 border-accent border-t-transparent rounded-full animate-spin"></span>

              <span class="text-xs">{{ $t('server_config.inspecting_mods') }}</span>

            </div>



            <!-- Empty List -->

            <div v-else-if="filteredMods.length === 0" class="py-8 text-center text-slate-500 text-xs">

              {{ $t('server_config.no_mods_category') }}

            </div>



            <!-- Mods List -->

            <div v-else class="max-h-[260px] overflow-y-auto flex flex-col gap-1.5 pr-1 mb-3">

              <div

                v-for="mod in filteredMods"

                :key="mod.filename"

                class="flex items-center gap-3 p-2.5 rounded-xl border text-xs transition"

                :class="[

                  mod.isCustom

                    ? 'bg-accent/10 border-accent/35 hover:border-accent/60'

                    : 'bg-white/[0.04] border-white/10 hover:bg-white/[0.07] hover:border-accent/35',

                  { 'opacity-55': !mod.enabled }

                ]"

              >

                <!-- Mod Icon -->

                <div class="w-8 h-8 rounded-lg bg-well/70 border border-white/12 flex items-center justify-center shrink-0 overflow-hidden shadow-inner">

                  <img

                    v-if="mod.iconUrl"

                    :src="mod.iconUrl"

                    class="w-full h-full object-cover"

                    loading="lazy"

                  />

                  <svg v-else class="w-4 h-4 text-cyan-400/60" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">

                    <polygon points="12 2 2 7 12 12 22 7 12 2" />

                    <polyline points="2 17 12 22 22 17" />

                    <polyline points="2 12 12 17 22 12" />

                  </svg>

                </div>



                <!-- Mod Details -->

                <div class="flex-1 min-w-0">

                  <div class="flex items-center gap-1.5 truncate">

                    <span class="truncate text-white font-medium">{{ mod.name || mod.filename }}</span>

                    <span

                      v-if="mod.version"

                      class="bg-slate-950 text-slate-400 border border-slate-800 text-[10px] px-1.5 py-0.2 rounded font-mono shrink-0"

                    >

                      {{ mod.version }}

                    </span>

                  </div>

                  <div class="flex items-center gap-2 mt-0.5 text-[10px] text-slate-500">

                    <span v-if="mod.author" class="truncate">{{ $t('server_config.by_author', { author: mod.author }) }}</span>

                    <span v-if="mod.author">•</span>

                    <span class="font-mono">{{ fmtBytes(mod.sizeBytes) }}</span>

                  </div>

                </div>



                <!-- Origin & Sync Status Badges -->

                <div class="flex items-center gap-1.5 shrink-0">

                  <span

                    v-if="mod.isBom"

                    class="px-2 py-0.5 rounded text-[9px] font-bold uppercase tracking-wider bg-slate-800/90 text-slate-300 border border-slate-700"

                    :title="$t('server_config.badge_server_title')"

                  >

                    {{ $t('server_config.badge_server') }}

                  </span>

                  <span

                    v-if="mod.isCustom"

                    class="px-2 py-0.5 rounded text-[9px] font-bold uppercase tracking-wider bg-cyan-500/20 text-cyan-200 border border-cyan-400/40 shadow-sm"

                    :title="$t('server_config.badge_custom_title')"

                  >

                    {{ $t('server_config.badge_custom') }}

                  </span>

                  <span

                    v-if="!mod.isDownloaded"

                    class="px-2 py-0.5 rounded text-[9px] font-bold uppercase tracking-wider bg-amber-500/15 text-amber-300 border border-amber-500/30"

                    :title="$t('server_config.badge_pending_title')"

                  >

                    {{ $t('server_config.badge_pending') }}

                  </span>

                  <span

                    v-if="!mod.enabled"

                    class="px-2 py-0.5 rounded text-[9px] font-bold uppercase tracking-wider bg-rose-500/15 text-rose-300 border border-rose-500/30"

                    title="Mod is disabled"

                  >

                    {{ $t('server_config.badge_disabled') }}

                  </span>

                </div>



                <!-- Controls -->

                <div class="flex items-center gap-2 shrink-0">

                  <!-- Custom Mod Update Button -->

                  <button

                    v-if="mod.isCustom && modUpdateMap[mod.filename]"

                    class="text-[11px] px-2 py-0.5 rounded-md font-semibold bg-amber-500/20 text-amber-300 border border-amber-500/40 hover:bg-amber-500/30 transition flex items-center gap-1 shrink-0"

                    title="Update to latest compatible version"

                    :disabled="updatingMods"

                    @click="applyModUpdates([modUpdateMap[mod.filename]])"

                  >

                    <span>Update → {{ modUpdateMap[mod.filename].latestVersionNumber }}</span>

                  </button>



                  <!-- Server-Synced Mod (Locked to prevent connection and registry mismatch errors) -->
                  <div
                    v-if="mod.isBom || !mod.isCustom"
                    class="flex items-center gap-1.5 px-2.5 py-1 rounded-lg bg-cyan-950/60 border border-cyan-500/30 text-[10px] font-mono font-bold text-cyan-300 shadow-[0_0_8px_rgba(6,182,212,0.15)] shrink-0 select-none"
                    title="Required by server. Cannot be disabled to prevent multiplayer connection errors."
                  >
                    <svg class="w-3 h-3 text-cyan-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                      <rect x="3" y="11" width="18" height="11" rx="2" ry="2" />
                      <path d="M7 11V7a5 5 0 0 1 10 0v4" />
                    </svg>
                    <span>Synced</span>
                  </div>

                  <!-- Player Custom Mod Toggle (Only for player-added custom client mods) -->
                  <button
                    v-else
                    type="button"
                    class="z-toggle shrink-0"
                    :class="{ 'z-toggle-on': mod.enabled }"
                    :title="mod.enabled ? 'Deactivate custom mod' : 'Activate custom mod'"
                    @click="toggleModEnabled(mod)"
                  >
                    <span class="z-toggle-thumb"></span>
                  </button>



                  <!-- Delete Custom Mod (Only for player-added custom mods) -->

                  <button

                    v-if="mod.isCustom"

                    class="text-red-400 hover:text-red-300 text-xs px-2 py-0.5 hover:bg-red-500/10 rounded-lg transition-colors font-medium flex items-center gap-1 shrink-0"

                    title="Delete Custom Mod"

                    @click="deleteMod(mod.filename)"

                  >

                    <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">

                      <path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />

                    </svg>

                    <span>{{ $t('server_config.delete_btn') }}</span>

                  </button>

                </div>

              </div>

            </div>



            <!-- Custom Upload / Drop Zone -->

            <div

              class="zircon-drop-zone p-4 text-center text-xs text-slate-400 cursor-pointer rounded-xl border border-white/15 hover:border-cyan-500/50 transition"

              @dragover.prevent

              @drop.prevent="onModDrop"

            >

              {{ $t('server_config.drop_jar_mods') }} <code class="text-cyan-300 font-mono">.jar</code>

              <button class="text-cyan-400 underline font-semibold hover:text-cyan-300 ml-1" @click="browseMods">{{ $t('server_config.browse_files') }}</button>)

            </div>

          </div>



          <!-- Mod Discovery (Modrinth & CurseForge) -->

          <div class="z-well rounded-xl p-4">

            <div class="flex items-center justify-between gap-2 mb-3">

              <div class="z-section text-white font-bold text-sm">{{ $t('server_config.search_install_mods') }}</div>

              <!-- Provider toggle pills -->

              <div class="flex items-center gap-1 bg-slate-900 border border-slate-800 rounded-xl p-0.5">

                <button

                  class="flex items-center gap-1.5 px-3 py-1 rounded-lg text-xs font-bold transition-all"

                  :class="modProvider === 'modrinth' ? 'bg-[#1bd96a]/20 text-[#46d66d] border border-[#1bd96a]/40 shadow-sm' : 'text-slate-400 hover:text-white'"

                  @click="setModProvider('modrinth')"

                >

                  <img src="../assets/modrinth.svg" class="w-3.5 h-3.5" />

                  Modrinth

                </button>

                <button

                  class="flex items-center gap-1.5 px-3 py-1 rounded-lg text-xs font-bold transition-all"

                  :class="modProvider === 'curseforge' ? 'bg-[#f16436]/20 text-[#f16436] border border-[#f16436]/40 shadow-sm' : 'text-slate-400 hover:text-white'"

                  @click="setModProvider('curseforge')"

                >

                  <img src="../assets/curseforge.svg" class="w-3.5 h-3.5" />

                  CurseForge

                </button>

              </div>

            </div>



            <!-- Search input bar -->

            <div class="flex gap-2">

              <input

                v-model="modSearchQuery"

                class="z-input flex-1 text-xs"

                :placeholder="$t('server_config.search_placeholder_mod', { provider: modProvider === 'curseforge' ? 'CurseForge' : 'Modrinth' })"

                @keydown.enter="searchMods"

              />

              <button

                class="z-btn-ghost px-4 text-xs font-bold shrink-0"

                :disabled="modSearchBusy"

                @click="searchMods"

              >

                {{ $t('server_config.search_btn') }}

              </button>

            </div>



            <div class="flex items-center gap-4 mt-2 text-xs text-slate-400 flex-wrap">

              <label class="flex items-center gap-1.5 cursor-pointer select-none">

                <input type="checkbox" v-model="modSearchAllVersions" class="zircon-check" @change="searchMods" />

                <span>{{ $t('server_config.show_all_versions') }}</span>

              </label>

              <label class="flex items-center gap-1.5 cursor-pointer select-none">

                <input type="checkbox" v-model="modSearchAllLoaders" class="zircon-check" @change="searchMods" />

                <span>Show All Mod Loaders <span class="text-slate-500 font-mono text-[10px]">--Advanced</span></span>

              </label>

              <span v-if="modSearchBusy" class="text-cyan-400 font-mono flex items-center gap-1.5 ml-auto">

                <span class="inline-block w-2.5 h-2.5 border-2 border-accent border-t-transparent rounded-full animate-spin"></span>

                {{ $t('server_config.searching') }}

              </span>

            </div>



            <!-- Search results list -->

            <div v-if="modResults.length" class="mt-3 flex flex-col gap-2 max-h-[280px] overflow-y-auto pr-1">

              <div

                v-for="hit in modResults"

                :key="hit.projectId || hit.id"

                class="bg-white/[0.04] border border-white/10 rounded-xl p-3 flex flex-col gap-2 transition hover:bg-white/[0.07] hover:border-accent/35"

              >

                <div class="flex items-start gap-3">

                  <img

                    v-if="hit.iconUrl"

                    :src="hit.iconUrl"

                    class="w-10 h-10 rounded-lg shrink-0 mt-0.5 object-cover bg-slate-950"

                    loading="lazy"

                  />

                  <div class="flex-1 min-w-0">

                    <div class="flex items-center justify-between gap-2">

                      <div class="text-xs font-bold text-white truncate">{{ hit.title || hit.name }}</div>

                      <button

                        v-if="hit.origin === 'curseforge' || modProvider === 'curseforge'"

                        class="text-xs px-3 py-1.5 rounded-lg font-bold shrink-0 flex items-center gap-1.5 transition disabled:opacity-50 disabled:cursor-not-allowed bg-[#F16436]/20 text-orange-200 border border-[#F16436]/40 hover:bg-[#F16436]/30 shadow-sm"

                        @click="openExternalLink(hit.projectUrl || hit.websiteUrl)"

                      >

                        Get on CurseForge

                      </button>

                      <button

                        v-else

                        class="text-xs px-3 py-1.5 rounded-lg font-bold shrink-0 flex items-center gap-1.5 transition disabled:opacity-50 disabled:cursor-not-allowed bg-[#46d66d]/20 text-green-200 border border-[#46d66d]/40 hover:bg-[#46d66d]/30 shadow-sm"

                        :disabled="installingId === (hit.projectId || hit.id) || hit.versionsLoading"

                        @click="installMod(hit)"

                      >

                        <svg

                          v-if="installingId === (hit.projectId || hit.id)"

                          class="animate-spin h-3.5 w-3.5 text-[#46d66d]"

                          xmlns="http://www.w3.org/2000/svg"

                          fill="none"

                          viewBox="0 0 24 24"

                        >

                          <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>

                          <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>

                        </svg>

                        <span>{{ installingId === (hit.projectId || hit.id) ? 'Installing…' : 'Install' }}</span>

                      </button>

                    </div>

                    <div v-if="hit.description || hit.summary" class="text-[11px] text-slate-300 line-clamp-2 my-1">

                      {{ hit.description || hit.summary }}

                    </div>

                    <!-- Track 4: Mod Loader Badges -->

                    <div v-if="hit.loaders && hit.loaders.length > 0" class="flex items-center gap-1.5 flex-wrap my-1.5">

                      <span

                        v-for="ldr in hit.loaders"

                        :key="ldr"

                        :title="getLoaderTitle(ldr)"

                        class="inline-flex items-center justify-center p-1 rounded-md border transition shadow-xs"

                        :class="getLoaderBadgeClass(ldr)"

                      >

                        <img

                          v-if="getLoaderIcon(ldr)"

                          :src="getLoaderIcon(ldr)"

                          :alt="ldr"

                          class="w-3.5 h-3.5 object-contain"

                        />

                        <span v-else class="text-[9px] uppercase tracking-wider font-extrabold px-1">{{ ldr }}</span>

                      </span>

                    </div>

                    <div class="flex items-center gap-3 text-[10px] text-slate-400 font-mono">

                      <span v-if="hit.author">by {{ hit.author }}</span>

                      <span v-if="hit.downloads">⬇ {{ fmtCount(hit.downloads) }}</span>

                      <a

                        v-if="hit.projectUrl || hit.websiteUrl"

                        :href="hit.projectUrl || hit.websiteUrl"

                        target="_blank"

                        rel="noopener noreferrer"

                        class="font-medium hover:underline inline-flex items-center gap-0.5"

                        :class="(hit.origin === 'curseforge' || modProvider === 'curseforge') ? 'text-[#F16436]' : 'text-[#46d66d]'"

                        @click.prevent="openExternalLink(hit.projectUrl || hit.websiteUrl)"

                      >

                        View on {{ (hit.origin === 'curseforge' || modProvider === 'curseforge') ? 'CurseForge' : 'Modrinth' }} ↗

                      </a>

                    </div>

                  </div>

                </div>



                <!-- Version selector -->

                <div v-if="hit.versionOptions && hit.versionOptions.length > 0" class="flex items-center gap-2 pt-2 border-t border-slate-800/60">

                  <span class="text-[10px] text-slate-400 shrink-0 font-medium">Version:</span>

                  <select

                    v-model="hit.selectedVersionId"

                    class="bg-slate-950 border border-slate-800 text-slate-200 text-[11px] rounded-lg px-2 py-1 flex-1 min-w-0 font-mono focus:border-cyan-400 outline-none"

                  >

                    <option v-for="ver in getFilteredVersionOptions(hit)" :key="ver.id" :value="ver.id">

                      {{ ver.name || ver.versionNumber }} ({{ ver.fileName || ver.id }})

                    </option>

                  </select>

                </div>

              </div>

            </div>



            <div v-else-if="modSearchDone" class="mt-4 text-center text-slate-500 text-xs py-4">

              No mods found for query on {{ modProvider === 'curseforge' ? 'CurseForge' : 'Modrinth' }}.

            </div>

          </div>

        </div>



        <!-- ================= TAB: SHADERS ================= -->

        <div v-else-if="activeTab === 'shaders'" key="shaders" class="h-full overflow-y-auto pr-1 flex flex-col gap-4">

          <div class="z-well rounded-xl p-4 flex flex-col gap-4">

            <div class="flex items-center justify-between">

              <div>

                <div class="z-section text-white font-bold text-sm">{{ $t('server_config.shaders_title') }}</div>

                <div class="text-xs text-slate-400 mt-0.5">{{ $t('server_config.shaders_subtitle') }}</div>

              </div>

              <div v-if="packs.activeShaderpack" class="text-xs text-cyan-300 font-mono font-bold flex items-center gap-1.5">

                <span class="w-1.5 h-1.5 rounded-full bg-cyan-400 animate-pulse"></span>

                {{ $t('server_config.shaders_active', { name: packs.activeShaderpack }) }}

              </div>

            </div>



            <!-- Shaderpack Selector Cards -->

            <div class="grid grid-cols-2 gap-2">

              <div

                class="p-3 rounded-xl border cursor-pointer transition flex items-center justify-between"

                :class="!activeShaderpack ? 'border-cyan-400 bg-cyan-500/10 text-cyan-300' : 'border-slate-800 bg-slate-900/60 text-slate-400 hover:border-slate-700'"

                @click="setShaderpack('')"

              >

                <div class="text-xs font-bold">{{ $t('server_config.shaders_disabled') }}</div>

                <span v-if="!activeShaderpack" class="text-cyan-400 font-bold text-xs">✓</span>

              </div>



              <div

                v-for="sp in (detailedPacks.shaderpacks || [])"

                :key="sp.filename"

                class="p-3 rounded-xl border cursor-pointer transition flex items-center justify-between gap-2"

                :class="activeShaderpack === sp.filename ? 'border-cyan-400 bg-cyan-500/10 text-white' : 'border-slate-800 bg-slate-900/60 text-slate-300 hover:border-slate-700'"

                @click="setShaderpack(sp.filename)"

              >

                <div class="min-w-0">

                  <div class="text-xs font-bold truncate">{{ sp.title || sp.filename }}</div>

                  <div v-if="sp.author" class="text-[10px] text-slate-500 truncate">{{ $t('server_config.by_author', { author: sp.author }) }}</div>

                </div>

                <div class="flex items-center gap-2 shrink-0">

                  <span v-if="activeShaderpack === sp.filename" class="text-cyan-400 font-bold text-xs">✓</span>

                  <button

                    class="text-red-400 hover:text-red-300 text-xs px-2 py-0.5 hover:bg-red-500/10 rounded-lg transition-colors font-medium flex items-center gap-1 shrink-0"

                    :title="$t('server_config.delete_shaderpack_tooltip')"

                    @click.stop="deletePack('shader', sp.filename)"

                  >

                    <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">

                      <path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />

                    </svg>

                    <span>{{ $t('server_config.delete_btn') }}</span>

                  </button>

                </div>

              </div>

            </div>



            <!-- Custom Drop Zone -->

            <div

              class="zircon-drop-zone p-4 text-center text-xs text-slate-400 cursor-pointer rounded-xl border border-white/15 hover:border-cyan-500/50 transition"

              @dragover.prevent

              @drop.prevent="onShaderDrop"

            >

              {{ $t('server_config.drop_shaders') }}

              <button class="text-cyan-400 underline font-semibold hover:text-cyan-300" @click="browseShaders">{{ $t('server_config.browse_files') }}</button>

            </div>

          </div>

          <!-- Shader Search / Browser Section -->
          <div class="z-well rounded-xl p-4 flex flex-col gap-3">
            <div class="flex items-center justify-between">
              <div>
                <div class="z-section text-white font-bold text-sm">{{ $t('server_config.search_shaders_title') }}</div>
                <div class="text-xs text-slate-400 mt-0.5">
                  {{ $t('server_config.search_shaders_subtitle') }}
                </div>
              </div>

              <!-- Provider selector toggle -->
              <div class="flex items-center bg-slate-900 border border-slate-800 rounded-xl p-1 gap-1">
                <button
                  type="button"
                  class="flex items-center gap-1.5 px-3 py-1 rounded-lg text-xs font-bold transition-all"
                  :class="shaderProvider === 'modrinth' ? 'bg-[#46d66d]/20 text-[#46d66d] border border-[#46d66d]/40 shadow-sm' : 'text-slate-400 hover:text-white'"
                  @click="setShaderProvider('modrinth')"
                >
                  <img src="../assets/modrinth.svg" class="w-3.5 h-3.5" />
                  Modrinth
                </button>
                <button
                  type="button"
                  class="flex items-center gap-1.5 px-3 py-1 rounded-lg text-xs font-bold transition-all"
                  :class="shaderProvider === 'curseforge' ? 'bg-[#f16436]/20 text-[#f16436] border border-[#f16436]/40 shadow-sm' : 'text-slate-400 hover:text-white'"
                  @click="setShaderProvider('curseforge')"
                >
                  <img src="../assets/curseforge.svg" class="w-3.5 h-3.5" />
                  CurseForge
                </button>
              </div>
            </div>

            <!-- Search input bar -->
            <div class="flex gap-2">
              <input
                v-model="shaderSearchQuery"
                class="z-input flex-1 text-xs"
                :placeholder="$t('server_config.search_shaders_placeholder', { provider: shaderProvider === 'curseforge' ? 'CurseForge' : 'Modrinth' })"
                @keydown.enter="searchShaders"
              />
              <button
                type="button"
                class="z-btn-ghost px-4 text-xs font-bold shrink-0"
                :disabled="shaderSearchBusy"
                @click="searchShaders"
              >
                {{ $t('server_config.search_btn') }}
              </button>
            </div>

            <div class="flex items-center gap-4 mt-2 text-xs text-slate-400 flex-wrap">
              <label class="flex items-center gap-1.5 cursor-pointer select-none">
                <input type="checkbox" v-model="shaderSearchAllVersions" class="zircon-check" @change="searchShaders" />
                <span>{{ $t('server_config.show_all_versions') }}</span>
              </label>

              <span v-if="shaderSearchBusy" class="text-cyan-400 font-mono flex items-center gap-1.5 ml-auto">
                <span class="inline-block w-2.5 h-2.5 border-2 border-accent border-t-transparent rounded-full animate-spin"></span>
                {{ $t('server_config.searching') }}
              </span>
            </div>

            <!-- Search results list -->
            <div v-if="shaderResults.length" class="mt-3 flex flex-col gap-2 max-h-[280px] overflow-y-auto pr-1">
              <div
                v-for="hit in shaderResults"
                :key="hit.projectId || hit.id"
                class="bg-white/[0.04] border border-white/10 rounded-xl p-3 flex flex-col gap-2 transition hover:bg-white/[0.07] hover:border-accent/35"
              >
                <div class="flex items-start gap-3">
                  <img
                    v-if="hit.iconUrl"
                    :src="hit.iconUrl"
                    class="w-10 h-10 rounded-lg shrink-0 mt-0.5 object-cover bg-slate-950"
                    loading="lazy"
                  />
                  <div class="flex-1 min-w-0">
                    <div class="flex items-center justify-between gap-2">
                      <div class="text-xs font-bold text-white truncate">{{ hit.title || hit.name }}</div>
                      <button
                        v-if="hit.origin === 'curseforge' || shaderProvider === 'curseforge'"
                        type="button"
                        class="text-xs px-3 py-1.5 rounded-lg font-bold shrink-0 flex items-center gap-1.5 transition disabled:opacity-50 disabled:cursor-not-allowed bg-[#F16436]/20 text-orange-200 border border-[#F16436]/40 hover:bg-[#F16436]/30 shadow-sm"
                        @click="openExternalLink(hit.projectUrl || hit.websiteUrl)"
                      >
                        Get on CurseForge
                      </button>
                      <button
                        v-else
                        type="button"
                        class="text-xs px-3 py-1.5 rounded-lg font-bold shrink-0 flex items-center gap-1.5 transition disabled:opacity-50 disabled:cursor-not-allowed bg-[#46d66d]/20 text-green-200 border border-[#46d66d]/40 hover:bg-[#46d66d]/30 shadow-sm"
                        :disabled="installingId === (hit.projectId || hit.id) || hit.versionsLoading"
                        @click="installPackItem(hit, 'shader')"
                      >
                        <svg
                          v-if="installingId === (hit.projectId || hit.id)"
                          class="animate-spin h-3.5 w-3.5 text-[#46d66d]"
                          xmlns="http://www.w3.org/2000/svg"
                          fill="none"
                          viewBox="0 0 24 24"
                        >
                          <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
                          <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
                        </svg>
                        <span>{{ installingId === (hit.projectId || hit.id) ? 'Installing…' : 'Install' }}</span>
                      </button>
                    </div>
                    <div v-if="hit.description || hit.summary" class="text-[11px] text-slate-300 line-clamp-2 my-1">
                      {{ hit.description || hit.summary }}
                    </div>
                    <div class="flex items-center gap-3 text-[10px] text-slate-400 font-mono">
                      <span v-if="hit.author">by {{ hit.author }}</span>
                      <span v-if="hit.downloads">⬇ {{ fmtCount(hit.downloads) }}</span>
                      <a
                        v-if="hit.projectUrl || hit.websiteUrl"
                        :href="hit.projectUrl || hit.websiteUrl"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="font-medium hover:underline inline-flex items-center gap-0.5"
                        :class="(hit.origin === 'curseforge' || shaderProvider === 'curseforge') ? 'text-[#F16436]' : 'text-[#46d66d]'"
                        @click.prevent="openExternalLink(hit.projectUrl || hit.websiteUrl)"
                      >
                        View on {{ (hit.origin === 'curseforge' || shaderProvider === 'curseforge') ? 'CurseForge' : 'Modrinth' }} ↗
                      </a>
                    </div>
                  </div>
                </div>

                <!-- Version selector -->
                <div v-if="hit.versionOptions && hit.versionOptions.length > 0" class="flex items-center gap-2 pt-2 border-t border-slate-800/60">
                  <span class="text-[10px] text-slate-400 shrink-0 font-medium">Version:</span>
                  <select
                    v-model="hit.selectedVersionId"
                    class="bg-slate-950 border border-slate-800 text-slate-200 text-[11px] rounded-lg px-2 py-1 flex-1 min-w-0 font-mono focus:border-cyan-400 outline-none"
                  >
                    <option v-for="ver in getFilteredVersionOptions(hit)" :key="ver.id" :value="ver.id">
                      {{ ver.name || ver.versionNumber }} ({{ ver.fileName || ver.id }})
                    </option>
                  </select>
                </div>
              </div>
            </div>

            <div v-else-if="shaderSearchDone" class="mt-4 text-center text-slate-500 text-xs py-4">
              No shaders found for query on {{ shaderProvider === 'curseforge' ? 'CurseForge' : 'Modrinth' }}.
            </div>
          </div>

        </div>



        <!-- ================= TAB: RESOURCE PACKS ================= -->

        <div v-else-if="activeTab === 'resources' || activeTab === 'textures'" key="resources" class="h-full overflow-y-auto pr-1 flex flex-col gap-4">

          <div class="z-well rounded-xl p-4 flex flex-col gap-4">

            <div class="flex items-center justify-between">

              <div>

                <div class="z-section text-white font-bold text-sm">{{ $t('server_config.resource_packs_title') }}</div>

                <div class="text-xs text-slate-400 mt-0.5">{{ $t('server_config.resource_packs_desc') }}</div>

              </div>

            </div>



            <!-- Server Resource Packs Offered Banner (if any) -->

            <div

              v-if="serverAdvertisedPacks.length > 0"

              class="p-3.5 rounded-xl bg-cyan-950/30 border border-cyan-500/30 flex items-center justify-between gap-3 shadow-[0_0_15px_rgba(6,182,212,0.06)]"

            >

              <div class="flex items-center gap-3">

                <div class="w-8 h-8 rounded-lg bg-cyan-500/20 text-cyan-400 flex items-center justify-center text-sm font-bold shrink-0">

                  <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">

                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />

                  </svg>

                </div>

                <div>

                  <div class="text-xs font-bold text-cyan-200">{{ $t('server_config.server_packs_offered', { count: serverAdvertisedPacks.length }) }}</div>

                  <div class="text-[10px] text-slate-400">{{ $t('server_config.server_packs_offered_desc') }}</div>

                </div>

              </div>

              <button

                type="button"

                class="z-btn-primary text-xs px-3.5 py-1.5 rounded-lg font-bold flex items-center gap-1.5 shrink-0"

                @click="openServerPacksModal"

              >

                <span>{{ $t('server_config.review_accept_decline') }}</span>

              </button>

            </div>



            <!-- Active Resource Packs Stack -->

            <div class="mb-4">

              <div class="flex items-center justify-between mb-2">

                <div>

                  <div class="text-xs font-bold text-white">{{ $t('server_config.active_resource_packs', { count: activeResourcepacksList.length }) }}</div>

                  <div class="text-[10px] text-slate-400">{{ $t('server_config.active_packs_order_desc') }}</div>

                </div>

                <span class="text-[9px] text-cyan-400 font-mono bg-cyan-950/40 border border-cyan-800/60 px-2 py-0.5 rounded-full">

                  {{ $t('server_config.priority_stack') }}

                </span>

              </div>



              <div v-if="activeResourcepacksList.length">

                <TransitionGroup

                  name="stack-flip"

                  tag="div"

                  class="flex flex-col gap-1.5 max-h-[240px] overflow-y-auto pr-1"

                >

                  <div

                    v-for="(rp, index) in activeResourcepacksList"

                    :key="rp.filename"

                    draggable="true"

                    @dragstart="onRpDragStart(index, $event)"

                    @dragover.prevent="onRpDragOver(index, $event)"

                    @drop.prevent="onRpDrop(index, $event)"

                    @dragend="onRpDragEnd"

                    class="flex items-center gap-2.5 p-2.5 rounded-xl bg-slate-900/80 border border-cyan-500/30 shadow-sm transition hover:border-cyan-500/60 cursor-grab active:cursor-grabbing"

                    :class="{ 'border-t-2 border-t-cyan-400 bg-cyan-950/30 shadow-[0_0_12px_rgba(6,182,212,0.15)]': rpDropTargetIndex === index }"

                  >

                    <!-- Drag Handle -->

                    <div

                      class="text-slate-500 hover:text-cyan-400 cursor-grab px-0.5 select-none font-mono text-xs"

                      :title="$t('server_config.active_packs_order_desc')"

                    >

                      ⠿

                    </div>



                    <div class="px-2 py-0.5 rounded-md font-mono font-bold text-[10px] bg-cyan-500/20 text-cyan-300 border border-cyan-500/40 shrink-0">

                      #{{ index + 1 }} {{ index === 0 ? $t('server_config.priority_top') : '' }}

                    </div>



                    <div class="w-8 h-8 rounded-lg bg-well/70 border border-white/12 flex items-center justify-center shrink-0 overflow-hidden shadow-inner">

                      <img v-if="rp.iconDataUrl" :src="rp.iconDataUrl" class="w-full h-full object-cover" />

                      <svg v-else class="w-4 h-4 text-cyan-400/60" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">

                        <rect x="3" y="3" width="18" height="18" rx="2" ry="2" />

                        <line x1="3" y1="9" x2="21" y2="9" />

                        <line x1="9" y1="21" x2="9" y2="9" />

                      </svg>

                    </div>



                    <div class="flex-1 min-w-0">

                      <div class="flex items-center gap-1.5">

                        <span class="text-xs font-bold text-white truncate">{{ rp.title || rp.filename }}</span>

                        <span v-if="rp.serverEnforced" class="px-1.5 py-0.5 rounded text-[9px] font-bold bg-amber-500/20 text-amber-300 border border-amber-500/40 shrink-0 flex items-center gap-1">

                          <svg class="w-2.5 h-2.5 text-amber-400 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">

                            <rect width="18" height="11" x="3" y="11" rx="2" ry="2" />

                            <path d="M7 11V7a5 5 0 0 1 10 0v4" />

                          </svg>

                          {{ $t('server_config.server_enforced') }}

                        </span>

                      </div>

                      <div v-if="rp.description" class="text-[10px] text-slate-400 line-clamp-1">{{ rp.description }}</div>

                    </div>



                    <div class="flex items-center gap-1 shrink-0">

                      <button

                        class="z-btn-ghost text-xs w-6 h-6 p-0 flex items-center justify-center rounded border border-slate-700 hover:border-cyan-400 hover:text-cyan-300 disabled:opacity-25 disabled:pointer-events-none"

                        :disabled="index === 0"

                        :title="$t('server_config.move_up_tooltip')"

                        @click.stop="moveResourcepack(index, -1)"

                      >

                        ▲

                      </button>

                      <button

                        class="z-btn-ghost text-xs w-6 h-6 p-0 flex items-center justify-center rounded border border-slate-700 hover:border-cyan-400 hover:text-cyan-300 disabled:opacity-25 disabled:pointer-events-none"

                        :disabled="index === activeResourcepacksList.length - 1"

                        :title="$t('server_config.move_down_tooltip')"

                        @click.stop="moveResourcepack(index, 1)"

                      >

                        ▼

                      </button>

                      <button

                        class="text-slate-400 hover:text-amber-300 text-xs px-2 py-0.5 hover:bg-amber-500/10 rounded transition font-medium ml-1"

                        :title="$t('server_config.deactivate_pack_tooltip')"

                        @click.stop="disableResourcepack(rp.filename)"

                      >

                        ✕

                      </button>

                    </div>

                  </div>

                </TransitionGroup>

              </div>

              <div v-else class="text-xs text-slate-500 italic py-2">{{ $t('server_config.no_active_packs') }}</div>

            </div>



            <!-- Available / Inactive Packs -->

            <div>

              <div class="text-xs font-bold text-white mb-2">{{ $t('server_config.available_packs', { count: inactiveResourcepacksList.length }) }}</div>

              <div v-if="inactiveResourcepacksList.length" class="flex flex-col gap-1.5 max-h-[200px] overflow-y-auto pr-1">

                <div

                  v-for="rp in inactiveResourcepacksList"

                  :key="rp.filename"

                  class="flex items-center gap-2.5 p-2.5 rounded-xl bg-slate-900/40 border border-slate-800/80 transition hover:border-slate-700 opacity-80 hover:opacity-100"

                >

                  <div class="flex-1 min-w-0">

                    <div class="text-xs font-medium text-slate-300 truncate">{{ rp.title || rp.filename }}</div>

                    <div v-if="rp.description" class="text-[10px] text-slate-500 line-clamp-1">{{ rp.description }}</div>

                  </div>



                  <div class="flex items-center gap-2 shrink-0">

                    <button

                      class="z-btn text-xs px-2.5 py-1 rounded-lg font-bold bg-cyan-500/20 hover:bg-cyan-500/30 text-cyan-300 border border-cyan-500/40 transition flex items-center gap-1"

                      :title="$t('server_config.add_active_tooltip')"

                      @click="enableResourcepack(rp.filename)"

                    >

                      <span>{{ $t('server_config.enable_pack') }}</span>

                    </button>

                    <button

                      class="text-red-400 hover:text-red-300 text-xs px-2 py-0.5 hover:bg-red-500/10 rounded-lg transition-colors font-medium flex items-center gap-1"

                      :title="$t('server_config.delete_rp_tooltip')"

                      @click="deletePack('resource', rp.filename)"

                    >

                      <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">

                        <path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />

                      </svg>

                      <span>{{ $t('server_config.delete_btn') }}</span>

                    </button>

                  </div>

                </div>

              </div>

              <div v-else class="text-xs text-slate-500 italic py-1">{{ $t('server_config.all_packs_active') }}</div>

            </div>



            <div v-if="!detailedPacks?.resourcepacks || !detailedPacks.resourcepacks.length" class="py-6 text-center text-slate-500 text-xs">

              {{ $t('server_config.no_packs_installed') }}

            </div>



            <!-- Custom Drop Zone -->

            <div

              class="zircon-drop-zone p-4 text-center text-xs text-slate-400 cursor-pointer rounded-xl border border-white/15 hover:border-cyan-500/50 transition"

              @dragover.prevent

              @drop.prevent="onResourceDrop"

            >

              {{ $t('server_config.drop_resourcepacks') }}

              <button class="text-cyan-400 underline font-semibold hover:text-cyan-300" @click="browseResources">{{ $t('server_config.browse_files') }}</button>

            </div>

          </div>

          <!-- Resource Pack Search / Browser Section -->
          <div class="z-well rounded-xl p-4 flex flex-col gap-3">
            <div class="flex items-center justify-between">
              <div>
                <div class="z-section text-white font-bold text-sm">{{ $t('server_config.search_rp_title') }}</div>
                <div class="text-xs text-slate-400 mt-0.5">
                  {{ $t('server_config.search_rp_subtitle') }}
                </div>
              </div>

              <!-- Provider selector toggle -->
              <div class="flex items-center bg-slate-900 border border-slate-800 rounded-xl p-1 gap-1">
                <button
                  type="button"
                  class="flex items-center gap-1.5 px-3 py-1 rounded-lg text-xs font-bold transition-all"
                  :class="resourceProvider === 'modrinth' ? 'bg-[#46d66d]/20 text-[#46d66d] border border-[#46d66d]/40 shadow-sm' : 'text-slate-400 hover:text-white'"
                  @click="setResourceProvider('modrinth')"
                >
                  <img src="../assets/modrinth.svg" class="w-3.5 h-3.5" />
                  Modrinth
                </button>
                <button
                  type="button"
                  class="flex items-center gap-1.5 px-3 py-1 rounded-lg text-xs font-bold transition-all"
                  :class="resourceProvider === 'curseforge' ? 'bg-[#f16436]/20 text-[#f16436] border border-[#f16436]/40 shadow-sm' : 'text-slate-400 hover:text-white'"
                  @click="setResourceProvider('curseforge')"
                >
                  <img src="../assets/curseforge.svg" class="w-3.5 h-3.5" />
                  CurseForge
                </button>
              </div>
            </div>

            <!-- Search input bar -->
            <div class="flex gap-2">
              <input
                v-model="resourceSearchQuery"
                class="z-input flex-1 text-xs"
                :placeholder="$t('server_config.search_rp_placeholder', { provider: resourceProvider === 'curseforge' ? 'CurseForge' : 'Modrinth' })"
                @keydown.enter="searchResources"
              />
              <button
                type="button"
                class="z-btn-ghost px-4 text-xs font-bold shrink-0"
                :disabled="resourceSearchBusy"
                @click="searchResources"
              >
                {{ $t('server_config.search_btn') }}
              </button>
            </div>

            <div class="flex items-center gap-4 mt-2 text-xs text-slate-400 flex-wrap">
              <label class="flex items-center gap-1.5 cursor-pointer select-none">
                <input type="checkbox" v-model="resourceSearchAllVersions" class="zircon-check" @change="searchResources" />
                <span>{{ $t('server_config.show_all_versions') }}</span>
              </label>

              <span v-if="resourceSearchBusy" class="text-cyan-400 font-mono flex items-center gap-1.5 ml-auto">
                <span class="inline-block w-2.5 h-2.5 border-2 border-accent border-t-transparent rounded-full animate-spin"></span>
                {{ $t('server_config.searching') }}
              </span>
            </div>

            <!-- Search results list -->
            <div v-if="resourceResults.length" class="mt-3 flex flex-col gap-2 max-h-[280px] overflow-y-auto pr-1">
              <div
                v-for="hit in resourceResults"
                :key="hit.projectId || hit.id"
                class="bg-white/[0.04] border border-white/10 rounded-xl p-3 flex flex-col gap-2 transition hover:bg-white/[0.07] hover:border-accent/35"
              >
                <div class="flex items-start gap-3">
                  <img
                    v-if="hit.iconUrl"
                    :src="hit.iconUrl"
                    class="w-10 h-10 rounded-lg shrink-0 mt-0.5 object-cover bg-slate-950"
                    loading="lazy"
                  />
                  <div class="flex-1 min-w-0">
                    <div class="flex items-center justify-between gap-2">
                      <div class="text-xs font-bold text-white truncate">{{ hit.title || hit.name }}</div>
                      <button
                        v-if="hit.origin === 'curseforge' || resourceProvider === 'curseforge'"
                        type="button"
                        class="text-xs px-3 py-1.5 rounded-lg font-bold shrink-0 flex items-center gap-1.5 transition disabled:opacity-50 disabled:cursor-not-allowed bg-[#F16436]/20 text-orange-200 border border-[#F16436]/40 hover:bg-[#F16436]/30 shadow-sm"
                        @click="openExternalLink(hit.projectUrl || hit.websiteUrl)"
                      >
                        Get on CurseForge
                      </button>
                      <button
                        v-else
                        type="button"
                        class="text-xs px-3 py-1.5 rounded-lg font-bold shrink-0 flex items-center gap-1.5 transition disabled:opacity-50 disabled:cursor-not-allowed bg-[#46d66d]/20 text-green-200 border border-[#46d66d]/40 hover:bg-[#46d66d]/30 shadow-sm"
                        :disabled="installingId === (hit.projectId || hit.id) || hit.versionsLoading"
                        @click="installPackItem(hit, 'resourcepack')"
                      >
                        <svg
                          v-if="installingId === (hit.projectId || hit.id)"
                          class="animate-spin h-3.5 w-3.5 text-[#46d66d]"
                          xmlns="http://www.w3.org/2000/svg"
                          fill="none"
                          viewBox="0 0 24 24"
                        >
                          <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
                          <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
                        </svg>
                        <span>{{ installingId === (hit.projectId || hit.id) ? 'Installing…' : 'Install' }}</span>
                      </button>
                    </div>
                    <div v-if="hit.description || hit.summary" class="text-[11px] text-slate-300 line-clamp-2 my-1">
                      {{ hit.description || hit.summary }}
                    </div>
                    <div class="flex items-center gap-3 text-[10px] text-slate-400 font-mono">
                      <span v-if="hit.author">by {{ hit.author }}</span>
                      <span v-if="hit.downloads">⬇ {{ fmtCount(hit.downloads) }}</span>
                      <a
                        v-if="hit.projectUrl || hit.websiteUrl"
                        :href="hit.projectUrl || hit.websiteUrl"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="font-medium hover:underline inline-flex items-center gap-0.5"
                        :class="(hit.origin === 'curseforge' || resourceProvider === 'curseforge') ? 'text-[#F16436]' : 'text-[#46d66d]'"
                        @click.prevent="openExternalLink(hit.projectUrl || hit.websiteUrl)"
                      >
                        View on {{ (hit.origin === 'curseforge' || resourceProvider === 'curseforge') ? 'CurseForge' : 'Modrinth' }} ↗
                      </a>
                    </div>
                  </div>
                </div>

                <!-- Version selector -->
                <div v-if="hit.versionOptions && hit.versionOptions.length > 0" class="flex items-center gap-2 pt-2 border-t border-slate-800/60">
                  <span class="text-[10px] text-slate-400 shrink-0 font-medium">Version:</span>
                  <select
                    v-model="hit.selectedVersionId"
                    class="bg-slate-950 border border-slate-800 text-slate-200 text-[11px] rounded-lg px-2 py-1 flex-1 min-w-0 font-mono focus:border-cyan-400 outline-none"
                  >
                    <option v-for="ver in getFilteredVersionOptions(hit)" :key="ver.id" :value="ver.id">
                      {{ ver.name || ver.versionNumber }} ({{ ver.fileName || ver.id }})
                    </option>
                  </select>
                </div>
              </div>
            </div>

            <div v-else-if="resourceSearchDone" class="mt-4 text-center text-slate-500 text-xs py-4">
              No resource packs found for query on {{ resourceProvider === 'curseforge' ? 'CurseForge' : 'Modrinth' }}.
            </div>
          </div>

        </div>



        <!-- ================= TAB: EXPORT ================= -->

        <div v-else-if="activeTab === 'export'" key="export" class="h-full overflow-y-auto pr-1 flex flex-col gap-4">

          <div class="z-well rounded-xl p-5 flex flex-col gap-4">

            <div>

              <h4 class="text-white font-bold text-sm">{{ $t('server_config.export_server_title') }}</h4>

              <p class="text-xs text-slate-400 mt-1 leading-relaxed">

                {{ $t('server_config.export_server_desc') }}

              </p>

            </div>



            <div class="p-3.5 bg-slate-900/60 border border-slate-800 rounded-xl flex flex-col gap-2.5 text-xs">

              <span class="text-slate-300 font-semibold">{{ $t('server_config.export_included') }}</span>

              <ul class="space-y-2 text-slate-400">

                <li class="flex items-start gap-2.5">

                  <span class="w-1.5 h-1.5 rounded-full bg-cyan-400 mt-1.5 shrink-0"></span>

                  <div>

                    <strong class="text-slate-200 font-mono">mods/</strong> — {{ $t('server_config.export_inc_mods', { count: mods.length }) }}

                  </div>

                </li>

                <li class="flex items-start gap-2.5">

                  <span class="w-1.5 h-1.5 rounded-full bg-cyan-400 mt-1.5 shrink-0"></span>

                  <div>

                    <strong class="text-slate-200 font-mono">config/</strong> — {{ $t('server_config.export_inc_config') }}

                  </div>

                </li>

                <li class="flex items-start gap-2.5">

                  <span class="w-1.5 h-1.5 rounded-full bg-cyan-400 mt-1.5 shrink-0"></span>

                  <div>

                    <strong class="text-slate-200 font-mono">bom.json</strong> — {{ $t('server_config.export_inc_bom') }}

                  </div>

                </li>

                <li class="flex items-start gap-2.5">

                  <span class="w-1.5 h-1.5 rounded-full bg-cyan-400 mt-1.5 shrink-0"></span>

                  <div>

                    <strong class="text-slate-200 font-mono">server.properties &amp; eula.txt</strong> — {{ $t('server_config.export_inc_props') }}

                  </div>

                </li>

              </ul>

            </div>



            <div

              v-if="exportStatus"

              class="p-3.5 rounded-xl text-xs border transition-all"

              :class="exportStatus.success ? 'bg-emerald-500/10 border-emerald-500/30 text-emerald-300' : 'bg-red-500/10 border-red-500/30 text-red-300'"

            >

              {{ exportStatus.message }}

            </div>



            <div class="flex items-center justify-end pt-2">

              <button
                class="z-btn-accent px-4 py-2 rounded-xl text-xs font-bold flex items-center gap-2 cursor-pointer"
                :disabled="exporting"
                @click="exportServer"
              >
                <span v-if="exporting" class="w-3.5 h-3.5 border-2 border-accent-ink border-t-transparent rounded-full animate-spin"></span>

                <svg v-else class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">

                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />

                </svg>

                <span>{{ exporting ? $t('server_config.packaging_archive') : $t('server_config.export_archive_btn') }}</span>

              </button>

            </div>

          </div>

        </div>

        </ZPaneTransition>

      </div>

    </div>



    <!-- MOD DEPENDENCY CONFIRMATION PROMPT MODAL -->

    <DependencyPromptModal

      :open="dependencyModalOpen"

      :dependency-data="pendingDependencyData"

      @confirm="onConfirmDependencies"

      @skip="onSkipDependencies"

      @close="onCloseDependencies"

    />



    <!-- SERVER RESOURCE PACKS OFFERED MODAL -->

    <ServerResourcePacksModal

      :is-open="showServerPacksModal"

      :server-packs="serverAdvertisedPacks"

      :initial-decisions="serverPackDecisions"

      @accepted="onServerPacksAccepted"

      @close="showServerPacksModal = false"

    />

  </div>

  </Transition>
  </Teleport>

</template>



<script setup>

import { computed, ref, watch } from 'vue';

import { ZPaneTransition } from '@zircon/ui';

import DependencyPromptModal from './DependencyPromptModal.vue';

import ServerResourcePacksModal from './ServerResourcePacksModal.vue';

import { api, pickFiles, saveFile, ZIP_FILTER } from '../lib/api';
import { askConfirm } from '../lib/confirm';

import fabricIcon from '../assets/fabric.svg';

import quiltIcon from '../assets/quilt.svg';

import forgeIcon from '../assets/forge.svg';

import neoforgeIcon from '../assets/neoforge.svg';





const props = defineProps({

  server: { type: Object, default: null },

  open: { type: Boolean, default: false },

});



const emit = defineEmits(['close']);



const JAR_FILTER = { name: 'Minecraft Mod (.jar)', extensions: ['jar'] };

const PACK_FILTER = { name: 'Zip Archive (.zip)', extensions: ['zip'] };



const activeTab = ref('mods');

const tabOrder = ['mods', 'shaders', 'resources', 'export'];

const tabDirection = ref('forward');

function switchTab(nextTab) {

  const curIdx = tabOrder.indexOf(activeTab.value === 'textures' ? 'resources' : activeTab.value);

  const nextIdx = tabOrder.indexOf(nextTab);

  if (curIdx !== -1 && nextIdx !== -1 && nextIdx !== curIdx) {

    tabDirection.value = nextIdx > curIdx ? 'forward' : 'back';

  }

  activeTab.value = nextTab;

}

const serverData = ref(null);

const mods = ref([]);

const loadingMods = ref(false);

const modFilter = ref('all'); // 'all' | 'server' | 'custom'

const showOpenFolderDropdown = ref(false);



async function openFolder(subfolder = null) {

  showOpenFolderDropdown.value = false;

  if (!props.server?.address) return;

  try {

    await api.openInstanceFolder(`server:${props.server.address}`, subfolder);

  } catch (err) {

    console.warn('Could not open folder:', err);

  }

}





// Shaders & Resource Packs state

const packs = ref({ activeShaderpack: '', activeResourcepacks: [] });

const detailedPacks = ref({ shaderpacks: [], resourcepacks: [] });

const activeShaderpack = ref('');



// Drag-and-drop state for resource packs

const rpDraggedIndex = ref(null);

const rpDropTargetIndex = ref(null);



function onRpDragStart(index, event) {

  rpDraggedIndex.value = index;

  if (event?.dataTransfer) {

    event.dataTransfer.effectAllowed = 'move';

    event.dataTransfer.setData('text/plain', String(index));

  }

}



function onRpDragOver(index, event) {

  if (rpDraggedIndex.value === null || rpDraggedIndex.value === index) return;

  rpDropTargetIndex.value = index;

  if (event?.dataTransfer) {

    event.dataTransfer.dropEffect = 'move';

  }

}



async function onRpDrop(index) {

  const from = rpDraggedIndex.value;

  const to = index;

  rpDraggedIndex.value = null;

  rpDropTargetIndex.value = null;

  if (from === null || from === undefined || from === to) return;



  const dir = serverData.value?.gameDir;

  if (!dir) return;

  const current = [...(packs.value.activeResourcepacks || [])];

  const [moved] = current.splice(from, 1);

  current.splice(to, 0, moved);

  packs.value.activeResourcepacks = current;

  await api.setActiveResourcepacks(dir, current);

}



function onRpDragEnd() {

  rpDraggedIndex.value = null;

  rpDropTargetIndex.value = null;

}



// Server Resource Pack decisions state

const showServerPacksModal = ref(false);

const serverPackDecisions = ref({});



const serverAdvertisedPacks = computed(() => {

  return (detailedPacks.value?.resourcepacks || []).filter((p) => !p?.isLocal);

});



async function openServerPacksModal() {

  const dir = serverData.value?.gameDir;

  if (dir) {

    try {

      const decisions = await api.getServerPackDecisions(dir);

      serverPackDecisions.value = decisions || {};

    } catch (e) {

      console.warn('Could not load pack decisions:', e);

    }

  }

  showServerPacksModal.value = true;

}



async function onServerPacksAccepted({ accepted, rejected }) {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  try {

    await api.setServerPackDecisions(dir, accepted, rejected);

    await loadPacks(dir);

    window.dispatchEvent(

      new CustomEvent('zircon-status', {

        detail: `Updated resource pack preferences: ${accepted.length} accepted, ${rejected.length} declined.`,

      })

    );

  } catch (err) {

    window.dispatchEvent(

      new CustomEvent('zircon-status', { detail: `Error saving resource pack decisions: ${err}` })

    );

  }

}



const activeResourcepacksList = computed(() => {

  const activeNames = packs.value?.activeResourcepacks || [];

  const allPacks = detailedPacks.value?.resourcepacks || [];

  const map = new Map(allPacks.filter(Boolean).map((p) => [p.filename, p]));

  return activeNames.map((name) => map.get(name) || { filename: name, title: name });

});



const inactiveResourcepacksList = computed(() => {

  const activeSet = new Set(packs.value?.activeResourcepacks || []);

  const allPacks = detailedPacks.value?.resourcepacks || [];

  return allPacks.filter((p) => p && !activeSet.has(p.filename));

});



// Discovery state

const modProvider = ref('modrinth'); // 'modrinth' | 'curseforge'

const modSearchQuery = ref('');

const modSearchAllVersions = ref(false);

const modSearchAllLoaders = ref(false);

const modSearchBusy = ref(false);

const modSearchDone = ref(false);

const modResults = ref([]);

const installingId = ref('');

const shaderProvider = ref('modrinth');
const shaderSearchQuery = ref('');
const shaderSearchAllVersions = ref(false);
const shaderSearchBusy = ref(false);
const shaderSearchDone = ref(false);
const shaderResults = ref([]);

const resourceProvider = ref('modrinth');
const resourceSearchQuery = ref('');
const resourceSearchAllVersions = ref(false);
const resourceSearchBusy = ref(false);
const resourceSearchDone = ref(false);
const resourceResults = ref([]);

function getFilteredVersionOptions(hit) {
  if (!hit || !hit.versionOptions) return [];
  return hit.versionOptions;
}



const bomModsCount = computed(() => mods.value.filter((m) => m.isBom).length);

const customModsCount = computed(() => mods.value.filter((m) => m.isCustom).length);



const filteredMods = computed(() => {

  if (modFilter.value === 'server') return mods.value.filter((m) => m.isBom);

  if (modFilter.value === 'custom') return mods.value.filter((m) => m.isCustom);

  return mods.value;

});



watch(

  [() => props.open, () => props.server?.address],

  async ([isOpen, address]) => {

    if (isOpen && address) {

      await loadServerMods();

    }

  },

  { immediate: true }

);



function close() {

  emit('close');

}



async function loadServerMods() {

  if (!props.server?.address) return;

  loadingMods.value = true;

  try {

    const res = await api.getServerInstanceMods(props.server.address);

    serverData.value = res || null;

    mods.value = res?.mods || [];

    if (res?.gameDir) {

      await loadPacks(res.gameDir);

    }

  } catch (err) {

    console.error('Failed to load server mods:', err);

    window.dispatchEvent(

      new CustomEvent('zircon-status', { detail: `Error loading server configuration: ${err}` })

    );

  } finally {

    loadingMods.value = false;

  }

}



async function loadPacks(gameDir) {

  const dir = gameDir || serverData.value?.gameDir;

  if (!dir) return;

  try {

    const [basicPacks, detailed] = await Promise.all([

      api.listInstancePacks(dir),

      api.listInstancePacksDetailed(dir),

    ]);

    packs.value = basicPacks || { activeShaderpack: '', activeResourcepacks: [] };

    detailedPacks.value = detailed || { shaderpacks: [], resourcepacks: [] };

    activeShaderpack.value = basicPacks?.activeShaderpack || '';

  } catch (err) {

    console.warn('Failed to load packs:', err);

  }

}



async function toggleModEnabled(mod) {
  if (!props.server?.address) return;
  if (mod.isBom || !mod.isCustom) {
    console.warn('Server-synced mods cannot be disabled.');
    return;
  }
  try {
    await api.setServerModEnabled(props.server.address, mod.filename, !mod.enabled);
    await loadServerMods();

  } catch (err) {

    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Toggle failed: ${err}` }));

  }

}



async function deleteMod(filename) {

  if (!props.server?.address) return;

  const ok = await askConfirm({
    title: 'Delete Custom Mod',
    message: `Are you sure you want to delete custom mod '${filename}'? This action cannot be undone.`,
    confirmText: 'Delete Mod',
    isDanger: true,
  });
  if (!ok) return;

  try {

    await api.deleteServerMod(props.server.address, filename);

    await loadServerMods();

  } catch (err) {

    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Delete failed: ${err}` }));

  }

}



async function browseMods() {

  if (!props.server?.address) return;

  const picked = await pickFiles({ multiple: true, filters: [JAR_FILTER] });

  if (!picked || !picked.length) return;

  for (const path of picked) {

    await api.addServerModFile(props.server.address, path);

  }

  await loadServerMods();

}



async function onModDrop(event) {

  if (!props.server?.address) return;

  const files = event.dataTransfer?.files;

  if (!files || !files.length) return;

  for (const file of files) {

    if (!file.name.endsWith('.jar')) continue;

    const arrayBuffer = await file.arrayBuffer();

    const bytes = Array.from(new Uint8Array(arrayBuffer));

    await api.addServerModBytes(props.server.address, file.name, bytes);

  }

  await loadServerMods();

}



// -------------------------------------------------------------

// Mod Discovery

// -------------------------------------------------------------



function getLoaderBadgeClass(ldr) {

  const l = (ldr || '').toLowerCase();

  if (l === 'fabric') return 'bg-sky-500/20 text-sky-300 border-sky-500/40';

  if (l === 'quilt') return 'bg-purple-500/20 text-purple-300 border-purple-500/40';

  if (l === 'neoforge') return 'bg-orange-500/20 text-orange-300 border-orange-500/40';

  if (l === 'forge') return 'bg-amber-500/20 text-amber-300 border-amber-500/40';

  return 'bg-slate-800 text-slate-300 border-slate-700';

}



function getLoaderIcon(ldr) {

  const l = (ldr || '').toLowerCase();

  if (l === 'fabric') return fabricIcon;

  if (l === 'quilt') return quiltIcon;

  if (l === 'neoforge') return neoforgeIcon;

  if (l === 'forge') return forgeIcon;

  return null;

}



function getLoaderTitle(ldr) {

  const l = (ldr || '').toLowerCase();

  if (l === 'fabric') return 'Fabric';

  if (l === 'quilt') return 'Quilt';

  if (l === 'neoforge') return 'NeoForge';

  if (l === 'forge') return 'Minecraft Forge';

  return ldr;

}



function setModProvider(provider) {

  modProvider.value = provider;

  if (modSearchQuery.value.trim()) {

    searchMods();

  }

}



async function searchMods() {

  const query = modSearchQuery.value.trim();

  if (!query || !props.server?.address) return;

  modSearchBusy.value = true;

  modSearchDone.value = false;

  try {

    let hits = await api.searchMods(

      `server:${props.server.address}`,

      query,

      modProvider.value,

      'mod',

      modSearchAllVersions.value

    );

    const serverLoader = (props.server?.loader || props.server?.modLoader || '').toLowerCase();

    if (!modSearchAllLoaders.value && serverLoader && serverLoader !== 'vanilla') {

      hits = hits.filter((hit) => {

        const loaders = (hit.loaders || []).map((l) => (l || '').toLowerCase());

        if (loaders.length === 0) return true;

        if (serverLoader === 'quilt') {

          return loaders.includes('quilt') || loaders.includes('fabric');

        }

        return loaders.includes(serverLoader);

      });

    }

    modResults.value = hits.map((hit) => ({

      ...hit,

      versionOptions: [],

      selectedVersionId: '',

      versionsLoading: true,

      versionsFailed: false,

    }));

    modSearchDone.value = true;

    for (const hit of modResults.value) {

      loadModVersions(hit);

    }

  } catch (err) {

    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Mod search error: ${err}` }));

  } finally {

    modSearchBusy.value = false;

  }

}



async function loadModVersions(hit) {

  if (!props.server?.address) return;

  try {

    const versions = await api.listModVersions(

      `server:${props.server.address}`,

      hit.projectId || hit.id,

      hit.origin || modProvider.value,

      modSearchAllVersions.value

    );

    hit.versionOptions = versions;

    hit.selectedVersionId = versions[0]?.id || '';

  } catch {

    hit.versionsFailed = true;

  } finally {

    hit.versionsLoading = false;

  }

}

function setShaderProvider(provider) {
  shaderProvider.value = provider;
  if (shaderSearchQuery.value.trim()) {
    searchShaders();
  }
}

async function searchShaders() {
  if (!props.server?.address) return;
  const query = (shaderSearchQuery.value || '').trim();
  shaderSearchBusy.value = true;
  shaderSearchDone.value = false;
  try {
    const hits = await api.searchMods(
      `server:${props.server.address}`,
      query,
      shaderProvider.value,
      'shader',
      shaderSearchAllVersions.value
    );
    shaderResults.value = hits.map((hit) => ({
      ...hit,
      versionOptions: [],
      selectedVersionId: '',
      versionsLoading: true,
      versionsFailed: false,
    }));
    shaderSearchDone.value = true;
    for (const hit of shaderResults.value) {
      loadShaderVersions(hit);
    }
  } catch (err) {
    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Shader search error: ${err}` }));
  } finally {
    shaderSearchBusy.value = false;
  }
}

async function loadShaderVersions(hit) {
  if (!props.server?.address) return;
  try {
    const versions = await api.listModVersions(
      `server:${props.server.address}`,
      hit.projectId || hit.id,
      hit.origin || shaderProvider.value,
      shaderSearchAllVersions.value,
      'shader'
    );
    hit.versionOptions = versions;
    hit.selectedVersionId = versions[0]?.id || '';
  } catch {
    hit.versionsFailed = true;
  } finally {
    hit.versionsLoading = false;
  }
}

function setResourceProvider(provider) {
  resourceProvider.value = provider;
  if (resourceSearchQuery.value.trim()) {
    searchResources();
  }
}

async function searchResources() {
  if (!props.server?.address) return;
  const query = (resourceSearchQuery.value || '').trim();
  resourceSearchBusy.value = true;
  resourceSearchDone.value = false;
  try {
    const hits = await api.searchMods(
      `server:${props.server.address}`,
      query,
      resourceProvider.value,
      'resourcepack',
      resourceSearchAllVersions.value
    );
    resourceResults.value = hits.map((hit) => ({
      ...hit,
      versionOptions: [],
      selectedVersionId: '',
      versionsLoading: true,
      versionsFailed: false,
    }));
    resourceSearchDone.value = true;
    for (const hit of resourceResults.value) {
      loadResourceVersions(hit);
    }
  } catch (err) {
    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Resource pack search error: ${err}` }));
  } finally {
    resourceSearchBusy.value = false;
  }
}

async function loadResourceVersions(hit) {
  if (!props.server?.address) return;
  try {
    const versions = await api.listModVersions(
      `server:${props.server.address}`,
      hit.projectId || hit.id,
      hit.origin || resourceProvider.value,
      resourceSearchAllVersions.value,
      'resourcepack'
    );
    hit.versionOptions = versions;
    hit.selectedVersionId = versions[0]?.id || '';
  } catch {
    hit.versionsFailed = true;
  } finally {
    hit.versionsLoading = false;
  }
}

async function installPackItem(hit, packType) {
  if (!props.server?.address) return;
  const dir = serverData.value?.gameDir;
  const id = hit.projectId || hit.id;
  installingId.value = id;
  try {
    const filename = await api.installModrinthPack(`server:${props.server.address}`, id, hit.selectedVersionId, packType);
    if (dir) {
      if (packType === 'resourcepack' || packType === 'resource') {
        await enableResourcepack(filename);
      } else if (packType === 'shader' || packType === 'shaderpack') {
        await setShaderpack(filename);
      }
      await loadPacks(dir);
    }
    window.dispatchEvent(new CustomEvent('zircon-status', {
      detail: `Installed ${hit.title || hit.name} successfully!`
    }));
  } catch (e) {
    window.dispatchEvent(new CustomEvent('zircon-status', {
      detail: `Install failed: ${e}`
    }));
  } finally {
    installingId.value = '';
  }
}



const dependencyModalOpen = ref(false);

const pendingDependencyData = ref(null);

const pendingHit = ref(null);



const checkingUpdates = ref(false);

const updatingMods = ref(false);

const availableUpdates = ref([]);

const modUpdateMap = computed(() => {

  const map = {};

  for (const u of availableUpdates.value) {

    map[u.filename] = u;

  }

  return map;

});



async function checkModUpdates() {

  if (!props.server?.address) return;

  checkingUpdates.value = true;

  try {

    const instanceId = `server:${props.server.address}`;

    availableUpdates.value = (await api.checkInstanceModUpdates(instanceId)) || [];

    if (availableUpdates.value.length === 0) {

      window.dispatchEvent(new CustomEvent('zircon-status', { detail: 'All mods are up to date!' }));

    } else {

      window.dispatchEvent(

        new CustomEvent('zircon-status', { detail: `Found ${availableUpdates.value.length} mod update(s).` })

      );

    }

  } catch (e) {

    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Update check failed: ${e}` }));

  } finally {

    checkingUpdates.value = false;

  }

}



async function applyModUpdates(updateList) {

  if (!props.server?.address || !updateList?.length) return;

  updatingMods.value = true;

  try {

    const instanceId = `server:${props.server.address}`;

    const payloads = updateList.map((u) => ({

      currentFilename: u.filename,

      latestFilename: u.latestFilename,

      downloadUrl: u.downloadUrl,

      sha1: u.sha1,

    }));

    const res = await api.updateInstanceMods(instanceId, payloads);

    await loadServerMods();

    await checkModUpdates();

    window.dispatchEvent(

      new CustomEvent('zircon-status', {

        detail: `Successfully updated ${res.updatedCount} mod(s). Backups created in .mod_staging/backups/`,

      })

    );

  } catch (e) {

    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Update error: ${e}` }));

  } finally {

    updatingMods.value = false;

  }

}



async function installMod(hit) {

  if (!props.server?.address) return;

  const id = hit.projectId || hit.id;

  installingId.value = id;

  const instanceId = `server:${props.server.address}`;

  try {

    if (hit.origin !== 'curseforge' && modProvider.value !== 'curseforge') {

      const depCheck = await api.checkModDependencies(instanceId, id, hit.selectedVersionId || null);

      if (

        (depCheck.requiredMissing && depCheck.requiredMissing.length > 0) ||

        (depCheck.optionalMissing && depCheck.optionalMissing.length > 0) ||

        (depCheck.incompatibleInstalled && depCheck.incompatibleInstalled.length > 0)

      ) {

        pendingDependencyData.value = depCheck;

        pendingHit.value = hit;

        dependencyModalOpen.value = true;

        return;

      }

    }



    await api.installServerModrinthMod(props.server.address, id, hit.selectedVersionId);

    await loadServerMods();

    window.dispatchEvent(

      new CustomEvent('zircon-status', { detail: `Installed ${hit.title || hit.name} successfully!` })

    );

  } catch (err) {

    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Install failed: ${err}` }));

  } finally {

    installingId.value = '';

  }

}



async function onConfirmDependencies(items) {

  dependencyModalOpen.value = false;

  if (!props.server?.address) return;

  installingId.value = pendingHit.value ? (pendingHit.value.projectId || pendingHit.value.id) : 'batch';

  const instanceId = `server:${props.server.address}`;

  try {

    await api.installModWithDependencies(instanceId, items);

    await loadServerMods();

    window.dispatchEvent(

      new CustomEvent('zircon-status', { detail: `Installed ${items.length} mod(s) successfully!` })

    );

  } catch (e) {

    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Install failed: ${e}` }));

  } finally {

    installingId.value = '';

    pendingDependencyData.value = null;

    pendingHit.value = null;

  }

}



async function onSkipDependencies() {

  dependencyModalOpen.value = false;

  if (!props.server?.address || !pendingHit.value) return;

  const hit = pendingHit.value;

  const id = hit.projectId || hit.id;

  installingId.value = id;

  try {

    await api.installServerModrinthMod(props.server.address, id, hit.selectedVersionId);

    await loadServerMods();

    window.dispatchEvent(

      new CustomEvent('zircon-status', { detail: `Installed ${hit.title || hit.name} successfully!` })

    );

  } catch (e) {

    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Install failed: ${e}` }));

  } finally {

    installingId.value = '';

    pendingDependencyData.value = null;

    pendingHit.value = null;

  }

}



function onCloseDependencies() {

  dependencyModalOpen.value = false;

  installingId.value = '';

  pendingDependencyData.value = null;

  pendingHit.value = null;

}





// -------------------------------------------------------------

// Shaders & Texture Packs Actions

// -------------------------------------------------------------



async function setShaderpack(filename) {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  activeShaderpack.value = filename;

  await api.setActiveShaderpack(dir, filename);

  await loadPacks(dir);

}



function isPackActive(filename) {

  return (packs.value.activeResourcepacks || []).includes(filename);

}



async function toggleTexturePack(filename) {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  const current = packs.value.activeResourcepacks || [];

  const next = current.includes(filename)

    ? current.filter((f) => f !== filename)

    : [...current, filename];

  await api.setActiveResourcepacks(dir, next);

  await loadPacks(dir);

}



async function moveResourcepack(index, delta) {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  const current = [...(packs.value.activeResourcepacks || [])];

  const targetIndex = index + delta;

  if (targetIndex < 0 || targetIndex >= current.length) return;

  const [item] = current.splice(index, 1);

  current.splice(targetIndex, 0, item);

  packs.value.activeResourcepacks = current;

  await api.setActiveResourcepacks(dir, current);

}



async function enableResourcepack(filename) {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  const current = packs.value.activeResourcepacks || [];

  if (current.includes(filename)) return;

  const next = [filename, ...current];

  packs.value.activeResourcepacks = next;

  await api.setActiveResourcepacks(dir, next);

  await loadPacks(dir);

}



async function disableResourcepack(filename) {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  const current = packs.value.activeResourcepacks || [];

  const next = current.filter((f) => f !== filename);

  packs.value.activeResourcepacks = next;

  await api.setActiveResourcepacks(dir, next);

  await loadPacks(dir);

}



async function deletePack(kind, filename) {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  await api.removeLocalPack(dir, kind, filename);

  await loadPacks(dir);

}



async function browseShaders() {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  const picked = await pickFiles({ multiple: true, filters: [PACK_FILTER] });

  if (!picked || !picked.length) return;

  let lastImported = null;

  for (const p of picked) {

    lastImported = await api.importInstancePack(dir, 'shader', p);

  }

  if (lastImported) {

    await setShaderpack(lastImported);

  }

  await loadPacks(dir);

  window.dispatchEvent(new CustomEvent('zircon-status', { detail: 'Shader pack added and activated!' }));

}



async function onShaderDrop(event) {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  const files = event.dataTransfer?.files;

  if (!files || !files.length) return;

  let lastImported = null;

  for (const file of files) {

    if (!file.name.endsWith('.zip')) continue;

    const arrayBuffer = await file.arrayBuffer();

    const bytes = Array.from(new Uint8Array(arrayBuffer));

    lastImported = await api.importInstancePackBytes(dir, 'shader', file.name, bytes);

  }

  if (lastImported) {

    await setShaderpack(lastImported);

  }

  await loadPacks(dir);

  window.dispatchEvent(new CustomEvent('zircon-status', { detail: 'Shader pack uploaded and activated!' }));

}



async function browseResources() {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  const picked = await pickFiles({ multiple: true, filters: [PACK_FILTER] });

  if (!picked || !picked.length) return;

  let lastImported = null;

  for (const p of picked) {

    lastImported = await api.importInstancePack(dir, 'resource', p);

  }

  if (lastImported) {

    await enableResourcepack(lastImported);

  }

  await loadPacks(dir);

  window.dispatchEvent(new CustomEvent('zircon-status', { detail: 'Resource pack added and enabled!' }));

}



async function onResourceDrop(event) {

  const dir = serverData.value?.gameDir;

  if (!dir) return;

  const files = event.dataTransfer?.files;

  if (!files || !files.length) return;

  let lastImported = null;

  for (const file of files) {

    if (!file.name.endsWith('.zip')) continue;

    const arrayBuffer = await file.arrayBuffer();

    const bytes = Array.from(new Uint8Array(arrayBuffer));

    lastImported = await api.importInstancePackBytes(dir, 'resource', file.name, bytes);

  }

  if (lastImported) {

    await enableResourcepack(lastImported);

  }

  await loadPacks(dir);

  window.dispatchEvent(new CustomEvent('zircon-status', { detail: 'Resource pack uploaded and enabled!' }));

}



function openExternalLink(url) {

  if (!url) return;

  api.openBrowserUrl(url).catch(() => {

    window.open(url, '_blank', 'noopener,noreferrer');

  });

}



function fmtBytes(bytes) {

  if (!bytes) return '0 B';

  const units = ['B', 'KB', 'MB', 'GB'];

  let size = bytes;

  let unitIndex = 0;

  while (size >= 1024 && unitIndex < units.length - 1) {

    size /= 1024;

    unitIndex++;

  }

  return `${size.toFixed(1)} ${units[unitIndex]}`;

}



function fmtCount(n) {

  if (!n) return '0';

  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;

  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}K`;

  return String(n);

}



// Server Export

const exporting = ref(false);

const exportStatus = ref(null);



async function exportServer() {

  if (!props.server?.address || exporting.value) return;

  showOpenFolderDropdown.value = false;

  exportStatus.value = null;



  try {

    const rawName = props.server?.name || props.server?.address || 'server';

    const defaultFilename = `${rawName.replace(/[^a-zA-Z0-9_-]/g, '_')}-export.zip`;

    const dest = await saveFile({

      defaultPath: defaultFilename,

      filters: ZIP_FILTER,

    });

    if (!dest) return;



    exporting.value = true;

    await api.exportServerInstanceToZip(props.server.address, dest);

    exportStatus.value = {

      success: true,

      message: `Successfully exported server archive to: ${dest}`,

    };

  } catch (err) {

    exportStatus.value = {

      success: false,

      message: `Failed to export server: ${err?.message || err}`,

    };

  } finally {

    exporting.value = false;

  }

}

</script>


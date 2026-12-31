<template>
  <div
    class="z-workspace-shell z-stagger-scope h-full flex flex-col p-5 gap-5 overflow-hidden select-none"
    :class="{ 'is-parted': showConfigModal || showAddDialog || showJoinCodeModal || showCouchCoopModal, 'is-staggering': staggerActive }"
  >
    <!-- Floating Bold Greeting Hero (crisp solid display text with animated magical glow outline) -->
    <header class="z-workspace-pane-left px-1 pt-2 pb-1 flex flex-wrap items-center justify-between gap-4 shrink-0">
      <div class="z-piece-left min-w-0 flex-1">
        <h1 class="text-3xl sm:text-4xl lg:text-[44px] font-black tracking-tight leading-[1.15] py-1">
          <span
            class="z-magic-title"
            :data-text="`Welcome back, ${session?.username || 'Explorer'}`"
          >Welcome back, {{ session?.username || 'Explorer' }}</span>
        </h1>
      </div>

      <!-- Quick Actions -->
      <div class="z-piece-right flex items-center gap-2 shrink-0 flex-wrap">
        <button
          type="button"
          class="text-xs flex items-center gap-1.5 px-3 py-2 rounded-xl font-bold bg-card/55 hover:bg-card/80 backdrop-blur-md text-slate-200 border border-white/15 hover:border-accent/45 transition-all cursor-pointer"
          :title="$t('servers.join_code_tooltip')"
          @click="showJoinCodeModal = true"
        >
          <svg class="w-3.5 h-3.5 text-accent-bright" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.899a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1" />
          </svg>
          <span>{{ $t('servers.join_code_btn') }}</span>
        </button>

        <button
          type="button"
          class="z-btn-accent text-xs flex items-center gap-1.5 px-4 py-2 rounded-xl font-bold shadow-md transition-all cursor-pointer"
          @click="openAddDialog"
        >
          <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5">
            <line x1="12" y1="5" x2="12" y2="19" />
            <line x1="5" y1="12" x2="19" y2="12" />
          </svg>
          <span>{{ $t('servers.add_server_btn') }}</span>
        </button>
      </div>
    </header>

    <!-- Main Scrollable Card Shelves -->
    <div class="z-scroll-pane z-workspace-pane-right flex-1 min-h-0 overflow-y-auto pr-1 space-y-7 pb-4">
      <!-- ==================== SHELF 1: YOUR ROTATION & LAN FRIENDS ==================== -->
      <section>
        <div class="z-piece-top flex items-center justify-between gap-3 mb-3.5">
          <div class="flex items-center gap-2.5">
            <h2 class="z-section text-white font-bold text-sm tracking-wide">
              {{ $t('servers.your_servers') }}
            </h2>
            <span
              v-if="servers.length > 0"
              class="px-2 py-0.5 rounded-full text-[10px] font-bold bg-accent/15 text-accent-bright border border-accent/30 font-mono tabular-nums"
            >
              {{ servers.length }}
            </span>
            <span
              v-if="lanServers.length > 0"
              class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[10px] font-bold bg-emerald-500/15 text-emerald-300 border border-emerald-500/35 font-mono tabular-nums"
            >
              <span class="w-1.5 h-1.5 rounded-full bg-emerald-400 animate-pulse" />
              {{ lanServers.length }} LAN
            </span>
          </div>
        </div>

        <!-- Unified Empty State when neither Saved Servers nor LAN games exist -->
        <div
          v-if="servers.length === 0 && lanServers.length === 0"
          class="z-card-stagger z-card p-8 flex flex-col items-center justify-center text-center"
          style="--z-stagger: 0;"
        >
          <div class="w-12 h-12 rounded-2xl bg-accent/15 border border-accent/35 flex items-center justify-center text-accent-bright mb-3 shadow-[0_0_16px_var(--color-accent-glow)]">
            <svg class="w-6 h-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
              <rect x="2" y="2" width="20" height="8" rx="2" ry="2" />
              <rect x="2" y="14" width="20" height="8" rx="2" ry="2" />
              <line x1="6" y1="6" x2="6.01" y2="6" />
              <line x1="6" y1="18" x2="6.01" y2="18" />
            </svg>
          </div>
          <div class="text-white font-bold text-sm mb-1">{{ $t('servers.no_servers_title') }}</div>
          <div class="text-slate-400 text-xs max-w-sm mb-4">
            {{ $t('servers.no_servers_desc') }}
          </div>
          <div class="flex items-center gap-2.5 flex-wrap justify-center">
            <button class="z-btn-accent text-xs font-bold px-4 py-2 rounded-xl cursor-pointer" @click="openAddDialog">
              {{ $t('servers.add_first_server') }}
            </button>
            <button
              class="text-xs font-semibold px-4 py-2 rounded-xl border border-white/15 bg-white/5 hover:bg-white/10 text-slate-200 cursor-pointer transition-colors"
              @click="showJoinCodeModal = true"
            >
              {{ $t('servers.join_code_btn') }}
            </button>
          </div>
        </div>

        <!-- Responsive 2-Zone Game Cards Grid -->
        <TransitionGroup
          v-else
          name="z-grid-flip"
          tag="div"
          class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,300px),1fr))] gap-4"
        >
          <!-- Discovered LAN / Friend Worlds rendered directly as glowing emerald 2-zone cards -->
          <div
            v-for="(lan, lIdx) in lanServers"
            :key="'lan-' + (lan.id || lan.address)"
            class="z-card-stagger z-card p-0 overflow-hidden flex flex-col border-emerald-500/35 hover:border-emerald-400/70 hover:-translate-y-0.5 transition-all duration-300"
            :style="{ '--z-stagger': lIdx }"
          >
            <!-- Top Zone: Emerald LAN Beacon Artwork (No body text over artwork) -->
            <div
              class="relative h-28 w-full overflow-hidden shrink-0"
              style="background: radial-gradient(circle at 22% 25%, rgba(16, 185, 129, 0.36), transparent 62%), radial-gradient(circle at 85% 75%, rgba(var(--color-accent-comma), 0.25), transparent 65%), rgb(var(--color-well-rgb) / 0.85);"
            >
              <div class="absolute inset-0 flex items-center justify-center opacity-20 pointer-events-none select-none">
                <img src="../assets/zircon-icon.svg" alt="" class="w-16 h-16 object-contain" />
              </div>

              <!-- Top-left Status Pill -->
              <div class="absolute top-2.5 left-2.5 inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[10px] font-bold bg-black/55 backdrop-blur-md border border-emerald-400/40 text-emerald-300">
                <span class="w-1.5 h-1.5 rounded-full bg-emerald-400 animate-pulse" />
                Nearby Wi-Fi
              </div>

              <!-- Top-right Code / Version Pill -->
              <div
                v-if="lan.joinCode || lan.mcVersion"
                class="absolute top-2.5 right-2.5 px-2 py-0.5 rounded-full text-[10px] font-mono font-bold bg-black/55 backdrop-blur-md border border-white/15 text-slate-200"
              >
                {{ lan.joinCode ? `ZK-${lan.joinCode}` : `MC ${lan.mcVersion}` }}
              </div>
            </div>

            <!-- Bottom Zone: Frosted Glass Card Body -->
            <div class="p-3.5 flex flex-col justify-between gap-3 flex-1">
              <div class="flex items-start gap-3 min-w-0">
                <div class="w-9 h-9 rounded-xl bg-emerald-500/15 border border-emerald-400/35 flex items-center justify-center shrink-0 p-1.5">
                  <img src="../assets/zircon-icon.svg" alt="Beacon" class="w-full h-full object-contain" />
                </div>
                <div class="min-w-0 flex-1">
                  <h3 class="text-sm font-bold text-white truncate">
                    {{ lan.motd || lan.name || $t('nearby_friends.local_world') }}
                  </h3>
                  <p class="text-[11px] text-emerald-300/90 font-mono truncate mt-0.5">
                    {{ lan.hostUsername ? $t('nearby_friends.users_world', { user: lan.hostUsername }) : lan.address }}
                  </p>
                </div>
              </div>

              <div class="flex flex-wrap items-center justify-between gap-2 pt-2.5 border-t border-white/10">
                <span class="text-[10px] font-mono text-slate-400 truncate capitalize">
                  {{ lan.loaderType || 'LAN Beacon' }}
                </span>
                <button
                  type="button"
                  class="px-3.5 py-1.5 rounded-xl text-xs font-bold bg-emerald-500 hover:bg-emerald-400 text-slate-950 flex items-center gap-1.5 transition-all cursor-pointer active:scale-95 shadow-sm shrink-0 whitespace-nowrap ml-auto"
                  @click="onJoinLanServer(lan)"
                >
                  <svg class="w-3.5 h-3.5 fill-current" viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>
                  <span>{{ $t('nearby_friends.join_button') }}</span>
                </button>
              </div>
            </div>
          </div>

          <!-- User Saved Servers (2-Zone Artwork + Frosted Glass Body) -->
          <div
            v-for="(server, sIdx) in servers"
            :key="server.address"
            class="z-server-card z-card-stagger group z-card p-0 overflow-hidden flex flex-col transition-all duration-300 hover:border-accent/45 hover:-translate-y-0.5 hover:shadow-[0_14px_30px_-8px_rgba(0,0,0,0.5),0_0_22px_-6px_var(--color-accent-glow)]"
            :style="{ '--z-stagger': lanServers.length + sIdx }"
          >
            <!-- Top Zone: Unobstructed Server Banner / Procedural Accent Artwork -->
            <div class="relative h-32 w-full overflow-hidden shrink-0 bg-well/80">
              <img
                v-if="serverBanner(server)"
                :src="serverBanner(server)"
                class="w-full h-full object-cover transition-transform duration-500 ease-out group-hover:scale-105"
                :alt="server.name || 'Server Banner'"
                @error="onBannerError(server.address)"
                @load="(e) => onBannerLoad(e, server.address)"
              />
              <div
                v-else
                class="w-full h-full flex items-center justify-center relative"
                style="background: radial-gradient(circle at 20% 25%, rgba(var(--color-accent-comma), 0.34), transparent 60%), radial-gradient(circle at 82% 80%, rgba(var(--accent-skew-2-rgb, 99, 102, 241), 0.28), transparent 65%), rgb(var(--color-well-rgb) / 0.9);"
              >
                <span class="text-4xl font-black tracking-tight text-white/15 select-none">
                  {{ (server.name || server.address || '?').slice(0, 2).toUpperCase() }}
                </span>
              </div>

              <!-- Tiny Floating Top-Left Live Status Pill -->
              <div
                class="absolute top-2.5 left-2.5 inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[10px] font-bold bg-black/55 backdrop-blur-md border tabular-nums"
                :class="statusPillClass(server.address)"
              >
                <span class="w-1.5 h-1.5 rounded-full" :class="statusDotClass(server.address)" />
                <span>{{ statusPillLabel(server.address) }}</span>
              </div>

              <!-- Tiny Floating Top-Right Running / HTTPS Badge -->
              <div class="absolute top-2.5 right-2.5 flex items-center gap-1.5">
                <span
                  v-if="isThisServerRunning(server.address)"
                  class="px-2 py-0.5 rounded-full text-[9px] font-black uppercase tracking-wider bg-emerald-500/85 text-slate-950 shadow-sm"
                >
                  Active
                </span>
                <span
                  v-else-if="server.useHttps"
                  class="px-2 py-0.5 rounded-full text-[9px] font-bold uppercase tracking-wider bg-black/55 backdrop-blur-md text-accent-bright border border-accent/35"
                  :title="$t('servers.https_tooltip')"
                >
                  HTTPS
                </span>
              </div>
            </div>

            <!-- Bottom Zone: Frosted Glass Details & Actions (zero text overlaid on art) -->
            <div class="p-3.5 flex flex-col justify-between gap-3 flex-1">
              <div class="flex items-start gap-3 min-w-0">
                <div class="relative w-10 h-10 rounded-xl bg-well/75 border border-white/15 overflow-hidden flex items-center justify-center shrink-0">
                  <img
                    v-if="serverIcon(server)"
                    :src="serverIcon(server)"
                    class="w-full h-full object-cover"
                    :alt="server.name || 'Server Icon'"
                    @error="onIconError(server.address)"
                  />
                  <div
                    v-else
                    class="w-full h-full bg-gradient-to-br from-accent-bright via-accent to-accent-deep text-accent-ink font-black flex items-center justify-center text-base"
                  >
                    {{ (server.name || server.address || '?').charAt(0).toUpperCase() }}
                  </div>
                </div>

                <div class="min-w-0 flex-1">
                  <h3 class="text-sm font-bold text-white truncate" :title="server.name || server.address">
                    {{ server.name || server.address }}
                  </h3>
                  <p class="text-[11px] font-mono text-slate-400 truncate mt-0.5">
                    {{ server.address }}
                  </p>
                </div>

                <button
                  type="button"
                  class="text-slate-500 hover:text-rose-400 transition-colors p-1.5 rounded-lg hover:bg-rose-500/10 shrink-0 cursor-pointer"
                  :disabled="isLaunching(server.address)"
                  :title="isThisServerRunning(server.address) ? $t('servers.remove_running_tooltip') : $t('servers.remove_tooltip')"
                  @click.stop="removeServer(server)"
                >
                  <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
                    <path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
                  </svg>
                </button>
              </div>

              <!-- Card Footer Actions (Container-query CSS Grid: guaranteed single row) -->
              <div class="z-card-footer pt-2.5 border-t border-white/10">
                <div class="flex items-center gap-1.5 min-w-0">
                  <button
                    type="button"
                    class="w-8 h-8 rounded-xl border border-white/12 bg-white/5 hover:border-accent/45 hover:bg-accent/15 text-slate-300 hover:text-accent-bright transition-all flex items-center justify-center cursor-pointer shrink-0"
                    :title="$t('servers.split_screen_title')"
                    aria-label="Local Co-Op Split Screen"
                    @click.stop="openCouchCoop(server)"
                  >
                    <svg class="w-4 h-4 shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                      <rect x="3" y="4" width="18" height="16" rx="2" stroke-linecap="round" stroke-linejoin="round" />
                      <line x1="12" y1="4" x2="12" y2="20" stroke-linecap="round" />
                    </svg>
                  </button>
                  <button
                    type="button"
                    class="w-8 h-8 rounded-xl border transition-all flex items-center justify-center cursor-pointer shrink-0"
                    :class="copiedShareAddr === server.address
                      ? 'border-emerald-400/50 bg-emerald-500/15 text-emerald-300'
                      : 'border-white/12 bg-white/5 hover:border-accent/45 hover:bg-accent/15 text-slate-300 hover:text-accent-bright'"
                    :title="copiedShareAddr === server.address ? 'Link copied!' : 'Copy server link'"
                    aria-label="Copy server share link"
                    @click.stop="copyShareLink(server)"
                  >
                    <svg v-if="copiedShareAddr === server.address" class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2.2">
                      <path stroke-linecap="round" stroke-linejoin="round" d="M5 13l4 4L19 7" />
                    </svg>
                    <svg v-else class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                      <path stroke-linecap="round" stroke-linejoin="round" d="M8.684 13.342C8.886 12.938 9 12.482 9 12c0-.482-.114-.938-.316-1.342m0 2.684a3 3 0 110-2.684m0 2.684l6.632 3.316m-6.632-6l6.632-3.316m0 0a3 3 0 105.367-2.684 3 3 0 00-5.367 2.684zm0 9.316a3 3 0 105.368 2.684 3 3 0 00-5.368-2.684z" />
                    </svg>
                  </button>
                  <button
                    type="button"
                    class="z-config-btn h-8 rounded-xl border border-white/12 bg-white/5 hover:border-white/25 hover:bg-white/10 text-slate-300 hover:text-white transition-all text-xs font-semibold cursor-pointer inline-flex items-center justify-center gap-1.5 shrink-0"
                    :title="$t('servers.configure_title')"
                    :aria-label="$t('servers.configure')"
                    @click.stop="openConfigModal(server)"
                  >
                    <svg class="w-3.5 h-3.5 shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                      <path stroke-linecap="round" stroke-linejoin="round" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
                      <circle cx="12" cy="12" r="3" />
                    </svg>
                    <span class="z-config-label">{{ $t('servers.configure') }}</span>
                  </button>
                </div>

                <button
                  v-if="isLaunching(server.address)"
                  type="button"
                  class="z-btn-accent z-cta-btn h-8 px-3.5 rounded-xl text-xs font-bold flex items-center gap-1.5"
                  disabled
                >
                  <span class="inline-block w-3 h-3 border-2 border-accent-ink border-t-transparent rounded-full animate-spin shrink-0" />
                  <span class="truncate">{{ $t('servers.btn_launching') }}</span>
                </button>
                <button
                  v-else-if="gameRunning"
                  type="button"
                  class="z-cta-btn h-8 px-3.5 rounded-xl text-xs font-bold border transition-all cursor-pointer"
                  :class="isThisServerRunning(server.address) ? 'border-rose-500/45 bg-rose-500/15 text-rose-300 hover:bg-rose-500/25' : 'border-white/10 bg-white/5 text-slate-500'"
                  :disabled="!isThisServerRunning(server.address)"
                  @click.stop="stopGame"
                >
                  <span class="truncate">{{ isThisServerRunning(server.address) ? $t('servers.btn_stop') : $t('servers.btn_play') }}</span>
                </button>
                <button
                  v-else
                  type="button"
                  class="z-btn-accent z-cta-btn h-8 px-3.5 rounded-xl text-xs font-bold flex items-center gap-1.5 shadow-sm transition-all cursor-pointer"
                  @click.stop="playServer(server)"
                >
                  <svg class="w-3.5 h-3.5 fill-current shrink-0" viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>
                  <span class="truncate">{{ $t('servers.btn_play') }}</span>
                </button>
              </div>
            </div>
          </div>
        </TransitionGroup>
      </section>

      <!-- ==================== SHELF 2: DISCOVER & RECOMMENDED WORLDS ==================== -->
      <section>
        <div class="z-piece-top flex flex-wrap items-center justify-between gap-3 mb-3.5">
          <div class="flex items-center gap-2.5 flex-wrap">
            <h2 class="z-section text-white font-bold text-sm tracking-wide">
              {{ $t('servers.featured_title') }}
            </h2>
            <button
              v-if="hiddenAddresses.size > 0"
              type="button"
              class="text-[11px] text-slate-400 hover:text-accent-bright transition-colors cursor-pointer"
              @click="resetHiddenDiscovery"
            >
              Restore {{ hiddenAddresses.size }} hidden
            </button>
          </div>

          <!-- Adaptive Category Pills (shown when directory has multiple worlds or user filters) -->
          <div class="flex items-center gap-2 flex-wrap">
            <div v-if="recommended.length > 1 || activeCategory !== 'for_you'" class="z-segmented-track p-1">
              <button
                v-for="cat in SERVER_CATEGORIES"
                :key="cat.id"
                type="button"
                class="z-segmented-pill text-[11px] px-2.5 py-1 cursor-pointer"
                :class="{ active: activeCategory === cat.id }"
                @click="activeCategory = cat.id"
              >
                {{ cat.label }}
              </button>
            </div>
            <div v-if="recommended.length > 2" class="relative w-44">
              <input
                v-model="discoveryQuery"
                type="text"
                placeholder="Filter servers…"
                class="z-input py-1 px-3 text-xs"
              />
            </div>
          </div>
        </div>

        <!-- Ranked Discovery 2-Zone Cards (Simplistic Showcase matching Saved & Offline Cards) -->
        <TransitionGroup
          v-if="rankedRecommended.length > 0"
          name="z-grid-flip"
          tag="div"
          class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,300px),1fr))] gap-4"
        >
          <div
            v-for="(rec, rIdx) in rankedRecommended"
            :key="rec.address"
            class="z-card-stagger group z-card p-0 overflow-hidden flex flex-col transition-all duration-300 hover:border-accent/45 hover:-translate-y-0.5 hover:shadow-[0_14px_30px_-8px_rgba(0,0,0,0.5),0_0_22px_-6px_var(--color-accent-glow)]"
            :style="{ '--z-stagger': rIdx }"
          >
            <!-- Top Zone: Pure Featured Artwork -->
            <div class="relative h-32 w-full overflow-hidden shrink-0 bg-well/80">
              <img
                v-if="serverBanner(rec)"
                :src="serverBanner(rec)"
                class="w-full h-full object-cover transition-transform duration-500 ease-out group-hover:scale-105"
                :alt="rec.name || 'Featured Server Banner'"
                @error="onBannerError(rec.address)"
                @load="(e) => onBannerLoad(e, rec.address)"
              />
              <div
                v-else
                class="w-full h-full flex items-center justify-center relative"
                style="background: radial-gradient(circle at 25% 30%, rgba(var(--color-accent-comma), 0.36), transparent 62%), radial-gradient(circle at 80% 78%, rgba(var(--accent-skew-1-rgb, 45, 212, 191), 0.28), transparent 65%), rgb(var(--color-well-rgb) / 0.9);"
              >
                <span class="text-4xl font-black tracking-tight text-white/15 select-none">
                  {{ (rec.name || rec.address || '?').slice(0, 2).toUpperCase() }}
                </span>
              </div>

              <!-- Top-Left Live Status Pill -->
              <div
                class="absolute top-2.5 left-2.5 inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[10px] font-bold bg-black/55 backdrop-blur-md border tabular-nums"
                :class="statusPillClass(rec.address)"
              >
                <span class="w-1.5 h-1.5 rounded-full" :class="statusDotClass(rec.address)" />
                <span>{{ statusPillLabel(rec.address) }}</span>
              </div>

              <!-- Top-Right Subtle Hide Suggestion Trigger -->
              <button
                type="button"
                class="absolute top-2.5 right-2.5 w-6 h-6 rounded-full bg-black/55 backdrop-blur-md border border-white/15 text-slate-300 hover:text-white opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center text-[10px] cursor-pointer"
                title="Hide suggestion"
                @click.stop="hideDiscoveryServer(rec.address)"
              >
                ✕
              </button>
            </div>

            <!-- Bottom Zone: Clean Frosted Glass Summary & Play CTA -->
            <div class="p-3.5 flex flex-col justify-between gap-3 flex-1">
              <div class="flex items-start gap-3 min-w-0">
                <div class="w-10 h-10 rounded-xl bg-well/75 border border-white/15 overflow-hidden flex items-center justify-center shrink-0">
                  <img
                    v-if="serverIcon(rec)"
                    :src="serverIcon(rec)"
                    class="w-full h-full object-cover"
                    :alt="rec.name || 'Server Icon'"
                    @error="onIconError(rec.address)"
                  />
                  <div
                    v-else
                    class="w-full h-full bg-gradient-to-br from-accent-bright via-accent to-accent-deep text-accent-ink font-black flex items-center justify-center text-base"
                  >
                    {{ (rec.name || rec.address || '?').charAt(0).toUpperCase() }}
                  </div>
                </div>

                <div class="min-w-0 flex-1">
                  <h3 class="text-sm font-bold text-white truncate" :title="rec.name">{{ rec.name }}</h3>
                  <p class="text-[11px] text-slate-400 line-clamp-1 mt-0.5">
                    {{ rec.summary || rec.desc || rec.address }}
                  </p>
                </div>
              </div>

              <!-- Footer -->
              <div class="flex flex-wrap items-center justify-between gap-2 pt-2.5 border-t border-white/10">
                <button
                  type="button"
                  class="px-2.5 py-1.5 rounded-xl border border-white/12 bg-white/5 hover:border-white/25 hover:bg-white/10 text-slate-300 hover:text-white transition-all text-xs font-semibold cursor-pointer whitespace-nowrap"
                  :title="$t('servers.configure_title')"
                  @click="openConfigModal(rec)"
                >
                  {{ $t('servers.configure') }}
                </button>
                <button
                  v-if="isLaunching(rec.address)"
                  type="button"
                  class="z-btn-accent px-4 py-1.5 rounded-xl text-xs font-bold flex items-center gap-1.5 shrink-0 whitespace-nowrap ml-auto"
                  disabled
                >
                  <span class="inline-block w-3 h-3 border-2 border-accent-ink border-t-transparent rounded-full animate-spin shrink-0" />
                  {{ $t('servers.btn_launching') }}
                </button>
                <button
                  v-else-if="gameRunning && isThisServerRunning(rec.address)"
                  type="button"
                  class="px-4 py-1.5 rounded-xl text-xs font-bold border border-rose-500/45 bg-rose-500/15 text-rose-300 hover:bg-rose-500/25 cursor-pointer shrink-0 whitespace-nowrap ml-auto"
                  @click="stopGame"
                >
                  {{ $t('servers.btn_stop') }}
                </button>
                <button
                  v-else
                  type="button"
                  class="z-btn-accent px-4 py-1.5 rounded-xl text-xs font-bold flex items-center gap-1.5 shadow-sm transition-all cursor-pointer shrink-0 whitespace-nowrap ml-auto"
                  :disabled="gameRunning"
                  @click="playRecommended(rec)"
                >
                  <svg class="w-3.5 h-3.5 fill-current shrink-0" viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>
                  {{ $t('servers.btn_play') }}
                </button>
              </div>
            </div>
          </div>
        </TransitionGroup>

        <div v-else class="z-card-stagger z-card p-6 text-center text-xs text-slate-400" style="--z-stagger: 0;">
          No worlds match this filter yet.
        </div>
      </section>
    </div>

    <!-- Add Server & Quick Play Modal -->
    <Transition name="z-stage-overlay">
      <div
        v-if="showAddDialog"
        class="z-modal-backdrop"
        @click.self="closeAddDialog"
      >
        <div class="z-stage-card z-modal-dialog p-6">
          <div class="flex items-center justify-between mb-4">
            <div>
              <h3 class="text-white font-bold text-base">{{ $t('servers.add_dialog_title') }}</h3>
              <p class="text-slate-400 text-xs mt-0.5">
                {{ $t('servers.add_dialog_desc') }}
              </p>
            </div>
            <button
              class="text-slate-400 hover:text-white p-1.5 rounded-xl transition-colors hover:bg-white/10"
              @click="closeAddDialog"
            >
              <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <line x1="18" y1="6" x2="6" y2="18" />
                <line x1="6" y1="6" x2="18" y2="18" />
              </svg>
            </button>
          </div>

          <!-- Discord Rich Presence Deep Link Badge Banner -->
          <div
            v-if="isDeepLinkInvite"
            class="mb-4 p-3 rounded-xl bg-gradient-to-r from-[#5865F2]/25 via-card/60 to-well/80 border border-[#5865F2]/40 flex items-center justify-between gap-3 shadow-md"
          >
            <div class="flex items-center gap-2.5 min-w-0">
              <div class="w-8 h-8 rounded-lg bg-[#5865F2]/20 border border-[#5865F2]/30 flex items-center justify-center text-[#5865F2] shrink-0">
                <svg class="w-4 h-4 fill-current" viewBox="0 0 24 24">
                  <path d="M20.317 4.37a19.791 19.791 0 0 0-4.885-1.515.074.074 0 0 0-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 0 0-5.487 0 12.64 12.64 0 0 0-.617-1.25.077.077 0 0 0-.079-.037A19.736 19.736 0 0 0 3.677 4.37a.07.07 0 0 0-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 0 0 .031.057 19.9 19.9 0 0 0 5.993 3.03.078.078 0 0 0 .084-.028c.462-.63.874-1.295 1.226-1.994.021-.041.001-.09-.041-.106a13.107 13.107 0 0 1-1.872-.892.077.077 0 0 1-.008-.128 10.2 10.2 0 0 0 .372-.292.074.074 0 0 1 .077-.01c3.929 1.793 8.18 1.793 12.061 0a.074.074 0 0 1 .078.01c.12.098.246.198.373.292a.077.077 0 0 1-.006.127 12.299 12.299 0 0 1-1.873.894.077.077 0 0 0-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 0 0 .084.028 19.839 19.839 0 0 0 6.002-3.03.077.077 0 0 0 .032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 0 0-.031-.028zM8.02 15.33c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.956-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.956 2.418-2.157 2.418zm7.975 0c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.955-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.946 2.418-2.157 2.418z" />
                </svg>
              </div>
              <div class="min-w-0">
                <div class="text-xs font-bold text-white flex items-center gap-1.5">
                  <span>{{ $t('servers.discord_invite_title') }}</span>
                  <span class="px-1.5 py-0.2 rounded text-[9px] font-bold bg-[#5865F2]/20 text-indigo-300 border border-[#5865F2]/40">{{ $t('servers.one_click_join') }}</span>
                </div>
                <div class="text-[10px] text-slate-400 truncate">{{ $t('servers.connecting_friend_server') }}</div>
              </div>
            </div>
          </div>

          <!-- Address Input -->
          <div class="mb-4">
            <label class="z-label flex items-center justify-between mb-1">
              <span>{{ $t('servers.server_address_label') }}</span>
              <span class="text-[10px] text-slate-500">{{ $t('servers.server_address_hint') }}</span>
            </label>
            <div class="relative">
              <input
                ref="addressInputRef"
                v-model="newServerAddress"
                class="z-input pr-10 text-sm"
                :placeholder="$t('servers.server_address_placeholder')"
                @input="onAddressInput"
                @keydown.enter.prevent="onEnterKey"
              />
              <div class="absolute right-3 top-1/2 -translate-y-1/2 text-slate-500 pointer-events-none">
                <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
                  <rect x="2" y="2" width="20" height="8" rx="2" ry="2" />
                  <rect x="2" y="14" width="20" height="8" rx="2" ry="2" />
                  <line x1="6" y1="6" x2="6.01" y2="6" />
                  <line x1="6" y1="18" x2="6.01" y2="18" />
                </svg>
              </div>
            </div>
          </div>

          <!-- Live Server Discovery Card -->
          <div
            v-if="probeResult || isProbing"
            class="mb-4 z-well p-4 transition-all"
          >
            <div v-if="isProbing && !probeResult" class="flex items-center gap-3 py-2">
              <div class="w-9 h-9 rounded-xl bg-accent/10 border border-accent/30 flex items-center justify-center text-accent shrink-0 animate-pulse shadow-[0_0_10px_var(--color-accent-glow)]">
                <span class="inline-block w-4 h-4 border-2 border-accent border-t-transparent rounded-full animate-spin" />
              </div>
              <div class="flex-1 min-w-0">
                <div class="text-xs font-bold text-white">{{ $t('servers.connecting_server') }}</div>
                <div class="text-[11px] text-slate-400">{{ $t('servers.reading_title') }}</div>
              </div>
            </div>

            <div v-else-if="probeResult" class="flex flex-col gap-3 overflow-hidden">
              <div
                v-if="probeResult.bannerUrl"
                class="w-full h-20 rounded-xl overflow-hidden border border-white/10 relative -mt-1 shadow-md bg-well"
              >
                <img
                  :src="probeResult.bannerUrl"
                  class="w-full h-full object-cover select-none pointer-events-none"
                  :alt="probeResult.name || 'Server Banner'"
                />
              </div>

              <div class="flex items-center gap-3">
                <div
                  class="w-10 h-10 rounded-xl bg-well border border-white/15 overflow-hidden flex items-center justify-center text-base shrink-0 select-none shadow-[0_0_12px_var(--color-accent-glow)]"
                >
                  <img
                    v-if="probeResult.iconUrl"
                    :src="probeResult.iconUrl"
                    class="w-full h-full object-cover"
                    :alt="probeResult.name || 'Server Icon'"
                  />
                  <div
                    v-else
                    class="w-full h-full bg-gradient-to-br from-accent-bright via-accent to-accent-deep text-accent-ink font-black flex items-center justify-center text-base"
                  >
                    {{ (displayServerName || '?').charAt(0).toUpperCase() }}
                  </div>
                </div>
                <div class="flex-1 min-w-0">
                  <div class="flex items-center gap-1.5">
                    <input
                      v-if="isEditingName"
                      v-model="customServerName"
                      class="z-input py-0.5 px-2 text-xs font-bold text-white border-accent"
                      :placeholder="$t('servers.server_name_placeholder')"
                      @input="nameManuallyEdited = !!customServerName.trim()"
                      @blur="isEditingName = false"
                      @keydown.enter="isEditingName = false"
                    />
                    <div v-else class="text-sm font-bold text-white truncate flex items-center gap-1.5">
                      <span class="truncate">{{ displayServerName }}</span>
                      <button
                        class="text-slate-400 hover:text-accent text-[11px] p-0.5 rounded transition-colors"
                        :title="$t('servers.edit_name_tooltip')"
                        @click="startEditName"
                      >
                        <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                          <path d="M12 20h9" />
                          <path d="M16.5 3.5a2.121 2.121 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z" />
                        </svg>
                      </button>
                    </div>
                  </div>
                  <div class="text-[11px] text-slate-400 truncate mt-0.5">
                    <span v-if="probeResult.isZircon" class="text-accent-bright font-semibold flex items-center gap-1">
                      <span class="w-1.5 h-1.5 rounded-full bg-accent" /> {{ $t('servers.bom_verified') }}
                    </span>
                    <span v-else-if="probeResult.motd" class="truncate">{{ probeResult.motd }}</span>
                    <span v-else class="truncate">{{ probeResult.address }}</span>
                  </div>
                </div>
              </div>

              <div class="flex flex-wrap items-center gap-1.5 pt-2 border-t border-white/10">
                <span
                  v-if="probeResult.isZircon"
                  class="px-2.5 py-0.5 rounded-lg text-[10px] font-bold bg-accent/15 text-accent-bright border border-accent/30 flex items-center gap-1"
                >
                  <svg class="w-2.5 h-2.5 fill-current" viewBox="0 0 24 24">
                    <polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2" />
                  </svg>
                  {{ $t('servers.zircon_modpack') }}
                  <span v-if="probeResult.modCount > 0" class="opacity-90">• {{ probeResult.modCount }} mods</span>
                </span>
                <span
                  v-else
                  class="px-2.5 py-0.5 rounded-lg text-[10px] font-medium bg-well/70 text-slate-400 border border-white/10"
                >
                  {{ $t('servers.standard_server') }}
                </span>

                <span
                  v-if="probeResult.online > 0 || probeResult.pingMs > 0"
                  class="px-2.5 py-0.5 rounded-lg text-[10px] font-semibold bg-emerald-500/15 text-emerald-300 border border-emerald-400/30 flex items-center gap-1 tabular-nums"
                >
                  <span class="w-1.5 h-1.5 rounded-full bg-emerald-400" />
                  {{ probeResult.online }}/{{ probeResult.max }} {{ $t('servers.status.online').toLowerCase() }} • {{ probeResult.pingMs }}ms
                </span>
                <span
                  v-else-if="probeResult.wakeable"
                  class="px-2.5 py-0.5 rounded-lg text-[10px] font-semibold bg-amber-500/15 text-amber-300 border border-amber-400/30 flex items-center gap-1.5"
                >
                  <span class="w-1.5 h-1.5 rounded-full bg-amber-400" /> {{ $t('servers.status_asleep') }}
                </span>
                <span
                  v-else
                  class="px-2.5 py-0.5 rounded-lg text-[10px] font-semibold bg-well/70 text-slate-500 border border-white/10 flex items-center gap-1.5"
                >
                  <span class="w-1.5 h-1.5 rounded-full bg-slate-600" /> {{ $t('servers.status_offline') }}
                </span>

                <span
                  v-if="probeResult.version"
                  class="px-2.5 py-0.5 rounded-lg text-[10px] font-mono bg-well/70 text-slate-400 border border-white/10"
                >
                  {{ probeResult.version }}
                </span>
              </div>
            </div>
          </div>

          <div class="flex items-center justify-between pt-4 border-t border-white/10 mt-2">
            <button
              class="z-btn-ghost text-xs px-4 py-2 rounded-xl font-semibold border border-white/12 hover:border-white/25 hover:text-white"
              @click="closeAddDialog"
            >
              {{ $t('common.cancel') }}
            </button>
            <div class="flex items-center gap-2.5">
              <button
                class="z-btn-secondary text-xs px-4 py-2 font-semibold"
                :disabled="!newServerAddress.trim()"
                @click="saveServerOnly"
              >
                {{ $t('servers.add_to_list') }}
              </button>
              <button
                class="z-btn-accent text-xs font-bold px-5 py-2 flex items-center gap-1.5 shadow-md rounded-xl"
                :disabled="!newServerAddress.trim()"
                @click="addAndPlay"
              >
                <svg class="w-3.5 h-3.5 fill-current" viewBox="0 0 24 24">
                  <path d="M8 5v14l11-7z" />
                </svg>
                {{ $t('servers.add_and_play') }}
              </button>
            </div>
          </div>
        </div>
      </div>
    </Transition>

    <!-- Server Instance Advanced Configuration Modal -->
    <ServerConfigModal
      :server="configModalServer"
      :open="showConfigModal"
      @close="closeConfigModal"
    />

    <!-- Join via Code Modal -->
    <Transition name="z-stage-overlay">
      <div
        v-if="showJoinCodeModal"
        class="z-modal-backdrop"
        @click.self="showJoinCodeModal = false"
      >
        <div class="z-stage-card z-modal-dialog max-w-sm p-6">
          <div class="flex items-center justify-between pb-3 border-b border-white/10 mb-3">
            <h3 class="text-white font-bold text-base">{{ $t('join_by_code.title') }}</h3>
            <button class="text-slate-400 hover:text-white text-lg leading-none" @click="showJoinCodeModal = false">✕</button>
          </div>
          <p class="text-xs text-slate-300 mb-4">
            {{ $t('servers.join_code_desc', { example: 'ZK-8821' }) }}
          </p>

          <div class="mb-4">
            <input
              v-model="joinCodeInput"
              class="z-input text-center text-lg font-mono font-bold tracking-widest uppercase w-full"
              placeholder="ZK-XXXX"
              maxlength="7"
              @keydown.enter="submitJoinCode"
            />
          </div>
          <div class="flex justify-end gap-2.5 pt-3 border-t border-white/10">
            <button class="z-btn-ghost text-xs px-4 py-2 rounded-xl font-semibold" @click="showJoinCodeModal = false">{{ $t('common.cancel') }}</button>
            <button
              class="z-btn-accent text-xs font-bold px-5 py-2 rounded-xl shadow-md"
              :disabled="!joinCodeInput.trim()"
              @click="submitJoinCode"
            >
              {{ $t('servers.connect_and_play') }}
            </button>
          </div>
        </div>
      </div>
    </Transition>

    <!-- Couch Co-Op Modal for Online Servers -->
    <CouchCoopModal
      :is-open="showCouchCoopModal"
      :instance="{ id: couchCoopServer?.address || 'server', name: couchCoopServer?.name || couchCoopServer?.address || 'Online Server' }"
      :server-address="couchCoopServer?.address || ''"
      @close="showCouchCoopModal = false"
    />
  </div>
</template>

<script setup>
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { usePageStagger } from '../lib/useStagger';
const { staggerActive } = usePageStagger();
import ServerConfigModal from '../components/ServerConfigModal.vue';
import CouchCoopModal from '../components/CouchCoopModal.vue';
import {
  api,
  onLanServersChanged,
} from '../lib/api';
import {
  buildLocalPreferenceProfile,
  DEFAULT_RECOMMENDED_SERVERS,
  loadHiddenDiscoveryAddresses,
  rankDiscoveryServers,
  saveHiddenDiscoveryAddresses,
  SERVER_CATEGORIES,
} from '../lib/serverRecommender';

const emit = defineEmits(['launching', 'stopped', 'error', 'request-auth']);

const props = defineProps({
  session: { type: Object, default: null },
  gameStatus: { type: Object, default: null },
  deepLinkAddress: { type: String, default: '' },
  deepLinkServer: { type: Object, default: null },
});

const showLan = computed(() => {
  if (typeof window === 'undefined') return true;
  const p = new URLSearchParams(window.location.search);
  if (p.has('no_lan') || p.get('lan') === '0') return false;
  return true;
});

// Saved & LAN Servers + Local Preference Signals
const servers = ref([]);
const lanServers = ref([]);
const offlineInstances = ref([]);
const launchingAddress = ref(null);
const statusCache = ref({});

// Discovery & Recommendation state
const recommended = ref([...DEFAULT_RECOMMENDED_SERVERS]);
const activeCategory = ref('for_you');
const discoveryQuery = ref('');
const hiddenAddresses = ref(loadHiddenDiscoveryAddresses());

function hideDiscoveryServer(address) {
  if (!address) return;
  const next = new Set(hiddenAddresses.value);
  next.add(String(address).toLowerCase());
  hiddenAddresses.value = next;
  saveHiddenDiscoveryAddresses(next);
}

function resetHiddenDiscovery() {
  hiddenAddresses.value = new Set();
  saveHiddenDiscoveryAddresses(hiddenAddresses.value);
}

const localProfile = computed(() =>
  buildLocalPreferenceProfile(offlineInstances.value, servers.value)
);

const rankedRecommended = computed(() =>
  rankDiscoveryServers({
    candidates: recommended.value,
    savedServers: servers.value,
    statusCache: statusCache.value,
    profile: localProfile.value,
    category: activeCategory.value,
    query: discoveryQuery.value,
    hiddenAddresses: hiddenAddresses.value,
  })
);

async function refreshLanServers() {
  if (!showLan.value) {
    lanServers.value = [];
    return;
  }
  try {
    const list = await api.getDiscoveredLanServers();
    lanServers.value = Array.isArray(list) ? list : [];
  } catch {
    lanServers.value = [];
  }
}

async function onJoinLanServer(lanServer) {
  const hostLabel = lanServer.hostUsername
    ? `${lanServer.hostUsername}'s World`
    : (lanServer.motd || 'Local LAN Game');
  await playServer({
    name: hostLabel,
    address: lanServer.address,
    useHttps: false,
  });
}

// Join via Code state
const showJoinCodeModal = ref(false);
const joinCodeInput = ref('');

async function submitJoinCode() {
  const code = joinCodeInput.value.trim().toUpperCase();
  if (!code) return;
  showJoinCodeModal.value = false;
  window.dispatchEvent(
    new CustomEvent('zircon-status', { detail: `Connecting to Co-Op host (${code})… Synchronizing BOM modpack.` })
  );
  newServerAddress.value = '127.0.0.1:25565';
  customServerName.value = `Friend's Co-Op (${code})`;
  await addAndPlay();
}

// Add Server dialog state
const showAddDialog = ref(false);
const isDeepLinkInvite = ref(false);
const addressInputRef = ref(null);
const newServerAddress = ref('');
const customServerName = ref('');
const nameManuallyEdited = ref(false);
const isEditingName = ref(false);
const copiedShareAddr = ref('');

async function copyShareLink(server) {
  const raw = (server?.address || '').trim().replace(/^https?:\/\//i, '').replace(/^zircon:\/\/join\//i, '');
  if (!raw) return;
  const link = `${server.useHttps ? 'https' : 'http'}://${raw}`;
  let ok = false;
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(link);
      ok = true;
    }
  } catch {
    // Fallback below
  }
  if (!ok) {
    try {
      const ta = document.createElement('textarea');
      ta.value = link;
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      ok = document.execCommand('copy');
      document.body.removeChild(ta);
    } catch {
      ok = false;
    }
  }
  if (ok) {
    copiedShareAddr.value = server.address;
    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Copied share link: ${link}` }));
    setTimeout(() => {
      if (copiedShareAddr.value === server.address) copiedShareAddr.value = '';
    }, 2000);
  }
}
const probeResult = ref(null);
const isProbing = ref(false);
let probeTimer = null;
let unlistenLan = null;
let pingInterval = null;

// Server Configuration & Couch Co-Op Modals
const configModalServer = ref(null);
const showConfigModal = ref(false);
const couchCoopServer = ref(null);
const showCouchCoopModal = ref(false);

function openCouchCoop(server) {
  couchCoopServer.value = server;
  showCouchCoopModal.value = true;
}

function openConfigModal(server) {
  configModalServer.value = server;
  if (showConfigModal.value) {
    showConfigModal.value = false;
    nextTick(() => {
      showConfigModal.value = true;
    });
  } else {
    showConfigModal.value = true;
  }
}

function closeConfigModal() {
  showConfigModal.value = false;
}

async function loadFeaturedServers() {
  try {
    const res = await fetch('https://cdn.zirconmc.net/manifests/featured_servers.json', {
      signal: AbortSignal.timeout(3000),
    });
    if (res.ok) {
      const data = await res.json();
      if (Array.isArray(data) && data.length > 0) {
        recommended.value = data;
      }
    }
  } catch {
    recommended.value = [...DEFAULT_RECOMMENDED_SERVERS];
  }
}

const gameRunning = computed(() => !!props.gameStatus?.running);

onMounted(async () => {
  await Promise.all([
    refreshServers(),
    refreshLanServers(),
    loadFeaturedServers(),
    api.listOfflineInstances().then((list) => {
      offlineInstances.value = Array.isArray(list) ? list : [];
    }).catch(() => {}),
  ]);
  refreshAllStatuses(true);

  pingInterval = setInterval(() => {
    refreshAllStatuses(false);
  }, 30_000);

  try {
    unlistenLan = await onLanServersChanged((updatedList) => {
      if (Array.isArray(updatedList)) {
        lanServers.value = updatedList;
      }
    });
  } catch (err) {
    console.warn('LAN discovery listener unavailable:', err);
  }
});

watch(
  () => [props.deepLinkAddress, props.deepLinkServer],
  ([newAddr, newServer]) => {
    const addr = (newServer && newServer.address) || newAddr;
    if (addr && typeof addr === 'string' && addr.trim()) {
      openAddDialog(addr.trim(), true);
      if (newServer && newServer.name) {
        customServerName.value = newServer.name;
        isEditingName.value = true;
      }
    }
  },
  { immediate: true }
);

onBeforeUnmount(() => {
  if (pingInterval) clearInterval(pingInterval);
  if (probeTimer) clearTimeout(probeTimer);
  if (typeof unlistenLan === 'function') unlistenLan();
});

async function refreshServers() {
  try {
    servers.value = await api.getServers();
  } catch (err) {
    console.warn('Failed to load servers:', err);
    servers.value = [];
  }
  refreshAllStatuses(false);
}

function refreshAllStatuses(isInitial = false) {
  const pinged = new Set();
  for (const s of servers.value) {
    if (!s?.address) continue;
    pinged.add(s.address.toLowerCase());
    pingOne(s.address, s.useHttps, isInitial);
  }
  // Cap discovery pings cleanly so large cloud catalogs don't stampede home networks
  for (const r of (recommended.value || []).slice(0, 12)) {
    if (!r?.address) continue;
    if (pinged.has(r.address.toLowerCase())) continue;
    pinged.add(r.address.toLowerCase());
    pingOne(r.address, r.useHttps ?? true, isInitial);
  }
}

async function pingOne(address, useHttps = false, isInitial = false) {
  if (isInitial && !statusCache.value[address]) {
    statusCache.value[address] = { state: 'checking' };
  }
  try {
    const res = await api.pingServer(address, useHttps);
    if (!res) {
      const prev = statusCache.value[address];
      if (!prev || prev.state !== 'offline') {
        statusCache.value[address] = { state: 'offline' };
      }
      return;
    }
    const isOnline =
      res.ready === true ||
      (res.running === true && !res.waking) ||
      (res.running == null && (res.pingMs > 0 || res.online > 0));
    const isWaking = res.waking && !isOnline;
    const next = {
      state: isWaking ? 'waking' : (isOnline ? 'online' : (res.wakeable ? 'asleep' : 'offline')),
      online: res.online ?? 0,
      max: res.max ?? 0,
      pingMs: res.pingMs ?? 0,
      iconUrl: res.iconUrl || null,
      bannerUrl: res.bannerUrl || null,
      bannerIsAnimated: !!res.bannerIsAnimated,
    };
    const prev = statusCache.value[address];
    if (prev?.bannerUrl !== next.bannerUrl) {
      delete failedBanners.value[address];
      delete bannerTypes.value[address];
    }
    if (prev?.iconUrl !== next.iconUrl) {
      delete failedIcons.value[address];
    }
    if (
      !prev ||
      prev.state !== next.state ||
      prev.online !== next.online ||
      prev.max !== next.max ||
      prev.pingMs !== next.pingMs ||
      prev.iconUrl !== next.iconUrl ||
      prev.bannerUrl !== next.bannerUrl ||
      prev.bannerIsAnimated !== next.bannerIsAnimated
    ) {
      statusCache.value[address] = next;
    }
  } catch {
    const prev = statusCache.value[address];
    if (!prev || prev.state !== 'offline') {
      statusCache.value[address] = { state: 'offline' };
    }
  }
}

function statusView(address) {
  return statusCache.value[address] || { state: 'offline' };
}

function statusPillLabel(address) {
  const s = statusView(address);
  if (s.state === 'checking') return 'Checking…';
  if (s.state === 'waking') return 'Waking…';
  if (s.state === 'asleep') return 'Asleep';
  if (s.state === 'online') {
    const count = `${s.online ?? 0}/${s.max ?? 0}`;
    return s.pingMs > 0 ? `${count} · ${s.pingMs}ms` : count;
  }
  return 'Offline';
}

function statusPillClass(address) {
  const s = statusView(address);
  if (s.state === 'online') return 'border-emerald-400/45 text-emerald-300';
  if (s.state === 'waking' || s.state === 'asleep') return 'border-amber-400/45 text-amber-300';
  if (s.state === 'checking') return 'border-accent/40 text-accent-bright';
  return 'border-white/15 text-slate-400';
}

function statusDotClass(address) {
  const s = statusView(address);
  if (s.state === 'online') return 'bg-emerald-400';
  if (s.state === 'waking') return 'bg-amber-400 animate-ping';
  if (s.state === 'asleep') return 'bg-amber-400';
  if (s.state === 'checking') return 'bg-accent-bright animate-ping';
  return 'bg-slate-500';
}

const failedBanners = ref({});
const failedIcons = ref({});
const bannerTypes = ref({});

function onBannerLoad(event, address) {
  const img = event?.target;
  if (img && img.naturalWidth && img.naturalHeight) {
    const ratio = img.naturalWidth / img.naturalHeight;
    bannerTypes.value[address] = ratio > 2.8 ? 'banner' : 'hero';
  }
}

function resolveAssetUrl(url, server) {
  if (!url || typeof url !== 'string') return null;
  if (url.startsWith('http://') || url.startsWith('https://') || url.startsWith('data:') || url.startsWith('/')) return url;
  const isHttps = server?.useHttps ?? false;
  const cleanAddr = (server?.address || '').trim().replace(/^https?:\/\//i, '');
  if (!cleanAddr) return url;
  const proto = isHttps ? 'https://' : 'http://';
  const prefix = url.startsWith('/') ? '' : '/';
  return `${proto}${cleanAddr}${prefix}${url}`;
}

function serverBanner(server) {
  if (failedBanners.value[server.address]) return null;
  const raw = statusCache.value[server.address]?.bannerUrl || server.bannerUrl || null;
  return resolveAssetUrl(raw, server);
}

function serverIcon(server) {
  if (failedIcons.value[server.address]) return null;
  const raw = statusCache.value[server.address]?.iconUrl || server.iconUrl || null;
  return resolveAssetUrl(raw, server);
}

function onBannerError(address) {
  failedBanners.value[address] = true;
}

function onIconError(address) {
  failedIcons.value[address] = true;
}

function isLaunching(address) {
  return launchingAddress.value === address;
}

function isThisServerRunning(address) {
  return (
    props.gameStatus?.running &&
    props.gameStatus?.serverAddress?.toLowerCase() === address.toLowerCase()
  );
}

async function playServer(server) {
  if (!props.session) {
    emit('request-auth', {
      title: `Sign in to Play ${server.name || 'Server'}`,
      reason: 'Mojang requires an authenticated Minecraft Java Edition account to verify game ownership and connect to multiplayer servers.',
      action: () => playServer(server),
    });
    return;
  }
  if (launchingAddress.value) return;
  launchingAddress.value = server.address;
  emit('launching', {
    ...server,
    bannerUrl: serverBanner(server),
    iconUrl: serverIcon(server),
  });
  try {
    await api.launchServer(server.address, {
      name: server.name,
      useHttps: server.useHttps,
    });
  } catch (err) {
    const errMsg = typeof err === 'string' ? err : (err?.message || String(err));
    if (!errMsg.toLowerCase().includes('cancelled')) {
      console.error('Launch failed:', err);
      emit('error', errMsg);
      window.dispatchEvent(
        new CustomEvent('zircon-status', { detail: `Launch error: ${errMsg}` })
      );
    }
  } finally {
    launchingAddress.value = null;
  }
}

async function playRecommended(rec) {
  const isHttps = rec.useHttps ?? true;
  const existing = servers.value.find(
    (s) => s.address.toLowerCase() === rec.address.toLowerCase()
  );
  if (!existing) {
    try {
      await api.addServer({ name: rec.name, address: rec.address, useHttps: isHttps });
      await refreshServers();
    } catch (err) {
      console.warn('Failed to save recommended server:', err);
    }
  }
  await playServer({ name: rec.name, address: rec.address, useHttps: isHttps });
}

async function stopGame() {
  try {
    await api.stopGame();
    emit('stopped');
  } catch (err) {
    console.warn('Failed to stop game:', err);
  }
}

async function removeServer(server) {
  try {
    await api.deleteServer(server.address);
    await refreshServers();
  } catch (err) {
    console.error('Failed to remove server:', err);
  }
}

// Add Server Dialog logic
function openAddDialog(initialAddress = '', fromDeepLink = false) {
  isDeepLinkInvite.value = !!fromDeepLink;
  newServerAddress.value = typeof initialAddress === 'string' ? initialAddress : '';
  customServerName.value = '';
  nameManuallyEdited.value = false;
  isEditingName.value = false;
  probeResult.value = null;
  isProbing.value = false;
  showAddDialog.value = true;
  nextTick(() => {
    addressInputRef.value?.focus();
    if (newServerAddress.value) {
      onAddressInput();
    }
  });
}

function closeAddDialog() {
  showAddDialog.value = false;
  isDeepLinkInvite.value = false;
  if (probeTimer) clearTimeout(probeTimer);
}

const displayServerName = computed(() => {
  if (customServerName.value.trim()) return customServerName.value.trim();
  if (probeResult.value?.name) return probeResult.value.name;
  if (newServerAddress.value.trim()) return newServerAddress.value.trim();
  return 'New Server';
});

function onAddressInput() {
  if (probeTimer) clearTimeout(probeTimer);
  const addr = newServerAddress.value.trim();
  if (!addr || addr.length < 3) {
    probeResult.value = null;
    isProbing.value = false;
    return;
  }
  isProbing.value = true;
  probeTimer = setTimeout(async () => {
    try {
      const res = await api.probeServer(addr);
      probeResult.value = res;
      if (!nameManuallyEdited.value) {
        customServerName.value = res.name || '';
      }
    } catch {
      probeResult.value = {
        name: addr,
        address: addr,
        isZircon: false,
        useHttps: false,
        online: 0,
        max: 0,
        pingMs: 0,
      };
    } finally {
      isProbing.value = false;
    }
  }, 400);
}

function startEditName() {
  isEditingName.value = true;
}

function onEnterKey() {
  if (newServerAddress.value.trim()) {
    addAndPlay();
  }
}

async function saveServerOnly() {
  const addr = newServerAddress.value.trim();
  if (!addr) return;
  const name = displayServerName.value;
  const useHttps = !!probeResult.value?.useHttps;
  const iconUrl = probeResult.value?.iconUrl || null;
  const bannerUrl = probeResult.value?.bannerUrl || null;
  const bannerIsAnimated = !!probeResult.value?.bannerIsAnimated;
  try {
    await api.addServer({ name, address: addr, useHttps, iconUrl, bannerUrl, bannerIsAnimated });
    await refreshServers();
    closeAddDialog();
  } catch (err) {
    console.error('Failed to add server:', err);
  }
}

async function addAndPlay() {
  const addr = newServerAddress.value.trim();
  if (!addr) return;
  const name = displayServerName.value;
  const useHttps = !!probeResult.value?.useHttps;
  const iconUrl = probeResult.value?.iconUrl || null;
  const bannerUrl = probeResult.value?.bannerUrl || null;
  const bannerIsAnimated = !!probeResult.value?.bannerIsAnimated;
  try {
    await api.addServer({ name, address: addr, useHttps, iconUrl, bannerUrl, bannerIsAnimated });
    await refreshServers();
    closeAddDialog();
    await playServer({ name, address: addr, useHttps, iconUrl, bannerUrl, bannerIsAnimated });
  } catch (err) {
    console.error('Failed to add and play server:', err);
  }
}
</script>

<style scoped>
@keyframes zHeroEntrance {
  from {
    opacity: 0;
    transform: translate3d(0, 10px, 0);
  }
  to {
    opacity: 1;
    transform: translate3d(0, 0, 0);
  }
}

@keyframes zHeroMagicSweep {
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

@keyframes zHeroAuraPulse {
  0%,
  100% {
    opacity: 0.55;
    filter: blur(9px);
  }
  50% {
    opacity: 0.9;
    filter: blur(13px);
  }
}

.z-server-card {
  container-type: inline-size;
}

.z-card-footer {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  align-items: center;
  gap: 0.5rem;
}

.z-cta-btn {
  justify-self: end;
  max-width: 100%;
  min-width: 0;
  white-space: nowrap;
}

.z-config-btn {
  width: 2rem;
  padding: 0;
}

.z-config-label {
  display: none;
}

@container (min-width: 340px) {
  .z-config-btn {
    width: auto;
    padding: 0 0.625rem;
  }

  .z-config-label {
    display: inline;
    white-space: nowrap;
  }
}

.z-hero-entrance {
  animation: zHeroEntrance 0.55s cubic-bezier(0.16, 1, 0.3, 1) both;
}

.z-magic-title {
  position: relative;
  display: inline-block;
  max-width: 100%;
  z-index: 1;
  color: #ffffff;
  text-shadow: 0 2px 14px rgba(0, 0, 0, 0.45);
}

/* Soft animated enchanted bloom behind crisp solid text (no hard outline) */
.z-magic-title::before {
  content: attr(data-text);
  position: absolute;
  inset: 0;
  z-index: -1;
  pointer-events: none;
  background: linear-gradient(
    105deg,
    var(--color-accent-bright, #5adfd5) 0%,
    rgb(var(--accent-skew-1-rgb, 45 212 191)) 32%,
    #ffffff 50%,
    rgb(var(--accent-skew-2-rgb, 99 102 241)) 70%,
    var(--color-accent-bright, #5adfd5) 100%
  );
  background-size: 240% auto;
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
  animation:
    zHeroMagicSweep 6.5s ease-in-out infinite,
    zHeroAuraPulse 4.2s ease-in-out infinite;
}
</style>

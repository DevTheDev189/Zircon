<template>
  <div class="relative h-full flex flex-col bg-bg text-text overflow-hidden">
    <!-- Full-Window Animated Background & Wallpaper Engine Layer -->
    <ZirconBackground :game-running="Boolean(gameStatus?.running)" />
    <!-- Contextual Microsoft sign-in modal (deferred authentication) -->
    <LoginOverlay
      :visible="showLoginModal"
      :title="loginModalTitle"
      :reason="loginModalReason"
      :can-dismiss="true"
      @close="onLoginModalClose"
      @logged-in="onLoggedIn"
    />
    <!-- First-Login Onboarding Instance Migration Welcome Dialog -->
    <OnboardingWelcomeModal
      :open="showOnboardingWelcomeModal"
      :session="session"
      :avatar-url="avatarUrl"
      :scan-results="onboardingScanResults"
      @review="onReviewOnboardingMigration"
      @skip="showOnboardingWelcomeModal = false"
    />
    <!-- Top-Level Launcher Migration Modal -->
    <LauncherMigrationModal
      :open="showAppMigrationModal"
      :initial-scan-results="onboardingScanResults"
      @close="showAppMigrationModal = false"
      @imported="onAppInstancesMigrated"
    />
    <!-- Active Minecraft launch lifecycle modal -->
    <LaunchOverlay
      :visible="launchModalActive"
      :status="statusText || ''"
      :progress="progress ?? null"
      :running="Boolean(gameStatus?.running)"
      :game-label="gameStatus?.label || ''"
      :error="launchError"
      :server="launchingServer"
      :shader-prompt="shaderPrompt"
      :server-packs-prompt="serverPacksPrompt"
      @shader-choice="onShaderChoice"
      @server-packs-choice="onServerPacksChoice"
      @close="onLaunchOverlayClose"
      @open-skins="onOpenSkinsFromLaunch"
    ></LaunchOverlay>
    <!-- Automatic Crash Diagnostics Modal -->
    <CrashReportModal
      :is-open="showCrashReportModal"
      :crash-data="crashReportData"
      @close="showCrashReportModal = false"
    />
    <!-- Zircon End User License Agreement (EULA) Modal -->
    <EulaModal
      :is-open="showEulaModal"
      @close="showEulaModal = false"
    />
    <!-- Global Glassmorphic Confirmation Modal -->
    <ConfirmModal />

    <div class="z-workspace-shell relative z-10 flex flex-1 min-h-0" :class="{ 'is-parted': workspaceParted }">
      <!-- Sidebar (Translucent Frosted Glass over Ambient Canvas) -->
      <aside
        class="z-workspace-pane-left relative z-10 w-[230px] min-w-[230px] flex flex-col border-r border-white/10 bg-sidebar/55 backdrop-blur-2xl py-0"
      >
        <div class="px-4 pt-5 pb-5">
          <img
            :src="zirconTitle"
            alt="Zircon"
            class="h-9 w-auto select-none drop-shadow-[0_0_12px_var(--color-accent-glow)]"
            draggable="false"
          />
          <div class="text-slate-500 text-[9px] tracking-[0.25em] font-bold mt-1.5 uppercase">LAUNCHER</div>
        </div>

        <nav class="px-3 flex flex-col gap-1.5">
          <button
            v-for="item in navItems"
            :key="item.key"
            class="relative flex items-center gap-2.5 text-left px-3.5 py-2.5 rounded-xl text-[13px] font-semibold transition-all duration-200"
            :class="
              view === item.key
                ? 'z-nav-active text-white font-bold'
                : 'text-slate-400 hover:text-white hover:bg-white/5 border border-transparent'
            "
            @click="view = item.key"
          >
            <span
              class="absolute left-0 top-1/2 -translate-y-1/2 w-[3px] rounded-full bg-accent shadow-[0_0_8px_var(--color-accent)] transition-all duration-300 ease-out"
              :class="view === item.key ? 'h-5 opacity-100 scale-y-100' : 'h-0 opacity-0 scale-y-50'"
            ></span>
            <svg
              class="w-[17px] h-[17px] shrink-0"
              :class="view === item.key ? 'text-accent' : 'text-slate-400'"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="1.8"
              stroke-linecap="round"
              stroke-linejoin="round"
            >
              <path v-for="(d, i) in item.icon" :key="i" :d="d" />
            </svg>
            <span class="flex-1 truncate">{{ $t('nav.' + (item.key === 'offline' ? 'instances' : item.key)) || item.label }}</span>
            <span
              v-if="item.key === 'mission_control' && gameStatus?.running"
              class="px-1.5 py-0.5 rounded-md text-[9px] font-bold bg-emerald-500/20 text-emerald-300 border border-emerald-500/40 animate-pulse font-mono shrink-0 shadow-[0_0_6px_rgba(16,185,129,0.3)]"
            >
              LIVE
            </span>
          </button>
        </nav>

        <div class="px-3 mt-2.5">
          <ZDiscordPill class="w-full justify-between" />
        </div>

        <div class="flex-1"></div>

        <!-- User card & Account Switcher Popover -->
        <div class="px-3 pb-4 relative user-account-switcher-container">
          <div
            class="z-card flex items-center gap-2.5 p-2.5 transition-all hover:border-accent/40 cursor-pointer"
            @click="session ? (showAccountSwitcher = !showAccountSwitcher) : triggerLoginModal()"
            :title="session ? 'Account Switcher' : 'Sign in with Microsoft'"
          >
            <!-- Authenticated 3D Isometric Head Avatar -->
            <img
              v-if="session && avatarUrl"
              :src="avatarUrl"
              class="w-9 h-9 object-contain shrink-0 drop-shadow-[0_2px_6px_rgba(0,0,0,0.55)]"
              alt="avatar"
            />
            <!-- Guest Clean Vector Avatar -->
            <div
              v-else
              class="w-8 h-8 rounded-lg bg-[#1a232f] border border-slate-700/80 flex items-center justify-center text-slate-400 shrink-0"
            >
              <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2" />
                <circle cx="12" cy="7" r="4" />
              </svg>
            </div>
            <div class="flex-1 min-w-0">
              <div class="text-xs font-bold text-white truncate flex items-center gap-1.5">
                <span class="truncate">{{ session?.username || $t('auth.guest_title') }}</span>
                <span
                  v-if="!session"
                  class="px-1.5 py-0.2 rounded text-[8px] font-mono font-bold tracking-wider uppercase bg-accent/15 text-accent-bright border border-accent/30 shrink-0"
                >
                  {{ $t('auth.guest_badge') }}
                </span>
              </div>
              <div class="text-[10px] text-accent font-mono flex items-center gap-1 truncate">
                <span v-if="session">Microsoft</span>
                <span v-else class="text-slate-400 hover:text-cyan-300 transition-colors">{{ $t('auth.guest_subtitle') }}</span>
                <span v-if="session && accounts.length > 1" class="text-slate-400">({{ accounts.length }})</span>
              </div>
            </div>
            <svg
              v-if="session"
              class="w-3.5 h-3.5 text-slate-400 transition-transform"
              :class="{ 'rotate-180': showAccountSwitcher }"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
            >
              <polyline points="6 9 12 15 18 9"></polyline>
            </svg>
          </div>

          <!-- Account Switcher Popover (centered directly above account bar) -->
          <transition name="dropdown-pop">
            <div
              v-if="showAccountSwitcher && session"
              class="z-popover-glass absolute bottom-full inset-x-3 mb-2 rounded-2xl p-2 z-50 origin-bottom"
            >
              <div class="text-[10px] font-bold uppercase tracking-wider text-accent-bright/85 font-mono px-2 py-1 flex items-center justify-between">
                <span>Saved Accounts</span>
                <button
                  type="button"
                  class="text-accent-bright hover:text-white font-bold flex items-center gap-1 cursor-pointer transition-colors"
                  @click="addAccount"
                  title="Sign in with another Microsoft account"
                >
                  <span>+ Add</span>
                </button>
              </div>

              <div class="flex flex-col gap-1 max-h-48 overflow-y-auto pr-0.5 mt-1">
                <div
                  v-for="acc in accounts"
                  :key="acc.uuid"
                  class="flex items-center gap-2 px-2 py-1.5 rounded-xl cursor-pointer transition-all group border"
                  :class="acc.uuid === session?.uuid ? 'bg-accent/15 border-accent/35 text-white' : 'border-transparent hover:bg-white/10 hover:border-white/15 text-slate-300'"
                  @click="switchAccount(acc.uuid)"
                >
                  <div class="w-6 h-6 rounded-lg bg-well/80 border border-white/15 flex items-center justify-center font-bold text-[10px] text-accent-bright overflow-hidden shrink-0">
                    {{ acc.username.charAt(0).toUpperCase() }}
                  </div>
                  <div class="flex-1 min-w-0">
                    <div class="text-xs font-semibold text-white truncate">{{ acc.username }}</div>
                  </div>
                  <span v-if="acc.uuid === session?.uuid" class="text-accent-bright text-xs font-bold shrink-0">✓</span>
                  <button
                    v-if="accounts.length > 1"
                    type="button"
                    class="opacity-0 group-hover:opacity-100 text-slate-400 hover:text-rose-400 p-1 text-xs transition cursor-pointer"
                    title="Remove account"
                    @click.stop="removeAccount(acc.uuid)"
                  >
                    ✕
                  </button>
                </div>
              </div>

              <div class="mt-2 pt-2 border-t border-white/10 flex items-center justify-between px-2">
                <button
                  type="button"
                  class="text-[11px] font-semibold text-slate-400 hover:text-rose-400 transition-colors cursor-pointer"
                  @click="onLogout"
                >
                  Sign out
                </button>
              </div>
            </div>
          </transition>
        </div>
      </aside>


      <!-- Main view over ambient backdrop (kept free of opaque fill so glass cards blur live) -->
      <main
        class="z-workspace-pane-right relative flex-1 min-w-0 flex flex-col bg-transparent overflow-hidden"
      >
        <!-- Non-intrusive Explorer Mode Welcome Banner -->
        <div
          v-if="!session && !explorerBannerDismissed && !authChecking"
          class="relative z-20 mx-5 mt-4 px-4 py-2.5 rounded-2xl bg-accent/10 border border-accent/30 flex items-center justify-between gap-3 shadow-lg shadow-black/20 backdrop-blur-md animate-in fade-in duration-200"
        >
          <div class="flex items-center gap-2.5 min-w-0">
            <div class="w-6 h-6 rounded-lg bg-accent/20 border border-accent/40 flex items-center justify-center text-accent-bright shrink-0">
              <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <circle cx="12" cy="12" r="10" />
                <line x1="12" y1="16" x2="12" y2="12" />
                <line x1="12" y1="8" x2="12.01" y2="8" />
              </svg>
            </div>
            <div class="text-xs text-slate-200 truncate">
              <span class="font-bold text-accent-bright mr-1.5">{{ $t('auth.explorer_banner_title') }}:</span>
              <span class="text-slate-300">{{ $t('auth.explorer_banner_desc') }}</span>
            </div>
          </div>
          <div class="flex items-center gap-2 shrink-0">
            <button
              type="button"
              class="z-btn-accent text-xs font-bold px-3 py-1 rounded-xl shadow-sm cursor-pointer"
              @click="triggerLoginModal()"
            >
              {{ $t('auth.sign_in_title') }}
            </button>
            <button
              type="button"
              class="text-slate-400 hover:text-white p-1 rounded-lg hover:bg-white/10 transition-colors cursor-pointer"
              title="Dismiss"
              @click="dismissExplorerBanner"
            >
              <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <line x1="18" y1="6" x2="6" y2="18" />
                <line x1="6" y1="6" x2="18" y2="18" />
              </svg>
            </button>
          </div>
        </div>

        <!-- First-Run Telemetry Disclosure Banner -->
        <div
          v-if="!telemetryBannerDismissed"
          class="relative z-20 mx-5 mt-3 px-4 py-2.5 rounded-2xl bg-slate-900/75 border border-slate-700/60 flex items-center justify-between gap-3 shadow-lg shadow-black/20 backdrop-blur-md animate-in fade-in duration-200"
        >
          <div class="flex items-center gap-2.5 min-w-0">
            <div class="w-6 h-6 rounded-lg bg-accent/15 border border-accent/40 flex items-center justify-center text-accent-bright shrink-0">
              <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
              </svg>
            </div>
            <div class="text-xs text-slate-200 truncate">
              Help improve Zircon by sharing anonymous crash reports and basic hardware info (no personal data or IPs).
              <a
                href="https://zirconmc.net/privacy"
                target="_blank"
                rel="noopener noreferrer"
                class="text-accent-bright hover:underline ml-1"
              >Privacy Policy</a>
            </div>
          </div>
          <div class="flex items-center gap-2 shrink-0">
            <button
              type="button"
              class="z-btn-accent text-xs font-bold px-3 py-1 rounded-xl shadow-sm cursor-pointer"
              @click="acceptTelemetryBanner"
            >
              Share Anonymous Data
            </button>
            <button
              type="button"
              class="px-2.5 py-1 rounded-xl text-xs font-medium text-slate-300 bg-white/5 hover:bg-white/10 border border-white/10 transition-colors cursor-pointer"
              @click="declineTelemetryBanner"
            >
              No Thanks
            </button>
            <button
              type="button"
              class="px-2.5 py-1 rounded-xl text-xs font-medium text-slate-400 hover:text-white bg-transparent hover:bg-white/5 transition-colors cursor-pointer"
              @click="openTelemetrySettings"
            >
              Settings
            </button>
          </div>
        </div>

        <div class="relative z-10 flex-1 min-h-0 overflow-hidden">
          <ServersView
            v-if="mountedViews.servers"
            v-show="isViewVisible('servers')"
            class="z-view-stage"
            :class="viewStageClass('servers')"
            :session="session"
            :game-status="gameStatus"
            :deep-link-address="deepLinkAddress"
            :deep-link-server="deepLinkServer"
            @launching="onLaunching"
            @stopped="onStopped"
            @error="onLaunchError"
            @request-auth="onRequestAuth"
          />
          <OfflineView
            v-if="mountedViews.offline"
            v-show="isViewVisible('offline')"
            class="z-view-stage"
            :class="viewStageClass('offline')"
            :session="session"
            :deep-link-code="deepLinkCode"
            @launching="onLaunching"
            @stopped="onStopped"
            @error="onLaunchError"
            @request-auth="onRequestAuth"
          />
          <MissionControlView
            v-if="mountedViews.mission_control"
            v-show="isViewVisible('mission_control')"
            class="z-view-stage"
            :class="viewStageClass('mission_control')"
            :game-status="gameStatus"
            :session="session"
            @stopped="onStopped"
          />
          <SkinsView
            v-if="mountedViews.skins"
            v-show="isViewVisible('skins')"
            class="z-view-stage"
            :class="viewStageClass('skins')"
            :session="session"
            @request-auth="onRequestAuth"
          />
          <SettingsView
            v-if="mountedViews.settings"
            v-show="isViewVisible('settings')"
            class="z-view-stage"
            :class="viewStageClass('settings')"
          />
        </div>
        <StatusBar
          :status="statusText"
          :progress="progress"
          :busy="busy"
        />
      </main>
    </div>

    <!-- Host-key rotation dialog (TOFU): the server presents a different
         Ed25519 key than the one pinned on first contact. -->
    <Transition name="z-stage-overlay">
      <div
        v-if="keyPrompt"
        class="z-modal-backdrop z-40"
        @click.self="respondKeyPrompt(false)"
      >
        <div class="z-stage-card z-modal-dialog max-w-[480px] p-6 border-rose-500/40">
          <h3 class="font-bold text-base mb-1 text-rose-400">Server identity changed!</h3>
          <p class="text-slate-300 text-sm mb-3">
            <span class="text-rose-400 font-semibold">{{ keyPrompt.serverAddress }}</span>
            is presenting a <span class="text-white font-semibold">new security key</span>.
            This happens after a server reinstall — or when the server was
            replaced or is being intercepted.
          </p>
          <div class="z-well rounded-xl p-3.5 mb-4 font-mono text-[11px] leading-relaxed break-all">
            <div class="text-slate-400 mb-0.5 font-sans font-semibold text-xs">Previous key:</div>
            <div class="text-slate-300">{{ keyPrompt.oldFingerprint }}</div>
            <div class="text-slate-400 mt-2.5 mb-0.5 font-sans font-semibold text-xs">New key:</div>
            <div class="text-rose-400 font-bold">{{ keyPrompt.newFingerprint }}</div>
          </div>
          <p class="text-slate-400 text-xs mb-4">
            Only trust the new key if you know the server was legitimately
            reinstalled. Rejecting cancels the launch.
          </p>
          <div class="flex justify-end gap-2.5 pt-4 border-t border-white/10">
            <button class="z-btn-ghost text-xs px-4 py-2 rounded-xl font-semibold border border-white/15 hover:text-white" @click="respondKeyPrompt(false)">Reject</button>
            <button class="z-btn-danger text-xs font-bold px-5 py-2 rounded-xl shadow-md hover:shadow-rose-500/25" @click="respondKeyPrompt(true)">Trust New Key</button>
          </div>
        </div>
      </div>
    </Transition>

    <ZirkyChatWidget
      :enabled="zirkyEnabled"
      :configured="zirkyConfigured"
      :context-label="`Launcher · ${activeTab || 'servers'}`"
      :sessions="zirkySessions"
      :on-save-session="saveLauncherZirkySession"
      :on-delete-session="deleteLauncherZirkySession"
      :on-send="handleZirkyChat"
      @open-settings="openZirkySettings"
    />
  </div>
</template>

<script setup>
import { computed, defineAsyncComponent, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import { getCurrentWindow } from '@tauri-apps/api/window';
import LoginOverlay from './components/LoginOverlay.vue';
import LaunchOverlay from './components/LaunchOverlay.vue'; // Modern launch progress overlay
import StatusBar from './components/StatusBar.vue';
import ConfirmModal from './components/ConfirmModal.vue';
import ServersView from './views/ServersView.vue';

// Async lazy-loaded views and modals to keep cold-boot bundle small
const OfflineView = defineAsyncComponent(() => import('./views/OfflineView.vue'));
const SkinsView = defineAsyncComponent(() => import('./views/SkinsView.vue'));
const MissionControlView = defineAsyncComponent(() => import('./views/MissionControlView.vue'));
const SettingsView = defineAsyncComponent(() => import('./views/SettingsView.vue'));
const OnboardingWelcomeModal = defineAsyncComponent(() => import('./components/OnboardingWelcomeModal.vue'));
const LauncherMigrationModal = defineAsyncComponent(() => import('./components/LauncherMigrationModal.vue'));
const CrashReportModal = defineAsyncComponent(() => import('./components/CrashReportModal.vue'));
const EulaModal = defineAsyncComponent(() => import('./components/EulaModal.vue'));
import ZirconBackground from './components/ZirconBackground.vue';

import { api, createDefaultSteveDataUrl, onDeepLinkAddServer, onDeepLinkJoin, onDeepLinkJoinRequest, onGameCrashed, onGameOutput, onGameStatus, onGameWindowReady, onLaunchProgress, onLaunchStatus, onServerKeyMismatch, onShaderRequest, onServerPacksRequest, onSkinUpdated, renderHeadIsometric3D } from './lib/api';
import { check as checkUpdate } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { applyTheme } from './lib/theme';
import { applyAccessibilitySettings } from './lib/accessibility';
import { invoke } from '@tauri-apps/api/core';
import { ZDiscordPill, ZirkyChatWidget } from '@zircon/ui';
import zirconTitle from './assets/zircon-title.svg';

const zirkyEnabled = ref(false);
const zirkyConfigured = ref(false);
const zirkySessions = ref([]);

async function loadLauncherZirkySessions() {
  try {
    zirkySessions.value = (await invoke('zirky_list_sessions')) || [];
  } catch {
    /* ignore */
  }
}

async function saveLauncherZirkySession(session) {
  try {
    await invoke('zirky_save_session', { session });
    await loadLauncherZirkySessions();
  } catch {
    /* ignore */
  }
}

async function deleteLauncherZirkySession(id) {
  try {
    await invoke('zirky_delete_session', { id });
    zirkySessions.value = zirkySessions.value.filter((s) => s.id !== id);
  } catch {
    /* ignore */
  }
}

async function refreshZirkyState() {
  try {
    const cfg = await invoke('zirky_get_config');
    zirkyEnabled.value = cfg.enabled === true;
    zirkyConfigured.value =
      cfg.provider === 'ollama' ||
      cfg.provider === 'lmstudio' ||
      Boolean(cfg.hasApiKey);
  } catch {
    /* ignore */
  }
}

function openZirkySettings(focus) {
  activeTab.value = 'settings';
  setTimeout(() => {
    window.dispatchEvent(new CustomEvent('zircon:focus-zirky', { detail: { focus } }));
  }, 60);
}

onMounted(() => {
  refreshZirkyState();
  loadLauncherZirkySessions();
  window.addEventListener('zircon:zirky-updated', refreshZirkyState);
});

onBeforeUnmount(() => {
  window.removeEventListener('zircon:zirky-updated', refreshZirkyState);
});

async function handleZirkyChat(history, callbacks) {
  const res = await invoke('zirky_chat', {
    messages: history,
    context: {
      app: 'zircon-launcher',
      activeView: activeTab.value || 'servers',
    },
    approvedCalls: callbacks?.approvedCalls || [],
  });
  for (const act of res.uiActions || []) {
    if (act.kind === 'apply_settings' && act.payload) {
      applyTheme(act.payload);
      applyAccessibilitySettings(act.payload);
    } else if (act.kind === 'launch_offline_instance' && act.payload?.instanceId) {
      invoke('launch_offline_instance', { id: act.payload.instanceId }).catch(() => {});
    }
  }
  return {
    reply: res.reply,
    toolEvents: res.toolEvents,
    pendingOptions: res.pendingOptions,
    pendingApproval: res.pendingApproval,
  };
}

function openDiscordLink() {
  if (api && typeof api.openBrowserUrl === 'function') {
    api.openBrowserUrl('https://discord.gg/zircon');
  } else {
    window.open('https://discord.gg/zircon', '_blank');
  }
}

function openMatrixLink() {
  if (api && typeof api.openBrowserUrl === 'function') {
    api.openBrowserUrl('https://matrix.to/#/#zircon:chat.winslow.plus');
  } else {
    window.open('https://matrix.to/#/#zircon:chat.winslow.plus', '_blank');
  }
}

const navItems = [
  {
    key: 'servers',
    label: 'Servers',
    icon: [
      'M4 4h16v4H4z',
      'M4 10h16v4H4z',
      'M4 16h16v4H4z',
      'M7 6h.01',
      'M7 12h.01',
      'M7 18h.01',
    ],
  },
  {
    key: 'offline',
    label: 'Instances',
    icon: [
      'M6 12h4',
      'M8 10v4',
      'M15 11h.01',
      'M18 13h.01',
      'M17.32 5H6.68a4 4 0 0 0-3.978 3.59c-.006.052-.01.101-.017.152C2.604 9.416 2 14.456 2 16a3 3 0 0 0 3 3c1 0 1.5-.5 2-1l1.414-1.414A2 2 0 0 1 9.828 16h4.344a2 2 0 0 1 1.414.586L17 18c.5.5 1 1 2 1a3 3 0 0 0 3-3c0-1.545-.604-6.584-.685-7.258-.007-.05-.011-.1-.017-.151A4 4 0 0 0 17.32 5z',
    ],
  },
  {
    key: 'mission_control',
    label: 'Mission Control',
    icon: [
      'M12 2a10 10 0 1 0 10 10A10 10 0 0 0 12 2z',
      'M12 6a6 6 0 1 0 6 6',
      'M12 12l3-3',
    ],
  },
  {
    key: 'skins',
    label: 'Skins',
    icon: [
      'M20.38 3.46 16 2a4 4 0 0 1-8 0L3.62 3.46a2 2 0 0 0-1.34 2.23l.58 3.47a1 1 0 0 0 .99.84H6v10a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V10h2.15a1 1 0 0 0 .99-.84l.58-3.47a2 2 0 0 0-1.34-2.23z',
    ],
  },
  {
    key: 'settings',
    label: 'Settings',
    icon: [
      'M4 21v-7',
      'M4 10V3',
      'M12 21v-9',
      'M12 8V3',
      'M20 21v-5',
      'M20 12V3',
      'M1 14h6',
      'M9 8h6',
      'M17 16h6',
    ],
  },
];

const queryView = typeof window !== 'undefined' && typeof URLSearchParams !== 'undefined'
  ? new URLSearchParams(window.location.search).get('view')
  : null;
const initialViewKey = queryView || 'servers';
const view = ref(initialViewKey);
const displayedView = ref(initialViewKey);
const mountedViews = reactive({
  servers: initialViewKey === 'servers',
  offline: initialViewKey === 'offline',
  mission_control: initialViewKey === 'mission_control',
  skins: initialViewKey === 'skins',
  settings: initialViewKey === 'settings',
});
const leavingViews = reactive({});
const enteringViews = reactive({});
const leaveTimers = {};
const enterTimers = {};
const enterRafs = {};
let pendingEnterTimer = null;
let switchSeq = 0;

function isViewVisible(key) {
  return displayedView.value === key || Boolean(leavingViews[key]);
}

function viewStageClass(key) {
  if (leavingViews[key]) return 'is-leaving';
  if (displayedView.value === key) {
    if (enteringViews[key] === 'from') return 'is-entering-from';
    if (enteringViews[key] === 'active') return 'is-entering';
  }
  return '';
}

function clearViewEnter(key) {
  if (enterTimers[key]) {
    clearTimeout(enterTimers[key]);
    delete enterTimers[key];
  }
  if (enterRafs[key]) {
    cancelAnimationFrame(enterRafs[key][0]);
    cancelAnimationFrame(enterRafs[key][1]);
    delete enterRafs[key];
  }
  delete enteringViews[key];
}

function clearViewLeave(key) {
  if (leaveTimers[key]) {
    clearTimeout(leaveTimers[key]);
    delete leaveTimers[key];
  }
  delete leavingViews[key];
}

function startViewEnter(key) {
  clearViewLeave(key);
  clearViewEnter(key);
  displayedView.value = key;
  enteringViews[key] = 'from';

  nextTick(() => {
    const r1 = requestAnimationFrame(() => {
      const r2 = requestAnimationFrame(() => {
        if (displayedView.value === key && view.value === key) {
          enteringViews[key] = 'active';
        }
      });
      enterRafs[key] = [r1, r2];
    });
    enterRafs[key] = [r1, 0];
  });

  enterTimers[key] = setTimeout(() => {
    if (enteringViews[key] === 'active') {
      delete enteringViews[key];
    }
    delete enterTimers[key];
  }, 1500);
}

const VIEW_LEAVE_DURATION_MS = 701;

watch(view, (next, prev) => {
  if (!next || next === prev) return;
  mountedViews[next] = true;
  const seq = ++switchSeq;

  if (pendingEnterTimer) {
    clearTimeout(pendingEnterTimer);
    pendingEnterTimer = null;
  }

  const currentlyShown = displayedView.value;
  if (currentlyShown && currentlyShown !== next) {
    clearViewEnter(currentlyShown);
    displayedView.value = null;
    leavingViews[currentlyShown] = true;
    if (leaveTimers[currentlyShown]) clearTimeout(leaveTimers[currentlyShown]);
    leaveTimers[currentlyShown] = setTimeout(() => {
      delete leavingViews[currentlyShown];
      delete leaveTimers[currentlyShown];
    }, VIEW_LEAVE_DURATION_MS);
  }

  const anyLeaving = Object.keys(leavingViews).some((k) => k !== next && leavingViews[k]);
  if (anyLeaving) {
    // Wait until every leaving piece finishes clearing 125vw offscreen, then enter ~1ms later
    pendingEnterTimer = setTimeout(() => {
      pendingEnterTimer = null;
      if (seq !== switchSeq) return;
      startViewEnter(next);
    }, VIEW_LEAVE_DURATION_MS);
  } else {
    startViewEnter(next);
  }
});
const session = ref(null);
const authChecking = ref(true);
const avatarUrl = ref('');
const statusText = ref('');
const progress = ref(null);
const busy = ref(false);
const launchModalActive = ref(false);
const launchError = ref('');
const gameStatus = ref(null);
const gameOutputBuffer = ref([]);
const shaderPrompt = ref(null);
const shaderRemember = ref(false);
const serverPacksPrompt = ref(null);
const keyPrompt = ref(null);
const launchingServer = ref(null);
const deepLinkAddress = ref('');
const deepLinkServer = ref(null);
const deepLinkCode = ref('');
const crashReportData = ref(null);
const showCrashReportModal = ref(false);
const showOnboardingWelcomeModal = ref(false);
const showAppMigrationModal = ref(false);
const onboardingScanResults = ref([]);
const showEulaModal = ref(false);

// Deferred authentication & explorer mode state
const showLoginModal = ref(false);
const loginModalTitle = ref('');
const loginModalReason = ref('');

const workspaceParted = computed(() =>
  Boolean(
    launchModalActive.value ||
      showLoginModal.value ||
      showOnboardingWelcomeModal.value ||
      showAppMigrationModal.value ||
      showCrashReportModal.value ||
      showEulaModal.value ||
      keyPrompt.value
  )
);
let pendingPostLoginAction = null;
const explorerBannerDismissed = ref(
  typeof localStorage !== 'undefined' ? localStorage.getItem('zircon_explorer_banner_dismissed') === 'true' : false
);

function dismissExplorerBanner() {
  explorerBannerDismissed.value = true;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('zircon_explorer_banner_dismissed', 'true');
  }
}

const telemetryBannerDismissed = ref(
  typeof localStorage !== 'undefined' ? localStorage.getItem('zircon_telemetry_banner_dismissed') === 'true' : false
);

async function acceptTelemetryBanner() {
  telemetryBannerDismissed.value = true;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('zircon_telemetry_banner_dismissed', 'true');
  }
  try {
    const s = await api.getSettings();
    if (s) {
      await api.saveSettings({ ...s, telemetryEnabled: true, telemetryNoticeDismissed: true });
      await invoke('trigger_telemetry_heartbeat');
    }
  } catch {
    /* ignore */
  }
}

async function declineTelemetryBanner() {
  telemetryBannerDismissed.value = true;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('zircon_telemetry_banner_dismissed', 'true');
  }
  try {
    const s = await api.getSettings();
    if (s) {
      await api.saveSettings({ ...s, telemetryEnabled: false, telemetryNoticeDismissed: true });
    }
  } catch {
    /* ignore */
  }
}

function openTelemetrySettings() {
  telemetryBannerDismissed.value = true;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('zircon_telemetry_banner_dismissed', 'true');
  }
  activeTab.value = 'settings';
}

function triggerLoginModal(title = '', reason = '', action = null) {
  loginModalTitle.value = title;
  loginModalReason.value = reason;
  pendingPostLoginAction = action;
  showLoginModal.value = true;
}

function onLoginModalClose() {
  showLoginModal.value = false;
  pendingPostLoginAction = null;
}

function onRequestAuth(payload) {
  triggerLoginModal(payload?.title, payload?.reason, payload?.action);
}

let unlisten = [];

onMounted(async () => {
  // Failsafe timer: guarantee window is revealed even if auth resolution stalls
  const revealTimer = setTimeout(async () => {
    try {
      const win = getCurrentWindow();
      await win.show();
      await win.setFocus();
    } catch {
      await api.showMainWindow().catch(() => {});
    }
  }, 400);

  // Automatically restore active session from keychain/cache on launch
  try {
    const cached = await api.getCachedSession();
    if (cached) {
      session.value = cached;
    }
  } catch (err) {
    console.warn('Failed to restore cached session:', err);
    session.value = null;
  } finally {
    authChecking.value = false;
  }

  // Reveal window once auth check has settled so login overlay doesn't flash preemptively
  clearTimeout(revealTimer);
  try {
    const win = getCurrentWindow();
    await win.show();
    await win.setFocus();
  } catch (err) {
    console.warn('Native window.show() failed, falling back to backend command:', err);
    await api.showMainWindow().catch(() => {});
  }

  api.getActiveSkin().catch(() => {});
  refreshAvatar();
  refreshMojangSkin();
  loadAccounts();
  checkOnboardingMigration();

  // Support ?modal=migration for automated screenshot capture
  if (typeof window !== 'undefined' && typeof URLSearchParams !== 'undefined') {
    const params = new URLSearchParams(window.location.search);
    const m = params.get('modal');
    if (m === 'migration' || m === 'app_migration') {
      api.scanInstalledLaunchers().then((res) => {
        onboardingScanResults.value = res;
        showAppMigrationModal.value = true;
      }).catch(() => {});
    } else if (m === 'sync' || m === 'launch' || m === '2048') {
      launchingServer.value = {
        name: 'Emerald Survival SMP',
        address: 'emerald.zirconmc.net',
        modCount: 48,
        gameDir: 'emerald-survival',
        banner: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?auto=format&fit=crop&w=1200&q=80'
      };
      statusText.value = 'Verifying cryptographic mod hashes with Modrinth & CurseForge... (36/48 verified)';
      progress.value = 0.75;
      launchModalActive.value = true;
    }
  }
  
  window.addEventListener('zircon-open-eula', () => {
    showEulaModal.value = true;
  });

  window.addEventListener('click', onWindowClick);
  // Warm async view chunks in the background so tab switches never stall waiting on chunk download
  setTimeout(() => {
    import('./views/OfflineView.vue').catch(() => {});
    import('./views/SkinsView.vue').catch(() => {});
    import('./views/MissionControlView.vue').catch(() => {});
    import('./views/SettingsView.vue').catch(() => {});
  }, 250);
  try {

    gameStatus.value = await api.getGameStatus();
    if (gameStatus.value?.running) {
      busy.value = true;
      launchModalActive.value = true;
      statusText.value = `Game running: ${gameStatus.value.label}`;
    }
  } catch {
    gameStatus.value = null;
  }

  // Launch-flow events from Rust.
  unlisten.push(
    onLaunchStatus((msg) => {
      statusText.value = msg;
      progress.value = null;
    }),
    onLaunchProgress(({ fraction, detail }) => {
      progress.value = fraction;
      statusText.value = detail || statusText.value;
    }),
    onGameOutput((line) => {
      gameOutputBuffer.value.push(line);
      if (gameOutputBuffer.value.length > 200) gameOutputBuffer.value.shift();
    }),
    onGameStatus((status) => {
      gameStatus.value = status;
      if (status.running) {
        busy.value = true;
        launchModalActive.value = true;
      } else {
        launchModalActive.value = false;
        busy.value = false;
        progress.value = null;
      }
    }),
    onGameCrashed((payload) => {
      crashReportData.value = payload;
      showCrashReportModal.value = true;
      launchModalActive.value = false;
      busy.value = false;
    }),
    onSkinUpdated(() => {
      refreshAvatar();
    }),
    onGameWindowReady(() => {
      // Game window is open and active — dismiss launch overlay and switch to Mission Control companion
      launchModalActive.value = false;
      busy.value = false;
      view.value = 'mission_control';
    }),
    onShaderRequest((payload) => {
      shaderPrompt.value = payload;
      shaderRemember.value = false;
    }),
    onServerPacksRequest((payload) => {
      serverPacksPrompt.value = payload;
    }),
    onServerKeyMismatch((payload) => {
      keyPrompt.value = payload;
    }),
    onDeepLinkJoin((addr) => {
      view.value = 'servers';
      deepLinkAddress.value = addr;
    }),
    onDeepLinkAddServer((payload) => {
      view.value = 'servers';
      deepLinkServer.value = payload;
      if (payload && payload.address) {
        deepLinkAddress.value = payload.address;
      }
    }),
    onDeepLinkJoinRequest((req) => {
      if (req && req.joinCode) {
        view.value = 'offline';
        deepLinkCode.value = req.joinCode;
      } else if (req && req.serverAddress) {
        view.value = 'servers';
        deepLinkAddress.value = req.serverAddress;
        if (req.serverName) {
          deepLinkServer.value = { name: req.serverName, address: req.serverAddress };
        }
      }
    })
  );

  // Views surface command errors through this lightweight channel.
  const onStatusEvent = (e) => {
    statusText.value = e.detail;
  };
  window.addEventListener('zircon-status', onStatusEvent);
  unlisten.push(() => window.removeEventListener('zircon-status', onStatusEvent));

  const onAccountsUpdated = () => {
    loadAccounts();
  };
  window.addEventListener('accounts-updated', onAccountsUpdated);
  unlisten.push(() => window.removeEventListener('accounts-updated', onAccountsUpdated));

  const onRequestAuthEvent = (e) => {
    onRequestAuth(e.detail);
  };
  window.addEventListener('zircon-request-auth', onRequestAuthEvent);
  unlisten.push(() => window.removeEventListener('zircon-request-auth', onRequestAuthEvent));

  api.getSettings().then((s) => {
    if (s) {
      if (s.telemetryNoticeDismissed) {
        telemetryBannerDismissed.value = true;
      }
      applyTheme({
        theme: s.theme,
        customAccent: s.customAccent,
        bgTheme: s.bgTheme,
        customBg: s.customBg,
        customCardBg: s.customCardBg,
        buttonStyle: s.buttonStyle,
        glassEffect: s.glassEffect,
      });
    }
  }).catch(() => {});

  checkLauncherUpdate();
});

// Auto-update handler: checks configured update feed for signed releases
async function checkLauncherUpdate() {
  try {
    api.logDebug('Querying launcher update channel...');
    const releaseUpdate = await checkUpdate();
    if (!releaseUpdate || !releaseUpdate.available) {
      api.logDebug('Launcher is up to date.');
      return;
    }

    const targetVer = releaseUpdate.version;
    api.logDebug(`New launcher version detected: v${targetVer} (active: v${releaseUpdate.currentVersion})`);
    statusText.value = `Downloading update v${targetVer}...`;
    progress.value = 0;

    let totalLength = 0;
    let receivedBytes = 0;

    await releaseUpdate.downloadAndInstall((downloadEvent) => {
      switch (downloadEvent.event) {
        case 'Started': {
          totalLength = downloadEvent.data.contentLength || 0;
          api.logDebug(`Starting payload download (${totalLength} bytes)`);
          break;
        }
        case 'Progress': {
          receivedBytes += downloadEvent.data.chunkLength || 0;
          const ratio = totalLength > 0 ? receivedBytes / totalLength : 0;
          progress.value = Math.min(1, Math.max(0, ratio));
          const pct = Math.round(progress.value * 100);
          statusText.value = `Downloading update v${targetVer}... ${pct}%`;
          break;
        }
        case 'Finished': {
          progress.value = 1;
          statusText.value = 'Update installed. Relaunching...';
          api.logDebug('Launcher update installation complete. Triggering relaunch...');
          break;
        }
      }
    });

    await relaunch();
  } catch (err) {
    statusText.value = '';
    progress.value = null;
    api.logDebug(`Update check or installation error: ${err}`);
    console.error('Update service error:', err);
  }
}

onBeforeUnmount(() => {
  window.removeEventListener('click', onWindowClick);
  for (const off of unlisten) off();
});


async function refreshAvatar() {
  try {
    const active = await api.getActiveSkin();
    if (active?.dataUrl) {
      avatarUrl.value = (await renderHeadIsometric3D(active.dataUrl)) || '';
      if (avatarUrl.value) return;
    }
  } catch {
    // fallback
  }
  try {
    const def = createDefaultSteveDataUrl();
    avatarUrl.value = (await renderHeadIsometric3D(def)) || '';
    if (avatarUrl.value) return;
  } catch {
    // fallback
  }
  try {
    avatarUrl.value = (await api.getSkinHeadIcon()) || '';
  } catch {
    avatarUrl.value = '';
  }
}

const showAccountSwitcher = ref(false);
const accounts = ref([]);

async function loadAccounts() {
  try {
    accounts.value = (await api.listAccounts()) || [];
  } catch (err) {
    console.warn('Could not load accounts:', err);
    accounts.value = [];
  }
}

async function switchAccount(uuid) {
  if (uuid === session.value?.uuid) {
    showAccountSwitcher.value = false;
    return;
  }
  try {
    const newSession = await api.switchAccount(uuid);
    session.value = newSession;
    showAccountSwitcher.value = false;
    await refreshAvatar();
    await refreshMojangSkin();
    await loadAccounts();
    statusText.value = `Switched to ${newSession.username}.`;
  } catch (err) {
    console.error('Failed to switch account:', err);
  }
}

function addAccount() {
  showAccountSwitcher.value = false;
  triggerLoginModal('Add Microsoft Account', 'Sign in with another Microsoft account to switch profiles seamlessly.');
}

async function removeAccount(uuid) {
  try {
    const nextSession = await api.removeAccount(uuid);
    session.value = nextSession;
    await loadAccounts();
    if (nextSession) {
      await refreshAvatar();
      await refreshMojangSkin();
      statusText.value = `Active account is now ${nextSession.username}.`;
    } else {
      avatarUrl.value = '';
      statusText.value = 'Signed out.';
    }
  } catch (err) {
    console.error('Failed to remove account:', err);
  }
}

function onWindowClick(e) {
  if (showAccountSwitcher.value && !e.target.closest('.user-account-switcher-container')) {
    showAccountSwitcher.value = false;
  }
}

async function refreshMojangSkin() {
  if (!session.value?.uuid) return;
  try {
    await api.fetchMojangSkinActive(session.value.uuid);
    await refreshAvatar();
  } catch {
    // No custom Mojang skin / network hiccup — keep whatever is active.
  }
}

async function checkOnboardingMigration() {
  if (!session.value) return;
  // In mock / screenshot capture mode, only show onboarding if explicitly requested via ?modal=onboarding
  if (typeof window !== 'undefined' && typeof URLSearchParams !== 'undefined') {
    const params = new URLSearchParams(window.location.search);
    if (params.has('mock') && params.get('modal') !== 'onboarding') {
      return;
    }
  }
  if (localStorage.getItem('zircon_migration_onboarding_shown')) return;
  localStorage.setItem('zircon_migration_onboarding_shown', 'true');
  try {
    const results = await api.scanInstalledLaunchers();
    const total = (results || []).reduce(
      (acc, r) => acc + (r.instances?.length || 0),
      0
    );
    if (total > 0) {
      onboardingScanResults.value = results;
      showOnboardingWelcomeModal.value = true;
    }
  } catch (err) {
    console.warn('Background launcher scan error:', err);
  }
}

function onReviewOnboardingMigration() {
  showOnboardingWelcomeModal.value = false;
  showAppMigrationModal.value = true;
}

function onAppInstancesMigrated() {
  showAppMigrationModal.value = false;
  view.value = 'offline';
}

function onLoggedIn(loggedInSession) {
  session.value = loggedInSession;
  statusText.value = 'Signed in.';
  showLoginModal.value = false;
  refreshAvatar();
  refreshMojangSkin();
  loadAccounts();
  checkOnboardingMigration();

  // Seamless action resumption: execute any action that was pending before the login gate
  if (typeof pendingPostLoginAction === 'function') {
    const act = pendingPostLoginAction;
    pendingPostLoginAction = null;
    try {
      act();
    } catch (err) {
      console.error('Failed to execute pending post-login action:', err);
    }
  }

  // Support ?modal=migration for automated screenshot capture
  if (typeof window !== 'undefined' && typeof URLSearchParams !== 'undefined') {
    const params = new URLSearchParams(window.location.search);
    const m = params.get('modal');
    if (m === 'migration' || m === 'app_migration') {
      api.scanInstalledLaunchers().then((res) => {
        onboardingScanResults.value = res;
        showAppMigrationModal.value = true;
      }).catch(() => {});
    } else if (m === 'sync' || m === 'launch' || m === '2048') {
      launchingServer.value = {
        name: 'Emerald Survival SMP',
        address: 'emerald.zirconmc.net',
        modCount: 48,
        gameDir: 'emerald-survival',
        banner: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?auto=format&fit=crop&w=1200&q=80'
      };
      statusText.value = 'Verifying cryptographic mod hashes with Modrinth & CurseForge... (36/48 verified)';
      progress.value = 0.75;
      launchModalActive.value = true;
    }
  }
}

async function onLogout() {
  showAccountSwitcher.value = false;
  await api.logout();
  await loadAccounts();
  if (accounts.value.length > 0) {
    await switchAccount(accounts.value[0].uuid);
  } else {
    session.value = null;
    avatarUrl.value = '';
    statusText.value = 'Signed out.';
  }
}


async function onShaderChoice(payload) {
  const prompt = shaderPrompt.value;
  if (!prompt) return;
  shaderPrompt.value = null;
  const enabled = typeof payload === 'boolean' ? payload : Boolean(payload?.enabled);
  const remember = typeof payload === 'object' && payload !== null ? Boolean(payload?.remember) : false;
  try {
    await api.respondShaderChoice(prompt.requestId, enabled, remember);
  } catch (err) {
    console.error('Failed to respond to shader choice:', err);
  }
}

async function onServerPacksChoice(payload) {
  const prompt = serverPacksPrompt.value;
  serverPacksPrompt.value = null;
  const gameDir = prompt?.gameDir || launchingServer.value?.gameDir;
  if (gameDir) {
    try {
      await api.setServerPackDecisions(gameDir, payload.accepted || [], payload.rejected || []);
    } catch (err) {
      console.error('Failed to set server pack decisions:', err);
    }
  }
}

async function respondKeyPrompt(accepted) {
  const prompt = keyPrompt.value;
  if (!prompt) return;
  keyPrompt.value = null;
  try {
    await api.respondKeyPrompt(prompt.requestId, accepted);
  } catch {
    // The launch flow times out and aborts if it never hears back.
  }
}

function onLaunchOverlayClose() {
  launchModalActive.value = false;
  busy.value = false;
  launchError.value = '';
  progress.value = null;
  launchingServer.value = null;
}

function onOpenSkinsFromLaunch() {
  launchModalActive.value = false;
  view.value = 'skins';
}

function onLaunching(server = null) {
  launchingServer.value = server;
  busy.value = true;
  launchError.value = '';
  launchModalActive.value = true;
  progress.value = null;
}

function onStopped() {
  busy.value = false;
  launchModalActive.value = false;
  progress.value = null;
  launchingServer.value = null;
}

function onLaunchError(err) {
  busy.value = false;
  launchError.value = typeof err === 'string' ? err : (err?.message || JSON.stringify(err));
}
</script>

<style scoped>
.image-render-pixel {
  image-rendering: pixelated;
}

/* DexPad Backlit Active Sidebar Pill */
.z-nav-active {
  background: var(--selected-surface);
  border: 1px solid rgba(var(--color-accent-comma, 71, 210, 201), 0.55);
  box-shadow: var(--selected-shadow);
}
</style>

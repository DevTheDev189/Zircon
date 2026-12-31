<template>
  <Teleport to="body">
    <Transition name="z-stage-overlay">
      <div
        v-if="isOpen"
        class="z-modal-backdrop select-none"
        @click.self="close"
      >
        <div
          class="z-stage-card z-modal-dialog w-full max-w-4xl max-h-[90vh] flex flex-col p-6 relative overflow-hidden text-slate-100"
        >
          <!-- Header (matches ServerConfigModal) -->
          <div class="relative z-40 flex items-center justify-between pb-4 border-b border-white/10 mb-4 shrink-0 gap-3">
            <div class="flex items-center gap-3 min-w-0">
              <button
                v-if="step === 'configure'"
                type="button"
                class="px-3 h-8 rounded-xl border border-white/15 bg-white/5 hover:bg-white/10 text-xs font-semibold text-slate-200 hover:text-white flex items-center gap-1.5 transition-colors cursor-pointer shrink-0"
                @click="step = 'select'"
              >
                <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M15 19l-7-7 7-7" />
                </svg>
                <span>Back</span>
              </button>

              <div class="min-w-0">
                <div class="flex items-center gap-2.5 flex-wrap">
                  <h3 class="text-white font-extrabold text-lg truncate">{{ $t('coop.title') }}</h3>
                  <span class="px-2 py-0.5 rounded-full text-[10px] font-extrabold uppercase tracking-wider bg-accent/15 text-accent-bright border border-accent/35">
                    {{ serverAddress ? $t('coop.online_server') : $t('coop.local_world') }}
                  </span>
                  <span v-if="step === 'configure'" class="px-2 py-0.5 rounded-full text-[10px] font-mono font-bold bg-white/5 text-slate-300 border border-white/12">
                    {{ playerCount }} Players
                  </span>
                </div>
                <div class="flex items-center gap-2 mt-1 text-xs text-slate-400">
                  <span class="truncate">
                    {{ step === 'select' ? 'Choose how many players are joining on this screen.' : (serverAddress ? $t('coop.subtitle_server', { address: serverAddress }) : $t('coop.subtitle_local')) }}
                  </span>
                </div>
              </div>
            </div>

            <button
              type="button"
              class="text-slate-400 hover:text-white p-1.5 rounded-xl hover:bg-white/10 transition-colors cursor-pointer shrink-0"
              @click="close"
            >
              <svg class="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12" />
              </svg>
            </button>
          </div>

          <!-- Active Session Banner -->
          <div
            v-if="sessionStatus.isActive"
            class="mb-4 p-3.5 rounded-2xl border border-accent/35 bg-accent/10 flex items-center justify-between gap-4 shrink-0"
          >
            <div class="flex items-center gap-3">
              <span class="flex h-2.5 w-2.5 relative shrink-0">
                <span class="animate-ping absolute inline-flex h-full w-full rounded-full bg-accent-bright opacity-75"></span>
                <span class="relative inline-flex rounded-full h-2.5 w-2.5 bg-accent"></span>
              </span>
              <div>
                <div class="text-xs font-bold text-accent-bright">{{ $t('coop.session_active') }}</div>
                <div class="text-[11px] text-slate-300 font-mono">
                  {{ $t('coop.instances_running', { count: sessionStatus.playerCount, pids: sessionStatus.pids?.join(', ') }) }}
                </div>
              </div>
            </div>
            <button
              type="button"
              class="px-3.5 h-8 rounded-xl text-xs font-bold border border-rose-500/45 bg-rose-500/15 hover:bg-rose-500/25 text-rose-200 transition flex items-center gap-2 cursor-pointer shrink-0"
              :disabled="stopping"
              @click="stopSession"
            >
              <span v-if="stopping" class="w-3.5 h-3.5 border-2 border-rose-200 border-t-transparent rounded-full animate-spin"></span>
              <span>{{ stopping ? $t('coop.stopping') : $t('coop.stop_session') }}</span>
            </button>
          </div>

          <!-- Body -->
          <div class="flex-1 min-h-0 overflow-y-auto pr-1">
        <!-- ================= STEP 1: PLAYER COUNT PICKER (2 / 3 / 4) ================= -->
        <div v-if="step === 'select'" class="flex flex-col gap-5">
          <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
            <button
              v-for="count in [2, 3, 4]"
              :key="count"
              type="button"
              class="group relative h-[360px] rounded-2xl p-4 flex flex-col items-center justify-between border-2 transition-all duration-200 cursor-pointer"
              :class="
                playerCount === count
                  ? 'border-dashed border-accent-bright bg-accent/10 shadow-[0_0_24px_var(--color-accent-glow)]'
                  : 'border-white/10 bg-well/65 hover:border-accent/50 hover:bg-well/90'
              "
              @click="selectCountAndContinue(count)"
              @mouseenter="playerCount = count"
            >
              <!-- Giant Player Count Numeral -->
              <div class="text-4xl font-black tracking-tight text-white group-hover:text-accent-bright transition-colors font-mono">
                {{ count }}
              </div>

              <!-- Staggered Group-Photo Staging (fills vertical card naturally without empty space) -->
              <div class="w-full flex-1 min-h-0 relative flex items-end justify-center overflow-visible">
                <div
                  class="absolute inset-x-0 bottom-0 h-36 rounded-full blur-3xl opacity-30 pointer-events-none"
                  style="background: radial-gradient(circle, var(--color-accent) 0%, transparent 72%);"
                ></div>

                <!-- 2 Players: Side-by-side duo (negative edge offsets trim transparent PNG margin) -->
                <template v-if="count === 2">
                  <img
                    :src="getPickerPoseSrc(0)"
                    alt="Player 1"
                    class="absolute bottom-0 left-[-10%] h-[220px] w-auto object-contain object-bottom z-20 pointer-events-none select-none transition-transform duration-300 group-hover:scale-[1.03]"
                  />
                  <img
                    :src="getPickerPoseSrc(1)"
                    alt="Player 2"
                    class="absolute bottom-0 right-[-10%] h-[220px] w-auto object-contain object-bottom z-10 pointer-events-none select-none transition-transform duration-300 group-hover:scale-[1.03]"
                  />
                </template>

                <!-- 3 Players: Triangle / V-formation (P1 front-center, P2 & P3 behind shoulders) -->
                <template v-else-if="count === 3">
                  <img
                    :src="getPickerPoseSrc(1)"
                    alt="Player 2"
                    class="absolute bottom-[36px] left-[-2%] h-[205px] w-auto object-contain object-bottom z-10 pointer-events-none select-none transition-transform duration-300 group-hover:scale-[1.03]"
                  />
                  <img
                    :src="getPickerPoseSrc(2)"
                    alt="Player 3"
                    class="absolute bottom-[36px] right-[-2%] h-[205px] w-auto object-contain object-bottom z-10 pointer-events-none select-none transition-transform duration-300 group-hover:scale-[1.03]"
                  />
                  <img
                    :src="getPickerPoseSrc(0)"
                    alt="Player 1"
                    class="relative h-[228px] w-auto object-contain object-bottom z-20 pointer-events-none select-none transition-transform duration-300 group-hover:scale-[1.04]"
                  />
                </template>

                <!-- 4 Players: Tight 2x2 group selfie / squad poster -->
                <template v-else>
                  <img
                    :src="getPickerPoseSrc(2)"
                    alt="Player 3"
                    class="absolute bottom-[68px] left-[4%] h-[185px] w-auto object-contain object-bottom z-10 pointer-events-none select-none transition-transform duration-300 group-hover:scale-[1.03]"
                  />
                  <img
                    :src="getPickerPoseSrc(3)"
                    alt="Player 4"
                    class="absolute bottom-[68px] right-[4%] h-[185px] w-auto object-contain object-bottom z-10 pointer-events-none select-none transition-transform duration-300 group-hover:scale-[1.03]"
                  />
                  <img
                    :src="getPickerPoseSrc(0)"
                    alt="Player 1"
                    class="absolute bottom-0 left-[-1%] h-[205px] w-auto object-contain object-bottom z-20 pointer-events-none select-none transition-transform duration-300 group-hover:scale-[1.04]"
                  />
                  <img
                    :src="getPickerPoseSrc(1)"
                    alt="Player 2"
                    class="absolute bottom-0 right-[-1%] h-[205px] w-auto object-contain object-bottom z-20 pointer-events-none select-none transition-transform duration-300 group-hover:scale-[1.04]"
                  />
                </template>
              </div>

              <div class="text-[11px] font-semibold text-slate-400 group-hover:text-slate-200 transition-colors">
                {{ count === 2 ? '1v1 / Duo Split' : count === 3 ? '3-Player Grid' : '4-Player Squad' }}
              </div>
            </button>
          </div>

          <div class="flex items-center justify-center text-xs text-slate-400 px-1 flex-wrap gap-2">
            <span>
              <strong class="text-slate-200">{{ availableAccounts.length }}</strong> saved Microsoft account{{ availableAccounts.length === 1 ? '' : 's' }} ·
              <strong class="text-slate-200">{{ gamepads.length }}</strong> controller{{ gamepads.length === 1 ? '' : 's' }} detected
            </span>
          </div>
        </div>

        <!-- ================= STEP 2: 2x2 PLAYER SETUP GRID ================= -->
        <div v-else class="flex flex-col gap-5">
          <!-- Layout Toggle (2P only) + Controller Status Bar -->
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div v-if="playerCount === 2" class="flex items-center gap-2 bg-well/70 p-1 rounded-xl border border-white/10">
              <button
                type="button"
                class="px-3 py-1.5 rounded-lg text-xs font-semibold flex items-center gap-2 transition cursor-pointer"
                :class="selectedLayout === 'twoPlayerVertical' ? 'bg-accent/20 text-accent-bright border border-accent/40' : 'text-slate-400 hover:text-white border border-transparent'"
                @click="selectedLayout = 'twoPlayerVertical'"
              >
                <span class="w-5 h-3.5 border border-current rounded-sm flex overflow-hidden">
                  <span class="w-1/2 border-r border-current bg-current/30"></span>
                </span>
                <span>Left / Right</span>
              </button>
              <button
                type="button"
                class="px-3 py-1.5 rounded-lg text-xs font-semibold flex items-center gap-2 transition cursor-pointer"
                :class="selectedLayout === 'twoPlayerHorizontal' ? 'bg-accent/20 text-accent-bright border border-accent/40' : 'text-slate-400 hover:text-white border border-transparent'"
                @click="selectedLayout = 'twoPlayerHorizontal'"
              >
                <span class="w-5 h-3.5 border border-current rounded-sm flex flex-col overflow-hidden">
                  <span class="h-1/2 border-b border-current bg-current/30"></span>
                </span>
                <span>Top / Bottom</span>
              </button>
            </div>
            <div v-else class="text-xs text-slate-400 font-medium">
              {{ playerCount === 3 ? 'Layout: P1 top full-width · P2 & P3 bottom split' : 'Layout: 2×2 quadrant split-screen' }}
            </div>

            <div class="flex items-center gap-3 text-xs">
              <span class="inline-flex items-center gap-1.5 text-slate-300">
                <span class="w-2 h-2 rounded-full" :class="gamepads.length > 0 ? 'bg-emerald-400' : 'bg-slate-600'"></span>
                {{ gamepads.length }} controller{{ gamepads.length === 1 ? '' : 's' }}
              </span>
              <button
                type="button"
                class="text-accent-bright hover:text-white font-semibold cursor-pointer"
                @click="scanGamepads"
              >
                Rescan
              </button>
              <button
                type="button"
                class="px-2.5 py-1 rounded-lg border border-white/12 bg-white/5 hover:bg-white/10 text-slate-200 font-semibold cursor-pointer"
                :disabled="loggingIn"
                @click="addAccount"
              >
                {{ loggingIn ? 'Signing in…' : '+ Microsoft Account' }}
              </button>
            </div>
          </div>

          <!-- 2-Column Player Cards Grid -->
          <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div
              v-for="(player, idx) in activePlayersList"
              :key="idx"
              class="rounded-2xl border transition-all duration-200 relative bg-well/70 min-h-[246px] flex"
              :class="[
                isDuplicateAccount(player.accountUuid, idx)
                  ? 'border-rose-500/70 bg-rose-500/10'
                  : player.ready
                    ? slotMeta[idx].readyBorder
                    : 'border-white/10 hover:border-white/20',
              ]"
            >
              <!-- READY STATE: Switches smoothly to this player's own cached 2048 board -->
              <div v-if="player.ready" class="w-full h-full flex flex-col">
                <Game2048
                  :ref="(el) => setGameRef(idx, el)"
                  compact
                  embedded
                  :storage-key-prefix="`zircon_2048_p${idx + 1}`"
                  :player-label="`P${idx + 1}`"
                  :player-color="slotMeta[idx].color"
                  @close="player.ready = false"
                />
              </div>

              <!-- CONFIGURE STATE: Posed skin (left) + Input / Account / Ready (right) -->
              <div v-else class="w-full p-4 flex items-stretch gap-3">
                <!-- Left: Posed Skin Character (or colored silhouette) with larger soft slot-colored glow -->
                <div class="w-[122px] shrink-0 flex flex-col items-center justify-end relative">
                  <div
                    class="absolute -inset-x-3 bottom-2 h-44 rounded-full blur-3xl opacity-40 pointer-events-none"
                    :style="{ backgroundColor: slotMeta[idx].color }"
                  ></div>
                  <img
                    :src="playerPoseSrc[idx] || silhouetteSrc[idx]"
                    :alt="`Player ${idx + 1}`"
                    class="relative h-[180px] w-full object-contain object-bottom select-none pointer-events-none"
                    :class="player.accountUuid ? '' : 'opacity-85'"
                  />
                  <span
                    class="relative mt-1 px-2.5 py-0.5 rounded-full text-[10px] font-black font-mono text-slate-950"
                    :style="{ backgroundColor: slotMeta[idx].color }"
                  >
                    P{{ idx + 1 }}
                  </span>
                </div>

                <!-- Right: Big Input Icon + Account Picker + Ready Toggle -->
                <div class="flex-1 min-w-0 flex flex-col justify-between gap-2.5">
                  <!-- Big Input Icon Header -->
                  <div class="flex items-center justify-between gap-2">
                    <div class="flex items-center gap-2.5 min-w-0">
                      <!-- Keyboard & Mouse Icon -->
                      <div
                        v-if="idx === kbmPlayerIndex"
                        class="w-12 h-10 rounded-xl bg-white/10 border border-white/15 flex items-center justify-center text-white shrink-0"
                        title="Keyboard & Mouse"
                      >
                        <svg class="w-7 h-7" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.8">
                          <rect x="2" y="10" width="14" height="9" rx="2" />
                          <path d="M5 13h.01M8 13h.01M11 13h.01M13 13h.01M6 16h6" stroke-linecap="round" />
                          <rect x="18" y="9" width="4" height="8" rx="2" />
                          <line x1="20" y1="9" x2="20" y2="12" stroke-linecap="round" />
                        </svg>
                      </div>
                      <!-- Gamepad Icon -->
                      <div
                        v-else
                        class="w-12 h-10 rounded-xl border flex items-center justify-center shrink-0"
                        :style="player.controllerId ? { borderColor: slotMeta[idx].color, backgroundColor: `${slotMeta[idx].color}22`, color: slotMeta[idx].color } : {}"
                        :class="!player.controllerId ? 'bg-white/5 border-white/10 text-slate-400' : ''"
                        title="Controller"
                      >
                        <svg class="w-7 h-7" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.8">
                          <path stroke-linecap="round" stroke-linejoin="round" d="M6 11h4M8 9v4m7-1h.01M18 11h.01M7.5 6h9a4.5 4.5 0 014.36 5.6l-.85 3.4A3 3 0 0117.1 17a3 3 0 01-2.55-1.42L13.5 14h-3l-1.05 1.58A3 3 0 016.9 17a3 3 0 01-2.91-2l-.85-3.4A4.5 4.5 0 017.5 6z" />
                        </svg>
                      </div>
                      <div class="min-w-0">
                        <div class="text-xs font-bold text-white truncate">
                          {{ idx === kbmPlayerIndex ? 'Keyboard & Mouse' : (getControllerLabel(player.controllerId) || 'Needs Controller') }}
                        </div>
                        <button
                          v-if="idx !== kbmPlayerIndex"
                          type="button"
                          class="text-[10px] text-slate-400 hover:text-accent-bright transition cursor-pointer"
                          @click="kbmPlayerIndex = idx; player.controllerId = null"
                        >
                          Use KBM instead
                        </button>
                        <span v-else class="text-[10px] text-slate-400">Primary Host</span>
                      </div>
                    </div>
                  </div>

                  <!-- Saved Microsoft Account Picker -->
                  <div class="space-y-1">
                    <select
                      v-model="player.accountUuid"
                      class="z-input w-full text-xs py-1.5"
                      :class="isDuplicateAccount(player.accountUuid, idx) ? 'border-rose-500 bg-rose-500/10' : ''"
                      @change="onAccountSelected(player, idx)"
                    >
                      <option value="">Select Microsoft Account…</option>
                      <option
                        v-for="acc in availableAccounts"
                        :key="acc.uuid"
                        :value="acc.uuid"
                        :disabled="isAccountUsedByOther(acc.uuid, idx)"
                      >
                        {{ acc.username }}{{ isAccountUsedByOther(acc.uuid, idx) ? ' (in use)' : '' }}
                      </option>
                    </select>
                    <div v-if="isDuplicateAccount(player.accountUuid, idx)" class="text-[10px] text-rose-400">
                      Each player needs a unique Microsoft account.
                    </div>
                  </div>

                  <!-- Controller Dropdown (non-KBM players) -->
                  <select
                    v-if="idx !== kbmPlayerIndex"
                    v-model="player.controllerId"
                    class="z-input w-full text-[11px] py-1.5"
                  >
                    <option :value="null">Press a button on controller…</option>
                    <option
                      v-for="gp in gamepads"
                      :key="gp.id + gp.index"
                      :value="gp.id"
                    >
                      {{ gp.shortName }}
                    </option>
                  </select>

                  <!-- RAM / Render Distance Pills + Ready Toggle -->
                  <div class="flex items-center justify-between gap-2 pt-1">
                    <div class="flex items-center gap-1.5 text-[10px] font-mono text-slate-300">
                      <span class="px-2 py-0.5 rounded-lg bg-white/5 border border-white/10" title="Allocated RAM">
                        {{ player.memoryGb }} GB
                      </span>
                      <span class="px-2 py-0.5 rounded-lg bg-white/5 border border-white/10" title="Render Distance">
                        {{ player.renderDistance }} ch
                      </span>
                    </div>

                    <button
                      type="button"
                      class="px-3 py-1 rounded-xl text-xs font-bold border transition cursor-pointer shrink-0 bg-white/5 border-white/15 text-slate-200 hover:border-white/40 hover:text-white disabled:opacity-40"
                      :disabled="!player.accountUuid || isDuplicateAccount(player.accountUuid, idx)"
                      @click="player.ready = true"
                    >
                      Ready Up
                    </button>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- Footer (matches ServerConfigModal) -->
      <div class="pt-4 mt-4 border-t border-white/10 flex flex-wrap items-center justify-between gap-3 shrink-0">
        <div class="flex items-center gap-3 text-xs text-slate-400 flex-wrap">
          <span>
            Total RAM: <strong class="font-mono text-white">{{ totalRamRequested }} GB</strong>
          </span>
          <span v-if="step === 'configure'" class="text-slate-600">•</span>
          <span v-if="step === 'configure'">
            Ready: <strong class="font-mono text-accent-bright">{{ readyCount }} / {{ playerCount }}</strong>
          </span>
          <span v-if="usingGamepad" class="px-2 py-0.5 rounded-lg bg-white/5 border border-white/12 font-mono text-[10px] text-slate-300">
            {{ glyphs.confirm }} Ready · {{ glyphs.back }} Back · {{ glyphs.start }} Launch
          </span>
        </div>

        <div class="flex items-center gap-2.5 ml-auto">
          <button
            type="button"
            class="px-4 h-9 rounded-xl text-xs font-semibold border border-white/15 bg-white/5 hover:bg-white/10 text-slate-200 hover:text-white transition-colors cursor-pointer"
            @click="close"
          >
            {{ $t('common.close') }}
          </button>
          <button
            v-if="step === 'configure'"
            type="button"
            class="z-btn-accent px-5 h-9 rounded-xl text-xs font-bold flex items-center gap-2 shadow-sm cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed"
            :disabled="!canLaunch || launching"
            @click="launchSession"
          >
            <span v-if="launching" class="w-3.5 h-3.5 border-2 border-accent-ink border-t-transparent rounded-full animate-spin"></span>
            <span>{{ launching ? 'Launching…' : 'Launch Split-Screen' }}</span>
          </button>
        </div>
      </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<script setup>
import { ref, computed, onMounted, onUnmounted, watch } from 'vue';
import { api, getCachedActiveSkin } from '../lib/api.js';
import { renderSkinPose, renderSilhouettePose } from '../lib/skinPoseRenderer.js';
import { useGamepad, getShortControllerName } from '../lib/useGamepad.js';
import Game2048 from './Game2048.vue';

const props = defineProps({
  isOpen: { type: Boolean, default: false },
  instance: { type: Object, default: null },
  serverAddress: { type: String, default: '' },
});

const emit = defineEmits(['close']);

const step = ref('select'); // 'select' | 'configure'
const playerCount = ref(2);
const selectedLayout = ref('twoPlayerVertical');
const kbmPlayerIndex = ref(0);
const availableAccounts = ref([]);
const launching = ref(false);
const stopping = ref(false);
const loggingIn = ref(false);
const gameRefs = [];

function setGameRef(idx, el) {
  gameRefs[idx] = el || null;
}

// 1 = Red, 2 = Green, 3 = Blue, 4 = Yellow
const slotMeta = [
  { color: '#ef4444', readyBorder: 'border-red-500/70 bg-red-500/10' },
  { color: '#22c55e', readyBorder: 'border-green-500/70 bg-green-500/10' },
  { color: '#3b82f6', readyBorder: 'border-blue-500/70 bg-blue-500/10' },
  { color: '#eab308', readyBorder: 'border-yellow-400/70 bg-yellow-400/10' },
];

const silhouetteSrc = ref([null, null, null, null]);
const playerPoseSrc = ref([null, null, null, null]);

const sessionStatus = ref({
  isActive: false,
  layout: null,
  playerCount: 0,
  pids: [],
});

const players = ref([
  { playerIndex: 0, accountUuid: '', name: '', controllerId: null, controllerName: null, renderDistance: 8, memoryGb: 4, ready: false },
  { playerIndex: 1, accountUuid: '', name: '', controllerId: null, controllerName: null, renderDistance: 6, memoryGb: 2, ready: false },
  { playerIndex: 2, accountUuid: '', name: '', controllerId: null, controllerName: null, renderDistance: 6, memoryGb: 2, ready: false },
  { playerIndex: 3, accountUuid: '', name: '', controllerId: null, controllerName: null, renderDistance: 6, memoryGb: 2, ready: false },
]);

const activePlayersList = computed(() => players.value.slice(0, playerCount.value));
const totalRamRequested = computed(() => activePlayersList.value.reduce((sum, p) => sum + (p.memoryGb || 0), 0));
const readyCount = computed(() => activePlayersList.value.filter((p) => p.ready && p.accountUuid).length);

const canLaunch = computed(() => {
  if (availableAccounts.value.length < playerCount.value) return false;
  const usedUuids = new Set();
  for (const p of activePlayersList.value) {
    if (!p.accountUuid || !p.ready) return false;
    if (usedUuids.has(p.accountUuid)) return false;
    usedUuids.add(p.accountUuid);
  }
  return true;
});

// Controller composable for pairing & ready-up
const { gamepads, usingGamepad, glyphs, scanGamepads } = useGamepad({
  onButtonPress({ gamepadId, gamepadIndex, shortName, buttonIndex }) {
    if (!props.isOpen) return;
    if (step.value === 'select') {
      if (buttonIndex === 0) selectCountAndContinue(playerCount.value);
      else if (buttonIndex === 1) close();
      return;
    }
    // Step 2: Check if this controller is already assigned
    const assignedIdx = activePlayersList.value.findIndex((p, idx) => idx !== kbmPlayerIndex.value && p.controllerId === gamepadId);
    if (assignedIdx !== -1) {
      const assigned = activePlayersList.value[assignedIdx];
      if (buttonIndex === 0 && assigned.accountUuid && !assigned.ready) {
        assigned.ready = true;
      } else if (buttonIndex === 1) {
        if (assigned.ready) assigned.ready = false;
        else step.value = 'select';
      } else if (buttonIndex === 9 && canLaunch.value) {
        launchSession();
      }
      return;
    }
    // Otherwise bind to first open non-KBM slot
    const openSlot = activePlayersList.value.find((p, idx) => idx !== kbmPlayerIndex.value && !p.controllerId);
    if (openSlot) {
      openSlot.controllerId = gamepadId;
      openSlot.controllerName = shortName || getShortControllerName(gamepadId, gamepadIndex);
    }
  },
  onDirection(dir, gp) {
    if (!props.isOpen) return;
    if (step.value === 'select') {
      if (dir === 'left') playerCount.value = Math.max(2, playerCount.value - 1);
      if (dir === 'right') playerCount.value = Math.min(4, playerCount.value + 1);
      return;
    }
    // Route controller D-pad/stick to that player's 2048 board once they are Ready
    const assignedIdx = activePlayersList.value.findIndex((p, idx) => idx !== kbmPlayerIndex.value && p.controllerId === gp.id);
    if (assignedIdx !== -1 && activePlayersList.value[assignedIdx].ready) {
      gameRefs[assignedIdx]?.move?.(dir);
    }
  },
});

function getControllerLabel(id) {
  if (!id) return '';
  const match = gamepads.value.find((g) => g.id === id);
  return match ? match.shortName : getShortControllerName(id, 0);
}

function getPickerPoseSrc(idx) {
  return playerPoseSrc.value[idx] || silhouetteSrc.value[idx] || '';
}

function initSilhouettes() {
  silhouetteSrc.value = [0, 1, 2, 3].map((i) =>
    renderSilhouettePose(i, { tint: slotMeta[i].color })
  );
}

async function refreshPoses() {
  const activeSkin = getCachedActiveSkin();
  for (let i = 0; i < 4; i++) {
    const p = players.value[i];
    if (!p.accountUuid) {
      playerPoseSrc.value[i] = silhouetteSrc.value[i];
      continue;
    }
    // P1 uses local cached active skin if available; others fall back to Minotar skin URL by username
    const skinUrl =
      i === 0 && activeSkin?.dataUrl
        ? activeSkin.dataUrl
        : p.name
          ? `https://minotar.net/skin/${encodeURIComponent(p.name)}`
          : null;
    const variant = i === 0 && activeSkin?.variant ? activeSkin.variant : 'classic';
    playerPoseSrc.value[i] = await renderSkinPose(skinUrl, i, variant, {
      outlineColor: slotMeta[i].color,
    });
  }
}

function selectCountAndContinue(count) {
  setPlayerCount(count);
  step.value = 'configure';
}

function isDuplicateAccount(uuid, currentIdx) {
  if (!uuid) return false;
  return activePlayersList.value.some((p, idx) => idx !== currentIdx && p.accountUuid === uuid);
}

function isAccountUsedByOther(uuid, currentIdx) {
  return activePlayersList.value.some((p, idx) => idx !== currentIdx && p.accountUuid === uuid);
}

async function onAccountSelected(player, idx) {
  const acc = availableAccounts.value.find((a) => a.uuid === player.accountUuid);
  player.name = acc ? acc.username : '';
  if (!player.accountUuid) player.ready = false;
  await refreshPoses();
}

async function loadAccounts() {
  try {
    const list = (await api.listAccounts()) || [];
    availableAccounts.value = list;
    players.value.forEach((p, idx) => {
      if (!p.accountUuid && idx < list.length) {
        p.accountUuid = list[idx].uuid;
        p.name = list[idx].username;
      }
    });
    await refreshPoses();
  } catch (e) {
    console.error('Failed to load accounts:', e);
  }
}

async function addAccount() {
  loggingIn.value = true;
  try {
    const session = await api.loginMicrosoft();
    if (session) {
      await loadAccounts();
      const targetPlayer = activePlayersList.value.find(
        (p, idx) => !p.accountUuid || isDuplicateAccount(p.accountUuid, idx)
      );
      if (targetPlayer) {
        targetPlayer.accountUuid = session.uuid;
        targetPlayer.name = session.username;
      }
      await refreshPoses();
      window.dispatchEvent(new CustomEvent('accounts-updated'));
    }
  } catch (e) {
    console.error('Login error:', e);
  } finally {
    loggingIn.value = false;
  }
}

function setPlayerCount(count) {
  playerCount.value = count;
  if (count === 2) {
    if (selectedLayout.value !== 'twoPlayerHorizontal') selectedLayout.value = 'twoPlayerVertical';
  } else if (count === 3) {
    selectedLayout.value = 'threePlayerGrid';
  } else {
    selectedLayout.value = 'fourPlayerGrid';
  }
  activePlayersList.value.forEach((p) => {
    if (!p.accountUuid) {
      const unused = availableAccounts.value.find(
        (a) => !activePlayersList.value.some((other) => other.accountUuid === a.uuid)
      );
      if (unused) {
        p.accountUuid = unused.uuid;
        p.name = unused.username;
      }
    }
  });
  void refreshPoses();
}

async function refreshStatus() {
  try {
    if (api.getCouchCoopStatus) {
      sessionStatus.value = await api.getCouchCoopStatus();
    }
  } catch {
    /* ignore */
  }
}

async function launchSession() {
  if (!canLaunch.value || !props.instance) return;
  launching.value = true;
  try {
    const request = {
      instanceId: props.instance.id,
      serverAddress: props.serverAddress || null,
      layout: selectedLayout.value,
      players: activePlayersList.value.map((p, idx) => ({
        playerIndex: idx,
        accountUuid: p.accountUuid,
        name: p.name,
        controllerId: idx === kbmPlayerIndex.value ? null : p.controllerId,
        controllerName: idx === kbmPlayerIndex.value ? null : p.controllerName,
        renderDistance: p.renderDistance,
        memoryGb: p.memoryGb,
      })),
    };
    sessionStatus.value = await api.launchCouchCoopSession(request);
    close();
  } catch (e) {
    console.error('Failed to launch split-screen:', e);
    window.dispatchEvent(new CustomEvent('zircon-status', { detail: `Split-screen launch failed: ${e}` }));
  } finally {
    launching.value = false;
  }
}

async function stopSession() {
  stopping.value = true;
  try {
    await api.stopCouchCoopSession();
    await refreshStatus();
  } catch (e) {
    console.error('Failed to stop split-screen:', e);
  } finally {
    stopping.value = false;
  }
}

function close() {
  emit('close');
}

function onCoopStarted(e) {
  if (e?.detail) sessionStatus.value = e.detail;
}
function onCoopStopped() {
  sessionStatus.value = { isActive: false, layout: null, playerCount: 0, pids: [] };
}

onMounted(() => {
  initSilhouettes();
  loadAccounts();
  refreshStatus();
  window.addEventListener('couch-coop-started', onCoopStarted);
  window.addEventListener('couch-coop-stopped', onCoopStopped);
});

onUnmounted(() => {
  window.removeEventListener('couch-coop-started', onCoopStarted);
  window.removeEventListener('couch-coop-stopped', onCoopStopped);
});

watch(
  () => props.isOpen,
  (open) => {
    if (open) {
      step.value = 'select';
      loadAccounts();
      refreshStatus();
      scanGamepads();
    }
  }
);
</script>

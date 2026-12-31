<template>
  <div
    class="game-2048-container z-card flex flex-col h-full select-none rounded-2xl transition-all duration-300"
    :class="[embedded ? 'bg-well/35' : '', compact ? 'p-2.5' : 'p-4']"
  >
    <!-- Header: Title, Scores, Actions -->
    <div class="flex items-center justify-between gap-2" :class="compact ? 'mb-1.5' : 'mb-3'">
      <div class="flex items-center gap-2 min-w-0">
        <div
          class="flex h-6 w-6 items-center justify-center rounded-lg border shrink-0"
          :style="playerColor ? { borderColor: playerColor, backgroundColor: `${playerColor}22`, color: playerColor } : {}"
          :class="!playerColor ? 'bg-accent/15 border-accent/35 text-accent-bright' : ''"
        >
          <span v-if="playerLabel" class="text-[10px] font-black font-mono leading-none">{{ playerLabel }}</span>
          <svg v-else class="h-3.5 w-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <rect x="3" y="3" width="7" height="7" rx="1.5" stroke-width="2" />
            <rect x="14" y="3" width="7" height="7" rx="1.5" stroke-width="2" />
            <rect x="14" y="14" width="7" height="7" rx="1.5" stroke-width="2" />
            <rect x="3" y="14" width="7" height="7" rx="1.5" stroke-width="2" />
          </svg>
        </div>
        <div class="min-w-0">
          <div class="flex items-center gap-1.5">
            <span class="text-xs font-black tracking-wider uppercase font-mono" :style="playerColor ? { color: playerColor } : {}" :class="!playerColor ? 'text-accent-bright' : ''">2048</span>
            <span v-if="!compact" class="text-[9px] px-1.5 py-0.5 rounded-full bg-accent/15 text-accent-bright font-bold tracking-tight border border-accent/35">
              {{ $t('game_2048.badge') || $t('game_2048.minigame') }}
            </span>
          </div>
          <p v-if="!compact" class="text-[10px] text-slate-400 font-medium leading-none mt-0.5">{{ $t('game_2048.tagline') }}</p>
        </div>
      </div>

      <div class="flex items-center gap-2">
        <!-- Score & Best Boxes -->
        <div class="flex gap-1.5">
          <div class="px-2.5 py-1 rounded-xl bg-well/65 border border-white/10 text-center min-w-[52px] shadow-sm">
            <span class="block text-[8px] uppercase tracking-wider text-slate-400 font-bold">{{ $t('game_2048.score') }}</span>
            <span class="block text-xs font-black text-accent-bright font-mono leading-none mt-0.5 tabular-nums">{{ score }}</span>
          </div>
          <div class="px-2.5 py-1 rounded-xl bg-well/65 border border-emerald-500/25 text-center min-w-[52px] shadow-sm">
            <span class="block text-[8px] uppercase tracking-wider text-emerald-400/80 font-bold">{{ $t('game_2048.best') }}</span>
            <span class="block text-xs font-black text-emerald-300 font-mono leading-none mt-0.5 tabular-nums">{{ bestScore }}</span>
          </div>
        </div>

        <!-- Reset Button -->
        <button
          type="button"
          class="p-1.5 rounded-xl border border-white/10 bg-white/5 hover:bg-accent/20 hover:border-accent/50 text-slate-300 hover:text-white transition-all text-xs cursor-pointer"
          :title="$t('game_2048.restart_tooltip')"
          @click="resetGame"
        >
          <svg class="w-3.5 h-3.5" viewBox="0 0 20 20" fill="currentColor">
            <path fill-rule="evenodd" d="M4 2a1 1 0 011 1v2.101a7.002 7.002 0 0111.601 2.566 1 1 0 11-1.885.666A5.002 5.002 0 005.999 7H9a1 1 0 010 2H4a1 1 0 01-1-1V3a1 1 0 011-1zm.008 9.057a1 1 0 011.276.61A5.002 5.002 0 0014.001 13H11a1 1 0 110-2h5a1 1 0 011 1v5a1 1 0 11-2 0v-2.101a7.002 7.002 0 01-11.601-2.566 1 1 0 01.61-1.276z" clip-rule="evenodd" />
          </svg>
        </button>

        <!-- Hide/Close Button -->
        <button
          type="button"
          class="p-1.5 rounded-xl border border-white/10 bg-white/5 hover:bg-rose-500/20 hover:border-rose-400/60 text-slate-400 hover:text-rose-300 transition-all text-xs cursor-pointer"
          :title="$t('game_2048.close_tooltip') || $t('game_2048.minimize_tooltip')"
          @click="$emit('close')"
        >
          <svg class="w-3.5 h-3.5" viewBox="0 0 20 20" fill="currentColor">
            <path fill-rule="evenodd" d="M4.293 4.293a1 1 0 011.414 0L10 8.586l4.293-4.293a1 1 0 111.414 1.414L11.414 10l4.293 4.293a1 1 0 01-1.414 1.414L10 11.414l-4.293 4.293a1 1 0 01-1.414-1.414L8.586 10 4.293 5.707a1 1 0 010-1.414z" clip-rule="evenodd" />
          </svg>
        </button>
      </div>
    </div>

    <!-- 4x4 Square Game Board -->
    <div
      ref="boardRef"
      class="relative w-full aspect-square mx-auto bg-well/75 rounded-xl p-2 border border-white/12 shadow-inner touch-none overflow-hidden select-none"
      :class="compact ? 'max-w-[168px]' : 'max-w-[270px]'"
      tabindex="0"
      @keydown="handleKeyDown"
      @touchstart="handleTouchStart"
      @touchend="handleTouchEnd"
    >
      <!-- Background Grid (16 empty cells) -->
      <div class="grid grid-cols-4 grid-rows-4 gap-2 w-full h-full">
        <div
          v-for="i in 16"
          :key="i"
          class="rounded-lg bg-card/50 border border-white/8 w-full h-full min-h-0 min-w-0"
        />
      </div>

      <!-- Foreground Sliding Tiles Layer -->
      <div class="absolute inset-2 pointer-events-none">
        <div
          v-for="tile in activeTiles"
          :key="tile.id"
          class="tile-wrapper absolute"
          :style="getTilePositionStyle(tile.row, tile.col)"
        >
          <div
            class="tile-inner w-full h-full flex items-center justify-center rounded-lg font-bold text-center select-none shadow-md transition-colors tabular-nums"
            :class="[getTileClass(tile.value), tile.isNew ? 'tile-appear' : '', tile.isMerged ? 'tile-pop' : '']"
          >
            <span
              class="leading-none select-none font-bold"
              :class="getTileTextSize(tile.value)"
            >
              {{ tile.value }}
            </span>
          </div>
        </div>
      </div>

      <!-- Game Over Overlay -->
      <div
        v-if="gameOver"
        class="absolute inset-0 z-20 bg-bg/85 backdrop-blur-md rounded-xl flex flex-col items-center justify-center p-4 text-center animate-fade-in border border-rose-500/35"
      >
        <span class="text-[10px] font-black uppercase tracking-widest text-rose-400 mb-1">{{ $t('game_2048.game_over') }}</span>
        <p class="text-sm font-extrabold text-white mb-3">{{ $t('game_2048.no_moves') || $t('game_2048.no_more_moves') }}</p>
        <button
          type="button"
          class="z-btn-accent text-xs font-bold px-4 py-1.5 rounded-xl shadow-lg transition-all active:scale-95"
          @click="resetGame"
        >
          {{ $t('game_2048.try_again') }}
        </button>
      </div>

      <!-- Win Overlay (2048 reached) -->
      <div
        v-else-if="gameWon && !dismissedWin"
        class="absolute inset-0 z-20 bg-bg/85 backdrop-blur-md rounded-xl flex flex-col items-center justify-center p-4 text-center animate-fade-in border border-accent/45 shadow-[0_0_25px_var(--color-accent-glow)]"
      >
        <span class="text-[10px] font-black uppercase tracking-widest text-accent-bright mb-1">{{ $t('game_2048.victory') }}</span>
        <p class="text-sm font-extrabold text-white mb-3">{{ $t('game_2048.reached_2048') }}</p>
        <div class="flex gap-2">
          <button
            type="button"
            class="z-btn-ghost text-[11px] font-bold px-3 py-1.5 rounded-xl border border-white/15 text-slate-300 hover:text-white"
            @click="dismissedWin = true"
          >
            {{ $t('game_2048.keep_going') }}
          </button>
          <button
            type="button"
            class="z-btn-accent text-[11px] font-bold px-3 py-1.5 rounded-xl shadow-md"
            @click="resetGame"
          >
            {{ $t('game_2048.new_game') }}
          </button>
        </div>
      </div>
    </div>

    <!-- Footer Controls Hint -->
    <div v-if="!compact" class="mt-2.5 flex items-center justify-between text-[10px] text-slate-400 font-mono px-1">
      <span class="flex items-center gap-1">
        <kbd class="px-1.5 py-0.5 rounded bg-white/5 border border-white/12 text-accent-bright font-sans font-bold text-[9px]">↑</kbd>
        <kbd class="px-1.5 py-0.5 rounded bg-white/5 border border-white/12 text-accent-bright font-sans font-bold text-[9px]">↓</kbd>
        <kbd class="px-1.5 py-0.5 rounded bg-white/5 border border-white/12 text-accent-bright font-sans font-bold text-[9px]">←</kbd>
        <kbd class="px-1.5 py-0.5 rounded bg-white/5 border border-white/12 text-accent-bright font-sans font-bold text-[9px]">→</kbd>
        <span class="ml-1 text-slate-500">{{ $t('game_2048.wasd_hint') || $t('game_2048.or_wasd') }}</span>
      </span>
      <span class="text-slate-500 hover:text-slate-300 cursor-pointer transition-colors" @click="$emit('close')">
        {{ $t('game_2048.hide') }}
      </span>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from 'vue';

const props = defineProps({
  embedded: {
    type: Boolean,
    default: false,
  },
  compact: {
    type: Boolean,
    default: false,
  },
  storageKeyPrefix: {
    type: String,
    default: 'zircon_2048',
  },
  playerLabel: {
    type: String,
    default: '',
  },
  playerColor: {
    type: String,
    default: '',
  },
});

const emit = defineEmits(['close']);

const boardRef = ref(null);

let nextTileId = 1;
const activeTiles = ref([]);

const score = ref(0);
const bestScore = ref(0);
const gameOver = ref(false);
const gameWon = ref(false);
const dismissedWin = ref(false);

const STORAGE_STATE_KEY = `${props.storageKeyPrefix}_state`;
const STORAGE_BEST_KEY = `${props.storageKeyPrefix}_best`;

// --- Responsive Tile Position Style ---
function getTilePositionStyle(row, col) {
  return {
    width: 'calc((100% - 24px) / 4)',
    height: 'calc((100% - 24px) / 4)',
    transform: `translate(calc(${col} * (100% + 8px)), calc(${row} * (100% + 8px)))`,
  };
}

function isPlayableBoard(tiles) {
  if (!Array.isArray(tiles) || tiles.length === 0) return false;
  const grid = Array.from({ length: 4 }, () => [0, 0, 0, 0]);
  const seen = new Set();
  for (const t of tiles) {
    if (
      !t ||
      !Number.isInteger(t.row) ||
      !Number.isInteger(t.col) ||
      t.row < 0 ||
      t.row > 3 ||
      t.col < 0 ||
      t.col > 3 ||
      typeof t.value !== 'number' ||
      t.value < 2 ||
      (t.value & (t.value - 1)) !== 0
    ) {
      return false;
    }
    const key = `${t.row}-${t.col}`;
    if (seen.has(key)) return false;
    seen.add(key);
    grid[t.row][t.col] = t.value;
  }
  if (tiles.length < 16) return true;
  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 4; c++) {
      const val = grid[r][c];
      if (val === 0) return true;
      if (r < 3 && grid[r + 1][c] === val) return true;
      if (c < 3 && grid[r][c + 1] === val) return true;
    }
  }
  return false;
}

// --- Initialization & State Persistence ---
function loadSavedGame() {
  try {
    const savedBest = localStorage.getItem(STORAGE_BEST_KEY);
    if (savedBest) {
      bestScore.value = parseInt(savedBest, 10) || 0;
    }

    const savedState = localStorage.getItem(STORAGE_STATE_KEY);
    if (savedState) {
      const parsed = JSON.parse(savedState);
      if (
        !parsed.gameOver &&
        isPlayableBoard(parsed.tiles)
      ) {
        activeTiles.value = parsed.tiles.map((t) => ({
          id: nextTileId++,
          value: t.value,
          row: t.row,
          col: t.col,
        }));
        score.value = parsed.score || 0;
        gameOver.value = false;
        gameWon.value = parsed.gameWon || false;
        dismissedWin.value = parsed.dismissedWin || false;
        return;
      }
    }
  } catch {
    // Ignore storage errors and start fresh
  }
  startNewGame();
}

function saveGameState() {
  try {
    if (score.value > bestScore.value) {
      bestScore.value = score.value;
      localStorage.setItem(STORAGE_BEST_KEY, bestScore.value.toString());
    }
    localStorage.setItem(
      STORAGE_STATE_KEY,
      JSON.stringify({
        tiles: activeTiles.value.map((t) => ({
          value: t.value,
          row: t.row,
          col: t.col,
        })),
        score: score.value,
        gameOver: gameOver.value,
        gameWon: gameWon.value,
        dismissedWin: dismissedWin.value,
      })
    );
  } catch {
    // Ignore storage errors
  }
}

function startNewGame() {
  activeTiles.value = [];
  score.value = 0;
  gameOver.value = false;
  gameWon.value = false;
  dismissedWin.value = false;
  spawnTile();
  spawnTile();
  saveGameState();
}

function resetGame() {
  startNewGame();
  focusBoard();
}

function focusBoard() {
  if (boardRef.value) {
    boardRef.value.focus();
  }
}

// --- Spawning Tiles ---
function spawnTile() {
  const occupied = new Set(activeTiles.value.map((t) => `${t.row}-${t.col}`));
  const emptyCells = [];

  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 4; c++) {
      if (!occupied.has(`${r}-${c}`)) {
        emptyCells.push({ row: r, col: c });
      }
    }
  }

  if (emptyCells.length === 0) return;
  const rand = emptyCells[Math.floor(Math.random() * emptyCells.length)];
  const newTile = {
    id: nextTileId++,
    value: Math.random() < 0.9 ? 2 : 4,
    row: rand.row,
    col: rand.col,
    isNew: true,
  };
  activeTiles.value.push(newTile);
}

// --- Sliding Movement with CSS Transition ---
function move(direction) {
  if (gameOver.value) return;

  // Clear previous transient animation flags
  for (const t of activeTiles.value) {
    t.isNew = false;
    t.isMerged = false;
  }

  // Build current 4x4 matrix of tile references
  const grid = Array.from({ length: 4 }, () => [null, null, null, null]);
  for (const tile of activeTiles.value) {
    grid[tile.row][tile.col] = tile;
  }

  let anyMoved = false;
  let scoreGained = 0;
  const tilesToRemove = new Set();
  const tilesToAdd = [];

  const isHorizontal = direction === 'left' || direction === 'right';
  const isForward = direction === 'right' || direction === 'down';

  for (let line = 0; line < 4; line++) {
    // Collect non-empty tiles along line in directional order
    const lineTiles = [];
    for (let i = 0; i < 4; i++) {
      const pos = isForward ? 3 - i : i;
      const tile = isHorizontal ? grid[line][pos] : grid[pos][line];
      if (tile) lineTiles.push(tile);
    }

    let targetIdx = 0;
    let i = 0;
    while (i < lineTiles.length) {
      const current = lineTiles[i];
      const targetPos = isForward ? 3 - targetIdx : targetIdx;

      if (i + 1 < lineTiles.length && lineTiles[i].value === lineTiles[i + 1].value) {
        const nextTile = lineTiles[i + 1];
        const mergedValue = current.value * 2;
        scoreGained += mergedValue;

        const targetRow = isHorizontal ? line : targetPos;
        const targetCol = isHorizontal ? targetPos : line;

        if (current.row !== targetRow || current.col !== targetCol) {
          current.row = targetRow;
          current.col = targetCol;
          anyMoved = true;
        }
        if (nextTile.row !== targetRow || nextTile.col !== targetCol) {
          nextTile.row = targetRow;
          nextTile.col = targetCol;
          anyMoved = true;
        }

        tilesToRemove.add(current.id);
        tilesToRemove.add(nextTile.id);

        tilesToAdd.push({
          id: nextTileId++,
          value: mergedValue,
          row: targetRow,
          col: targetCol,
          isMerged: true,
        });

        if (mergedValue === 2048) gameWon.value = true;
        i += 2;
      } else {
        const targetRow = isHorizontal ? line : targetPos;
        const targetCol = isHorizontal ? targetPos : line;

        if (current.row !== targetRow || current.col !== targetCol) {
          current.row = targetRow;
          current.col = targetCol;
          anyMoved = true;
        }
        i += 1;
      }
      targetIdx++;
    }
  }

  if (anyMoved) {
    activeTiles.value = activeTiles.value.filter((t) => !tilesToRemove.has(t.id));
    activeTiles.value.push(...tilesToAdd);

    score.value += scoreGained;
    if (score.value > bestScore.value) {
      bestScore.value = score.value;
    }

    spawnTile();
    checkGameOver();
    saveGameState();
  }
}

function checkGameOver() {
  if (activeTiles.value.length < 16) return;

  const grid = Array.from({ length: 4 }, () => [0, 0, 0, 0]);
  for (const t of activeTiles.value) {
    grid[t.row][t.col] = t.value;
  }

  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 4; c++) {
      const val = grid[r][c];
      if (val === 0) return;
      if (r < 3 && grid[r + 1][c] === val) return;
      if (c < 3 && grid[r][c + 1] === val) return;
    }
  }

  gameOver.value = true;
}

// --- Key & Touch Handlers ---
function handleKeyDown(e) {
  const tag = e.target?.tagName?.toLowerCase();
  if (tag === 'input' || tag === 'textarea' || e.target?.isContentEditable) {
    return;
  }

  const key = e.key.toLowerCase();
  if (['arrowleft', 'arrowright', 'arrowup', 'arrowdown', 'a', 'd', 'w', 's'].includes(key)) {
    e.preventDefault();
  }

  if (key === 'arrowleft' || key === 'a') {
    move('left');
  } else if (key === 'arrowright' || key === 'd') {
    move('right');
  } else if (key === 'arrowup' || key === 'w') {
    move('up');
  } else if (key === 'arrowdown' || key === 's') {
    move('down');
  }
}

let touchStartX = 0;
let touchStartY = 0;

function handleTouchStart(e) {
  if (e.touches.length === 1) {
    touchStartX = e.touches[0].clientX;
    touchStartY = e.touches[0].clientY;
  }
}

function handleTouchEnd(e) {
  if (e.changedTouches.length === 1) {
    const deltaX = e.changedTouches[0].clientX - touchStartX;
    const deltaY = e.changedTouches[0].clientY - touchStartY;
    const minSwipeDist = 25;

    if (Math.abs(deltaX) > Math.abs(deltaY)) {
      if (Math.abs(deltaX) > minSwipeDist) {
        move(deltaX > 0 ? 'right' : 'left');
      }
    } else {
      if (Math.abs(deltaY) > minSwipeDist) {
        move(deltaY > 0 ? 'down' : 'up');
      }
    }
  }
}

// --- Tile Styling (Theme-Reactive Specular Gem Progression) ---
function getTileClass(val) {
  switch (val) {
    case 2:
      return 'z-tile z-tile-2';
    case 4:
      return 'z-tile z-tile-4';
    case 8:
      return 'z-tile z-tile-8';
    case 16:
      return 'z-tile z-tile-16';
    case 32:
      return 'z-tile z-tile-32';
    case 64:
      return 'z-tile z-tile-64 font-extrabold';
    case 128:
      return 'z-tile z-tile-128 font-extrabold';
    case 256:
      return 'z-tile z-tile-256 font-black';
    case 512:
      return 'z-tile z-tile-512 font-black';
    case 1024:
      return 'z-tile z-tile-1024 font-black';
    case 2048:
      return 'z-tile z-tile-2048 font-black animate-pulse';
    default:
      return 'z-tile z-tile-max font-black';
  }
}

function getTileTextSize(val) {
  if (val < 100) return 'text-base sm:text-lg';
  if (val < 1000) return 'text-sm sm:text-base';
  if (val < 10000) return 'text-xs';
  return 'text-[10px]';
}

onMounted(() => {
  loadSavedGame();
  if (!props.compact) {
    window.addEventListener('keydown', handleKeyDown);
  }
});

onUnmounted(() => {
  if (!props.compact) {
    window.removeEventListener('keydown', handleKeyDown);
  }
});

defineExpose({
  move,
  resetGame,
  focusBoard,
});
</script>

<style scoped>
.game-2048-container:focus,
.game-2048-container *:focus {
  outline: none;
}

/* Sliding wrapper: smoothly glides across X & Y coordinates */
.tile-wrapper {
  transition: transform 120ms cubic-bezier(0.25, 1, 0.5, 1);
  will-change: transform;
}

.z-tile {
  border: 1px solid rgba(255, 255, 255, 0.14);
  color: #f8fafc;
}
.z-tile-2 {
  background: rgba(var(--color-accent-comma, 71, 210, 201), 0.12);
  border-color: rgba(var(--color-accent-comma, 71, 210, 201), 0.28);
}
.z-tile-4 {
  background: rgba(var(--color-accent-comma, 71, 210, 201), 0.22);
  border-color: rgba(var(--color-accent-comma, 71, 210, 201), 0.38);
}
.z-tile-8 {
  background: linear-gradient(135deg, rgba(var(--color-accent-comma, 71, 210, 201), 0.34), rgba(var(--accent-skew-1-rgb, 45, 212, 191), 0.24));
  border-color: rgba(var(--accent-skew-1-rgb, 45, 212, 191), 0.45);
}
.z-tile-16 {
  background: linear-gradient(135deg, rgba(var(--color-accent-comma, 71, 210, 201), 0.48), rgba(var(--accent-skew-2-rgb, 99, 102, 241), 0.34));
  border-color: rgba(var(--accent-skew-2-rgb, 99, 102, 241), 0.55);
}
.z-tile-32 {
  background: linear-gradient(135deg, rgba(var(--accent-skew-1-rgb, 45, 212, 191), 0.58), rgba(var(--color-accent-comma, 71, 210, 201), 0.48));
  border-color: rgba(255, 255, 255, 0.32);
}
.z-tile-64 {
  background: linear-gradient(135deg, rgba(var(--accent-skew-2-rgb, 99, 102, 241), 0.72), rgba(var(--color-accent-comma, 71, 210, 201), 0.65));
  border-color: rgba(255, 255, 255, 0.38);
  box-shadow: 0 4px 14px var(--color-accent-glow);
}
.z-tile-128 {
  background: linear-gradient(135deg, var(--color-accent), rgb(var(--accent-skew-1-rgb, 45 212 191)));
  color: var(--color-accent-ink, #022623);
  border-color: rgba(255, 255, 255, 0.5);
  box-shadow: 0 6px 18px var(--color-accent-glow);
}
.z-tile-256 {
  background: linear-gradient(135deg, var(--color-accent-bright), rgb(var(--accent-skew-2-rgb, 99 102 241)));
  color: var(--color-accent-ink, #022623);
  border-color: rgba(255, 255, 255, 0.65);
  box-shadow: 0 8px 20px var(--color-accent-glow-strong);
}
.z-tile-512 {
  background: linear-gradient(135deg, rgb(var(--accent-skew-1-rgb, 45 212 191)), var(--color-accent-bright));
  color: var(--color-accent-ink, #022623);
  border-color: rgba(255, 255, 255, 0.8);
  box-shadow: 0 8px 22px var(--color-accent-glow-strong);
}
.z-tile-1024 {
  background: linear-gradient(135deg, #ffffff 0%, var(--color-accent-bright) 55%, var(--color-accent) 100%);
  color: var(--color-accent-ink, #022623);
  border: 1.5px solid rgba(255, 255, 255, 0.85);
  box-shadow: 0 10px 24px var(--color-accent-glow-strong);
}
.z-tile-2048,
.z-tile-max {
  background: linear-gradient(135deg, #ffffff 0%, var(--color-accent-bright) 45%, rgb(var(--accent-skew-1-rgb, 45 212 191)) 100%);
  color: var(--color-accent-ink, #022623);
  border: 2px solid #ffffff;
  box-shadow: 0 0 26px var(--color-accent-glow-strong);
}

/* Pop-in spawn animation on inner tile */
@keyframes tileAppear {
  0% {
    opacity: 0;
    transform: scale(0);
  }
  100% {
    opacity: 1;
    transform: scale(1);
  }
}

.tile-appear {
  animation: tileAppear 140ms ease-out forwards;
}

/* Merge pop animation on inner tile */
@keyframes tilePop {
  0% {
    transform: scale(0.85);
  }
  50% {
    transform: scale(1.15);
  }
  100% {
    transform: scale(1);
  }
}

.tile-pop {
  animation: tilePop 160ms ease-out forwards;
}

@keyframes fadeIn {
  from {
    opacity: 0;
    transform: scale(0.95);
  }
  to {
    opacity: 1;
    transform: scale(1);
  }
}

.animate-fade-in {
  animation: fadeIn 0.2s ease-out forwards;
}
</style>

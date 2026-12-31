<template>
  <div class="z-card rounded-2xl p-3 flex flex-col gap-2.5 select-none">
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-2">
        <span class="text-xs font-black tracking-wider uppercase font-mono text-accent-bright">Quad-Pong</span>
        <span class="text-[10px] px-1.5 py-0.5 rounded-full bg-accent/15 border border-accent/35 text-accent-bright font-mono">
          {{ activeCount }}P
        </span>
      </div>
      <div class="flex items-center gap-1.5">
        <button
          type="button"
          class="px-2 py-0.5 rounded-lg text-[10px] font-semibold bg-white/5 hover:bg-white/10 border border-white/10 text-slate-200 cursor-pointer"
          @click="resetRound"
        >
          Reset
        </button>
        <button
          type="button"
          class="px-2 py-0.5 rounded-lg text-[10px] font-semibold bg-white/5 hover:bg-rose-500/20 border border-white/10 text-slate-400 hover:text-rose-300 cursor-pointer"
          @click="$emit('close')"
        >
          ✕
        </button>
      </div>
    </div>

    <canvas
      ref="canvasRef"
      width="320"
      height="320"
      class="w-full max-w-[320px] aspect-square mx-auto rounded-xl bg-well/90 border border-white/10 block"
    />

    <div class="flex items-center justify-between text-[10px] font-mono text-slate-400 px-1 flex-wrap gap-1">
      <span class="text-purple-300">P1: {{ scores[0] }}</span>
      <span class="text-amber-300">P2: {{ scores[1] }}</span>
      <span v-if="activeCount >= 3" class="text-cyan-300">P3: {{ scores[2] }}</span>
      <span v-if="activeCount >= 4" class="text-rose-300">P4: {{ scores[3] }}</span>
    </div>
    <div class="text-[10px] text-center text-slate-500">
      P1: W/S or ↑/↓ · P2–P4: Controllers (Left Stick / D-Pad)
    </div>
  </div>
</template>

<script setup>
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';

const props = defineProps({
  playerCount: { type: Number, default: 2 },
  gamepads: { type: Array, default: () => [] },
});

defineEmits(['close']);

const canvasRef = ref(null);
const activeCount = computed(() => Math.min(4, Math.max(2, props.playerCount || 2)));
const scores = ref([0, 0, 0, 0]);

const COLORS = ['#c084fc', '#fbbf24', '#22d3ee', '#fb7185'];
const SIZE = 320;
const PADDLE_LEN = 66;
const PADDLE_THICK = 8;

const paddles = [0.5, 0.5, 0.5, 0.5]; // normalized 0..1 along edge
const ball = { x: SIZE / 2, y: SIZE / 2, vx: 2.3, vy: 1.7, r: 6 };
const keys = new Set();
let rafId = null;

function resetBall() {
  ball.x = SIZE / 2;
  ball.y = SIZE / 2;
  const angle = (Math.random() * Math.PI * 0.6 - Math.PI * 0.3) + (Math.random() < 0.5 ? 0 : Math.PI);
  const speed = 2.6;
  ball.vx = Math.cos(angle) * speed;
  ball.vy = Math.sin(angle) * speed;
}

function resetRound() {
  scores.value = [0, 0, 0, 0];
  paddles[0] = 0.5;
  paddles[1] = 0.5;
  paddles[2] = 0.5;
  paddles[3] = 0.5;
  resetBall();
}

function clamp01(v) {
  return Math.max(0.12, Math.min(0.88, v));
}

function stepAndDraw() {
  const ctx = canvasRef.value?.getContext('2d');
  if (!ctx) return;

  // Input: P1 keyboard
  const step = 0.022;
  if (keys.has('w') || keys.has('arrowup')) paddles[0] = clamp01(paddles[0] - step);
  if (keys.has('s') || keys.has('arrowdown')) paddles[0] = clamp01(paddles[0] + step);

  // Input: controllers for P2-P4 (or P1 if no KBM move)
  const rawPads = typeof navigator !== 'undefined' && navigator.getGamepads ? navigator.getGamepads() : [];
  for (let i = 0; i < 3; i++) {
    const gp = rawPads[i];
    if (!gp || !gp.connected) continue;
    const playerIdx = i + 1;
    if (playerIdx >= activeCount.value) break;
    const axis = playerIdx === 1 ? gp.axes?.[1] ?? 0 : gp.axes?.[0] ?? 0;
    const dNeg = playerIdx === 1 ? gp.buttons?.[12]?.pressed : gp.buttons?.[14]?.pressed;
    const dPos = playerIdx === 1 ? gp.buttons?.[13]?.pressed : gp.buttons?.[15]?.pressed;
    if (Math.abs(axis) > 0.2) paddles[playerIdx] = clamp01(paddles[playerIdx] + axis * 0.026);
    else if (dNeg) paddles[playerIdx] = clamp01(paddles[playerIdx] - step);
    else if (dPos) paddles[playerIdx] = clamp01(paddles[playerIdx] + step);
  }

  // Ball physics
  ball.x += ball.vx;
  ball.y += ball.vy;

  const p0Center = paddles[0] * SIZE;
  const p1Center = paddles[1] * SIZE;
  const p2Center = paddles[2] * SIZE;
  const p3Center = paddles[3] * SIZE;

  // Left wall (P1)
  if (ball.x - ball.r <= PADDLE_THICK + 6) {
    if (Math.abs(ball.y - p0Center) <= PADDLE_LEN / 2 + ball.r) {
      ball.vx = Math.abs(ball.vx) * 1.03;
      ball.vy += ((ball.y - p0Center) / (PADDLE_LEN / 2)) * 0.8;
    } else if (ball.x < 0) {
      scores.value[1]++;
      resetBall();
    }
  }

  // Right wall (P2)
  if (ball.x + ball.r >= SIZE - PADDLE_THICK - 6) {
    if (Math.abs(ball.y - p1Center) <= PADDLE_LEN / 2 + ball.r) {
      ball.vx = -Math.abs(ball.vx) * 1.03;
      ball.vy += ((ball.y - p1Center) / (PADDLE_LEN / 2)) * 0.8;
    } else if (ball.x > SIZE) {
      scores.value[0]++;
      resetBall();
    }
  }

  // Top wall (P3 or solid wall)
  if (activeCount.value >= 3) {
    if (ball.y - ball.r <= PADDLE_THICK + 6) {
      if (Math.abs(ball.x - p2Center) <= PADDLE_LEN / 2 + ball.r) {
        ball.vy = Math.abs(ball.vy) * 1.03;
      } else if (ball.y < 0) {
        scores.value[0]++;
        resetBall();
      }
    }
  } else if (ball.y - ball.r <= 0) {
    ball.vy = Math.abs(ball.vy);
  }

  // Bottom wall (P4 or solid wall)
  if (activeCount.value >= 4) {
    if (ball.y + ball.r >= SIZE - PADDLE_THICK - 6) {
      if (Math.abs(ball.x - p3Center) <= PADDLE_LEN / 2 + ball.r) {
        ball.vy = -Math.abs(ball.vy) * 1.03;
      } else if (ball.y > SIZE) {
        scores.value[1]++;
        resetBall();
      }
    }
  } else if (ball.y + ball.r >= SIZE) {
    ball.vy = -Math.abs(ball.vy);
  }

  // Speed clamp
  const maxV = 5.2;
  ball.vx = Math.max(-maxV, Math.min(maxV, ball.vx));
  ball.vy = Math.max(-maxV, Math.min(maxV, ball.vy));

  // Render
  ctx.clearRect(0, 0, SIZE, SIZE);
  ctx.strokeStyle = 'rgba(255,255,255,0.08)';
  ctx.setLineDash([6, 6]);
  ctx.beginPath();
  ctx.moveTo(SIZE / 2, 0);
  ctx.lineTo(SIZE / 2, SIZE);
  ctx.stroke();
  ctx.setLineDash([]);

  // P1 Left
  ctx.fillStyle = COLORS[0];
  ctx.fillRect(6, p0Center - PADDLE_LEN / 2, PADDLE_THICK, PADDLE_LEN);
  // P2 Right
  ctx.fillStyle = COLORS[1];
  ctx.fillRect(SIZE - 6 - PADDLE_THICK, p1Center - PADDLE_LEN / 2, PADDLE_THICK, PADDLE_LEN);
  // P3 Top
  if (activeCount.value >= 3) {
    ctx.fillStyle = COLORS[2];
    ctx.fillRect(p2Center - PADDLE_LEN / 2, 6, PADDLE_LEN, PADDLE_THICK);
  }
  // P4 Bottom
  if (activeCount.value >= 4) {
    ctx.fillStyle = COLORS[3];
    ctx.fillRect(p3Center - PADDLE_LEN / 2, SIZE - 6 - PADDLE_THICK, PADDLE_LEN, PADDLE_THICK);
  }

  // Ball
  ctx.fillStyle = '#ffffff';
  ctx.beginPath();
  ctx.arc(ball.x, ball.y, ball.r, 0, Math.PI * 2);
  ctx.fill();

  rafId = requestAnimationFrame(stepAndDraw);
}

function onKeyDown(e) {
  keys.add(e.key.toLowerCase());
}
function onKeyUp(e) {
  keys.delete(e.key.toLowerCase());
}

onMounted(() => {
  window.addEventListener('keydown', onKeyDown);
  window.addEventListener('keyup', onKeyUp);
  resetBall();
  rafId = requestAnimationFrame(stepAndDraw);
});

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeyDown);
  window.removeEventListener('keyup', onKeyUp);
  if (rafId !== null) cancelAnimationFrame(rafId);
});
</script>

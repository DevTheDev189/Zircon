<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { useTheme, type BackgroundEngine } from '../composables/useTheme';

const props = withDefaults(
  defineProps<{
    engine?: BackgroundEngine;
    paused?: boolean;
  }>(),
  {
    paused: false,
  }
);

const { themeConfig } = useTheme();
const activeEngine = computed(() => props.engine ?? themeConfig.value.backgroundEngine);
const isPaused = computed(() => props.paused || themeConfig.value.reduceMotion || docHidden.value);

const docHidden = ref(false);
const waveCanvasRef = ref<HTMLCanvasElement | null>(null);
let animFrameId: number | null = null;

function stopVoxelWave() {
  if (animFrameId !== null) {
    cancelAnimationFrame(animFrameId);
    animFrameId = null;
  }
}

function startVoxelWave() {
  stopVoxelWave();
  if (isPaused.value || activeEngine.value !== 'voxel-wave') return;
  const canvas = waveCanvasRef.value;
  if (!canvas) return;
  const ctx = canvas.getContext('2d', { alpha: true });
  if (!ctx) return;

  const updateSize = () => {
    const rect = canvas.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    canvas.width = Math.max(1, Math.floor(rect.width * dpr));
    canvas.height = Math.max(1, Math.floor(rect.height * dpr));
  };
  updateSize();

  const cols = 42;
  const rows = 28;
  const spacingX = 46;
  const spacingZ = 36;
  const fov = 380;
  const cameraY = 135;
  const cameraZ = -120;

  const render = (timestamp: number) => {
    if (isPaused.value || activeEngine.value !== 'voxel-wave') {
      animFrameId = null;
      return;
    }
    const width = canvas.width;
    const height = canvas.height;
    ctx.clearRect(0, 0, width, height);

    const accentRgb =
      getComputedStyle(document.documentElement).getPropertyValue('--color-accent-rgb').trim() ||
      '71 210 201';
    const rgbParts = accentRgb.split(/\s+/).join(',');
    const time = timestamp * 0.0016;

    for (let iz = 0; iz < rows; iz++) {
      const z3d = iz * spacingZ;
      const zDist = z3d - cameraZ;
      if (zDist <= 1) continue;
      const scale = fov / zDist;
      const depthRatio = 1 - iz / rows;

      for (let ix = 0; ix < cols; ix++) {
        const x3d = (ix - cols / 2) * spacingX;
        const y3d =
          Math.sin(ix * 0.22 + time * 1.1) * 26 + Math.cos(iz * 0.28 + time * 0.9) * 22;
        const screenX = width / 2 + x3d * scale;
        const screenY = height * 0.65 + (y3d - cameraY) * scale;
        if (screenX < -20 || screenX > width + 20 || screenY < -20 || screenY > height + 20) {
          continue;
        }
        const size = Math.max(1, scale * 3.4);
        const alpha = Math.min(0.85, Math.max(0.06, depthRatio * 0.7));
        ctx.fillStyle = `rgba(${rgbParts},${alpha})`;
        ctx.fillRect(screenX - size * 0.5, screenY - size * 0.5, size, size);
      }
    }
    animFrameId = requestAnimationFrame(render);
  };

  animFrameId = requestAnimationFrame(render);
}

function onVisibilityChange() {
  docHidden.value = document.hidden;
}

function onResize() {
  if (activeEngine.value === 'voxel-wave') {
    startVoxelWave();
  }
}

watch([activeEngine, isPaused], () => {
  if (activeEngine.value === 'voxel-wave' && !isPaused.value) {
    nextTick(startVoxelWave);
  } else {
    stopVoxelWave();
  }
});

onMounted(() => {
  document.addEventListener('visibilitychange', onVisibilityChange);
  window.addEventListener('resize', onResize);
  if (activeEngine.value === 'voxel-wave' && !isPaused.value) {
    nextTick(startVoxelWave);
  }
});

onUnmounted(() => {
  stopVoxelWave();
  document.removeEventListener('visibilitychange', onVisibilityChange);
  window.removeEventListener('resize', onResize);
});
</script>

<template>
  <div class="z-ambient-root" :class="{ 'is-paused': isPaused }" aria-hidden="true">
    <!-- 1. DexPad Fluid SVG Waves Engine -->
    <div v-if="activeEngine === 'waves'" class="engine-layer waves-engine">
      <div class="wave-glow glow-1"></div>
      <div class="wave-glow glow-2"></div>

      <svg class="wave-svg wave-top" viewBox="0 0 2880 500" preserveAspectRatio="none">
        <defs>
          <linearGradient id="zWaveTop" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="rgba(var(--color-accent-comma), 0.30)" />
            <stop offset="50%" stop-color="rgba(var(--accent-skew-1-rgb), 0.18)" />
            <stop offset="100%" stop-color="rgba(var(--accent-skew-2-rgb), 0.10)" />
          </linearGradient>
        </defs>
        <path
          fill="url(#zWaveTop)"
          d="M0,0 L2880,0 L2880,180 C2400,280 2160,100 1920,200 C1680,300 1440,120 1200,220 C960,320 720,110 480,210 C240,310 120,130 0,230 Z"
        />
      </svg>

      <svg class="wave-svg wave-bottom" viewBox="0 0 2880 440" preserveAspectRatio="none">
        <defs>
          <linearGradient id="zWaveBottom" x1="0%" y1="100%" x2="100%" y2="0%">
            <stop offset="0%" stop-color="rgba(var(--color-accent-comma), 0.34)" />
            <stop offset="55%" stop-color="rgba(var(--accent-skew-1-rgb), 0.20)" />
            <stop offset="100%" stop-color="rgba(var(--accent-skew-2-rgb), 0.12)" />
          </linearGradient>
        </defs>
        <path
          fill="url(#zWaveBottom)"
          d="M0,210 C320,330 640,130 960,250 C1280,370 1600,150 1920,280 C2240,400 2560,160 2880,270 L2880,440 L0,440 Z"
        />
      </svg>
    </div>

    <!-- 2. DexPad Multi-Orb Engine -->
    <div v-else-if="activeEngine === 'orbs'" class="engine-layer orbs-engine">
      <div class="orb orb-1"></div>
      <div class="orb orb-2"></div>
      <div class="orb orb-3"></div>
    </div>

    <!-- 3. DexPad Geometric Shapes Engine -->
    <div v-else-if="activeEngine === 'shapes'" class="engine-layer shapes-engine">
      <div class="shape shape-diamond"></div>
      <div class="shape shape-ring"></div>
      <div class="shape shape-capsule"></div>
    </div>

    <!-- 4. Zircon 3D Voxel Dot Wave Canvas -->
    <div v-else-if="activeEngine === 'voxel-wave'" class="engine-layer voxel-engine">
      <div class="wave-glow glow-1"></div>
      <canvas ref="waveCanvasRef" class="w-full h-full block"></canvas>
    </div>

    <!-- 5. Static Minimal -->
    <div v-else class="engine-layer static-engine"></div>

    <div class="glass-ambient-veil"></div>
  </div>
</template>

<style scoped>
.z-ambient-root {
  position: fixed;
  inset: 0;
  z-index: 0;
  pointer-events: none;
  overflow: hidden;
  background-color: var(--color-bg);
}

.engine-layer {
  position: absolute;
  inset: 0;
  overflow: hidden;
}

.wave-glow {
  position: absolute;
  border-radius: 9999px;
  filter: blur(95px);
}

.glow-1 {
  width: 44rem;
  height: 24rem;
  top: -10rem;
  left: 50%;
  transform: translateX(-50%);
  background: var(--color-accent);
  opacity: 0.16;
  animation: floatSlow 14s ease-in-out infinite alternate;
}

.glow-2 {
  width: 36rem;
  height: 36rem;
  bottom: -14rem;
  right: -8rem;
  background: var(--accent-skew-1);
  opacity: 0.14;
  animation: floatSlow 18s ease-in-out infinite alternate-reverse;
}

.wave-svg {
  position: absolute;
  left: 0;
  width: 200%;
  pointer-events: none;
}

.wave-top {
  top: -2rem;
  height: 320px;
  animation: waveSlide 24s linear infinite;
}

.wave-bottom {
  bottom: -2rem;
  height: 300px;
  animation: waveSlide 30s linear infinite reverse;
}

.orb {
  position: absolute;
  border-radius: 50%;
  filter: blur(80px);
}
.orb-1 {
  width: 520px;
  height: 520px;
  top: -6%;
  left: 8%;
  background: var(--color-accent);
  opacity: 0.24;
  animation: floatSlow 15s ease-in-out infinite alternate;
}
.orb-2 {
  width: 560px;
  height: 560px;
  bottom: -10%;
  right: 6%;
  background: var(--accent-skew-1);
  opacity: 0.20;
  animation: floatSlow 19s ease-in-out infinite alternate-reverse;
}
.orb-3 {
  width: 380px;
  height: 380px;
  top: 35%;
  right: 24%;
  background: var(--accent-skew-2);
  opacity: 0.16;
  animation: floatSlow 22s ease-in-out infinite alternate;
}

.shape {
  position: absolute;
  border: 1px solid rgba(var(--color-accent-comma), 0.26);
  background: linear-gradient(135deg, rgba(var(--color-accent-comma), 0.14), transparent);
}
.shape-diamond {
  width: 240px;
  height: 240px;
  top: 12%;
  right: 14%;
  border-radius: 28px;
  transform: rotate(35deg);
  animation: floatSlow 16s ease-in-out infinite alternate;
}
.shape-ring {
  width: 320px;
  height: 320px;
  bottom: 10%;
  left: 8%;
  border-radius: 9999px;
  animation: floatSlow 20s ease-in-out infinite alternate-reverse;
}
.shape-capsule {
  width: 280px;
  height: 110px;
  top: 52%;
  left: 44%;
  border-radius: 9999px;
  transform: rotate(-18deg);
  animation: floatSlow 18s ease-in-out infinite alternate;
}

.static-engine {
  background: radial-gradient(circle at 25% 15%, rgba(var(--color-accent-comma), 0.10), transparent 55%),
    var(--color-bg);
}

.glass-ambient-veil {
  position: absolute;
  inset: 0;
  background: radial-gradient(circle at 50% 45%, transparent 30%, rgb(var(--color-bg-rgb) / 0.55) 100%);
}

.z-ambient-root.is-paused * {
  animation-play-state: paused !important;
}

@keyframes waveSlide {
  from {
    transform: translate3d(0, 0, 0);
  }
  to {
    transform: translate3d(-50%, 0, 0);
  }
}

@keyframes floatSlow {
  from {
    transform: translate3d(0, 0, 0) scale(1);
  }
  to {
    transform: translate3d(24px, -18px, 0) scale(1.06);
  }
}
</style>

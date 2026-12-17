<template>
  <div
    class="zircon-background-container pointer-events-none absolute inset-0 overflow-hidden z-0 select-none"
    :class="{ 'reduce-motion': isPaused }"
  >
    <!-- MODE 1: CUSTOM WALLPAPER (IMAGE OR LOOPING VIDEO) -->
    <template v-if="motionPreset === 'custom-wallpaper' && wallpaperSrc">
      <!-- Looping Video Wallpaper -->
      <video
        v-if="wallpaperType === 'video'"
        ref="videoRef"
        :src="wallpaperSrc"
        autoplay
        loop
        muted
        playsinline
        class="absolute inset-0 w-full h-full object-cover z-0"
      ></video>

      <!-- Static or Slow-Drift Image Wallpaper -->
      <div
        v-else
        class="absolute inset-0 w-full h-full bg-cover bg-center z-0 z-wallpaper-kenburns"
        :style="{ backgroundImage: `url('${wallpaperSrc}')` }"
      ></div>

      <!-- Dimmer Overlay to guarantee readability across all views -->
      <div
        class="absolute inset-0 bg-black z-[1] transition-opacity duration-300"
        :style="{ opacity: wallpaperDim }"
      ></div>
    </template>

    <!-- MODE 2: VOXEL DOT WAVE (REAL 3D UNDULATING MATRIX WAVE) -->
    <div
      v-else-if="motionPreset === 'voxel-wave'"
      class="absolute inset-0 z-0 overflow-hidden"
    >
      <div class="z-ambient-glow-top opacity-15"></div>
      <canvas
        ref="waveCanvasRef"
        class="absolute inset-0 w-full h-full pointer-events-none z-0"
      ></canvas>
      <!-- Radial Vignette to keep center cards high contrast -->
      <div class="absolute inset-0 bg-radial-vignette pointer-events-none z-[1]"></div>
    </div>

    <!-- MODE 2B: DEXPAD FLUID WAVES (LAYERED SVG RIBBONS) -->
    <div
      v-else-if="motionPreset === 'waves'"
      class="absolute inset-0 z-0 overflow-hidden"
    >
      <div class="z-wave-orb z-wave-orb-a"></div>
      <div class="z-wave-orb z-wave-orb-b"></div>
      <svg class="z-wave-svg z-wave-top" viewBox="0 0 2880 500" preserveAspectRatio="none">
        <defs>
          <linearGradient id="zlWaveTop" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stop-color="rgba(var(--color-accent-comma, 71, 210, 201), 0.36)" />
            <stop offset="50%" stop-color="rgba(var(--accent-skew-1-rgb, 56, 189, 248), 0.24)" />
            <stop offset="100%" stop-color="rgba(var(--accent-skew-2-rgb, 99, 102, 241), 0.16)" />
          </linearGradient>
        </defs>
        <path
          fill="url(#zlWaveTop)"
          d="M0,0 L2880,0 L2880,180 C2400,280 2160,100 1920,200 C1680,300 1440,120 1200,220 C960,320 720,110 480,210 C240,310 120,130 0,230 Z"
        />
      </svg>
      <svg class="z-wave-svg z-wave-mid" viewBox="0 0 2880 500" preserveAspectRatio="none">
        <defs>
          <linearGradient id="zlWaveMid" x1="0%" y1="100%" x2="100%" y2="0%">
            <stop offset="0%" stop-color="rgba(var(--accent-skew-2-rgb, 99, 102, 241), 0.24)" />
            <stop offset="50%" stop-color="rgba(var(--color-accent-comma, 71, 210, 201), 0.30)" />
            <stop offset="100%" stop-color="rgba(var(--accent-skew-1-rgb, 56, 189, 248), 0.18)" />
          </linearGradient>
        </defs>
        <path
          fill="url(#zlWaveMid)"
          d="M0,160 C360,300 720,90 1080,220 C1440,350 1800,110 2160,250 C2520,380 2700,160 2880,260 L2880,500 L0,500 Z"
        />
      </svg>
      <svg class="z-wave-svg z-wave-bottom" viewBox="0 0 2880 440" preserveAspectRatio="none">
        <defs>
          <linearGradient id="zlWaveBottom" x1="0%" y1="100%" x2="100%" y2="0%">
            <stop offset="0%" stop-color="rgba(var(--color-accent-comma, 71, 210, 201), 0.38)" />
            <stop offset="55%" stop-color="rgba(var(--accent-skew-1-rgb, 56, 189, 248), 0.24)" />
            <stop offset="100%" stop-color="rgba(var(--accent-skew-2-rgb, 99, 102, 241), 0.14)" />
          </linearGradient>
        </defs>
        <path
          fill="url(#zlWaveBottom)"
          d="M0,210 C320,330 640,130 960,250 C1280,370 1600,150 1920,280 C2240,400 2560,160 2880,270 L2880,440 L0,440 Z"
        />
      </svg>
      <div class="absolute inset-0 bg-radial-vignette pointer-events-none z-[1]"></div>
    </div>

    <!-- MODE 2C: DEXPAD FLOATING GEOMETRIC SHAPES -->
    <div
      v-else-if="motionPreset === 'shapes'"
      class="absolute inset-0 z-0 overflow-hidden"
    >
      <div class="z-wave-orb z-wave-orb-a"></div>
      <div class="z-float-shape z-shape-diamond"></div>
      <div class="z-float-shape z-shape-ring"></div>
      <div class="z-float-shape z-shape-capsule"></div>
      <div class="absolute inset-0 bg-radial-vignette pointer-events-none z-[1]"></div>
    </div>

    <!-- MODE 3: STATIC MINIMAL (NO MOTION / ECO) -->
    <div
      v-else-if="motionPreset === 'static-minimal'"
      class="absolute inset-0 z-0 bg-gradient-to-br from-card/30 via-bg to-well"
    ></div>

    <!-- MODE 4 (DEFAULT): CYBER AURORA GLOW ORBS -->
    <div
      v-else
      class="absolute inset-0 z-0 overflow-hidden"
    >
      <!-- Center & Viewport Orbs so frosted glass cards have real luminosity behind them -->
      <div class="z-wave-orb z-wave-orb-a"></div>
      <div class="z-wave-orb z-wave-orb-b"></div>
      <div class="z-ambient-glow-top"></div>
      <div class="z-ambient-glow-corner"></div>
      <div class="z-ambient-glow-satellite"></div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted, watch, nextTick } from 'vue';
import { getSavedWallpaperConfig } from '../lib/theme';

const props = defineProps({
  gameRunning: {
    type: Boolean,
    default: false,
  },
});

const videoRef = ref(null);
const waveCanvasRef = ref(null);
const motionPreset = ref('cyber-orbs');
const wallpaperDim = ref(0.65);
const wallpaperSrc = ref(null);
const wallpaperType = ref('image');
const isPaused = ref(false);

let animFrameId = null;
let resizeObserver = null;

function syncConfig() {
  const cfg = getSavedWallpaperConfig();
  motionPreset.value = cfg.motionPreset;
  wallpaperDim.value = cfg.wallpaperDim;
  wallpaperSrc.value = cfg.wallpaperSrc;
  wallpaperType.value = cfg.wallpaperType;
  if (motionPreset.value === 'voxel-wave') {
    nextTick(() => startWaveAnimation());
  } else {
    stopWaveAnimation();
  }
}

function handleThemeChanged(e) {
  if (e?.detail) {
    motionPreset.value = e.detail.motionPreset || 'cyber-orbs';
    wallpaperDim.value = e.detail.wallpaperDim !== undefined ? e.detail.wallpaperDim : 0.65;
    wallpaperSrc.value = e.detail.wallpaperSrc || null;
    wallpaperType.value = e.detail.wallpaperType || 'image';
  } else {
    syncConfig();
  }
  if (motionPreset.value === 'voxel-wave') {
    nextTick(() => startWaveAnimation());
  } else {
    stopWaveAnimation();
  }
}

function handleVisibilityChange() {
  const hidden = document.hidden;
  isPaused.value = hidden || props.gameRunning;
  if (videoRef.value) {
    if (isPaused.value) {
      videoRef.value.pause();
    } else {
      videoRef.value.play().catch(() => {});
    }
  }
  if (isPaused.value) {
    stopWaveAnimation();
  } else if (motionPreset.value === 'voxel-wave') {
    startWaveAnimation();
  }
}

watch(
  () => props.gameRunning,
  (running) => {
    isPaused.value = running || document.hidden;
    if (videoRef.value) {
      if (isPaused.value) {
        videoRef.value.pause();
      } else {
        videoRef.value.play().catch(() => {});
      }
    }
    if (isPaused.value) {
      stopWaveAnimation();
    } else if (motionPreset.value === 'voxel-wave') {
      startWaveAnimation();
    }
  }
);

// =========================================================================
// Real 3D Undulating Voxel Dot Wave Engine (Ultra High Performance Canvas)
// =========================================================================
function stopWaveAnimation() {
  if (animFrameId) {
    cancelAnimationFrame(animFrameId);
    animFrameId = null;
  }
}

function startWaveAnimation() {
  stopWaveAnimation();
  if (isPaused.value || motionPreset.value !== 'voxel-wave') return;

  const canvas = waveCanvasRef.value;
  if (!canvas) return;
  const ctx = canvas.getContext('2d', { alpha: true });
  if (!ctx) return;

  function updateSize() {
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    canvas.width = Math.floor(rect.width * dpr);
    canvas.height = Math.floor(rect.height * dpr);
  }
  updateSize();

  const cols = 42;
  const rows = 28;
  const spacingX = 46;
  const spacingZ = 36;
  const fov = 380;
  const cameraY = 135;
  const cameraZ = -120;

  function render(timestamp) {
    if (isPaused.value || motionPreset.value !== 'voxel-wave' || !canvas) {
      animFrameId = null;
      return;
    }

    const width = canvas.width;
    const height = canvas.height;
    ctx.clearRect(0, 0, width, height);

    // Get live accent color from CSS variables
    const accentRgb = getComputedStyle(document.documentElement)
      .getPropertyValue('--color-accent-rgb')
      .trim() || '71 210 201';
    const rgbParts = accentRgb.split(' ').join(',');

    const time = timestamp * 0.0016;

    for (let iz = 0; iz < rows; iz++) {
      const z3d = iz * spacingZ;
      const zDist = z3d - cameraZ;
      if (zDist <= 1) continue;

      const scale = fov / zDist;
      const depthRatio = 1 - iz / rows; // 1 at front, 0 at back

      for (let ix = 0; ix < cols; ix++) {
        const x3d = (ix - cols / 2) * spacingX;

        // Dual sinusoidal wave equation
        const y3d =
          Math.sin(ix * 0.22 + time * 1.1) * 26 +
          Math.cos(iz * 0.28 + time * 0.9) * 22;

        const screenX = width / 2 + x3d * scale;
        const screenY = height * 0.65 + (y3d - cameraY) * scale;

        if (screenX < -20 || screenX > width + 20 || screenY < -20 || screenY > height + 20) {
          continue;
        }

        // Voxel dot size and alpha with depth gradient
        const size = Math.max(1, scale * 3.4);
        const alpha = Math.min(0.85, Math.max(0.06, depthRatio * 0.7));

        ctx.fillStyle = `rgba(${rgbParts},${alpha})`;
        // Draw square voxel dot (sharp cyber look + 5x faster than arc)
        ctx.fillRect(screenX - size * 0.5, screenY - size * 0.5, size, size);
      }
    }

    animFrameId = requestAnimationFrame(render);
  }

  animFrameId = requestAnimationFrame(render);
}

onMounted(() => {
  syncConfig();
  window.addEventListener('zircon-theme-changed', handleThemeChanged);
  document.addEventListener('visibilitychange', handleVisibilityChange);
  window.addEventListener('resize', () => {
    if (motionPreset.value === 'voxel-wave') {
      startWaveAnimation();
    }
  });
});

onUnmounted(() => {
  stopWaveAnimation();
  window.removeEventListener('zircon-theme-changed', handleThemeChanged);
  document.removeEventListener('visibilitychange', handleVisibilityChange);
  if (resizeObserver) resizeObserver.disconnect();
});
</script>

<style scoped>
/* GPU Ken Burns Sub-Pixel Ambient Wallpaper Drift */
@keyframes zircon-ken-burns {
  0% {
    transform: translate3d(-1%, -1%, 0) scale(1.02);
  }
  50% {
    transform: translate3d(1.5%, 1%, 0) scale(1.06);
  }
  100% {
    transform: translate3d(-1%, -1%, 0) scale(1.02);
  }
}

.z-wallpaper-kenburns {
  animation: zircon-ken-burns 36s ease-in-out infinite alternate;
  will-change: transform;
}

.bg-radial-vignette {
  background: radial-gradient(circle at 50% 45%, transparent 30%, rgb(var(--color-bg-rgb) / 0.55) 100%);
}

/* Satellite Ambient Glow Orb */
@keyframes zircon-ambient-satellite {
  0% {
    transform: translate3d(0, 0, 0) scale(1);
    opacity: 0.12;
  }
  50% {
    transform: translate3d(-30px, -20px, 0) scale(1.15);
    opacity: 0.22;
  }
  100% {
    transform: translate3d(0, 0, 0) scale(1);
    opacity: 0.12;
  }
}

.z-ambient-glow-satellite {
  position: absolute;
  bottom: -14rem;
  right: -10rem;
  width: 38rem;
  height: 38rem;
  border-radius: 9999px;
  background-color: var(--color-accent);
  opacity: 0.15;
  filter: blur(85px);
  pointer-events: none;
  z-index: 0;
  animation: zircon-ambient-satellite 18s ease-in-out infinite;
  will-change: transform, opacity;
}

/* Pause animations when window is unfocused or game is running */
.reduce-motion * {
  animation-play-state: paused !important;
}

:global(html.reduce-motion) .z-ambient-glow-satellite,
:global(html.reduce-motion) .z-wave-svg,
:global(html.reduce-motion) .z-wave-orb,
:global(html.reduce-motion) .z-float-shape,
:global(html.reduce-motion) .z-wallpaper-kenburns {
  animation: none !important;
}

/* DexPad Fluid SVG Waves & Floating Shapes */
@keyframes z-wave-slide {
  from {
    transform: translate3d(0, 0, 0);
  }
  to {
    transform: translate3d(-50%, 0, 0);
  }
}

.z-wave-svg {
  position: absolute;
  left: 0;
  width: 200%;
  pointer-events: none;
  z-index: 0;
}

.z-wave-top {
  top: -1rem;
  height: 360px;
  animation: z-wave-slide 24s linear infinite;
}

.z-wave-mid {
  top: 22%;
  height: 380px;
  animation: z-wave-slide 34s linear infinite reverse;
}

.z-wave-bottom {
  bottom: -1rem;
  height: 340px;
  animation: z-wave-slide 28s linear infinite;
}

.z-wave-orb {
  position: absolute;
  border-radius: 9999px;
  filter: blur(90px);
  pointer-events: none;
}

.z-wave-orb-a {
  width: 34rem;
  height: 34rem;
  top: 8%;
  left: 16%;
  background: var(--color-accent);
  opacity: 0.24;
  animation: zircon-ambient-satellite 16s ease-in-out infinite alternate;
}

.z-wave-orb-b {
  width: 38rem;
  height: 38rem;
  bottom: 4%;
  right: 12%;
  background: var(--accent-skew-1, var(--color-accent-bright));
  opacity: 0.22;
  animation: zircon-ambient-satellite 20s ease-in-out infinite alternate-reverse;
}

.z-float-shape {
  position: absolute;
  border: 1px solid rgba(var(--color-accent-comma, 71, 210, 201), 0.25);
  background: linear-gradient(135deg, rgba(var(--color-accent-comma, 71, 210, 201), 0.13), transparent);
  pointer-events: none;
}

.z-shape-diamond {
  width: 240px;
  height: 240px;
  top: 12%;
  right: 12%;
  border-radius: 28px;
  transform: rotate(35deg);
  animation: zircon-ambient-satellite 16s ease-in-out infinite alternate;
}

.z-shape-ring {
  width: 320px;
  height: 320px;
  bottom: 8%;
  left: 10%;
  border-radius: 9999px;
  animation: zircon-ambient-satellite 20s ease-in-out infinite alternate-reverse;
}

.z-shape-capsule {
  width: 260px;
  height: 105px;
  top: 48%;
  left: 42%;
  border-radius: 9999px;
  transform: rotate(-18deg);
  animation: zircon-ambient-satellite 18s ease-in-out infinite alternate;
}
</style>
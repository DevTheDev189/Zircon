<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue';
import { ZButton, ZCard, ZInput } from '@zircon/ui';
import type { ServerInstance } from '../types';
import { getToken, useApi } from '../composables/useApi';
import { showAlert, showConfirm } from '../composables/useAlerts';

const props = defineProps<{
  instance: ServerInstance | null;
}>();

const { api } = useApi();

const seedInput = ref('');
const pregenBusy = ref(false);
const seedResetBusy = ref(false);

// Interactive World Map Studio state
const canvasRef = ref<HTMLCanvasElement | null>(null);
const mapMode = ref<'pan' | 'paint'>('pan');
const brushSize = ref<'1x1' | '3x3' | '5x5' | 'region'>('1x1');
const cameraX = ref(0);
const cameraZ = ref(0);
const zoom = ref(1.0);
const cursorBlock = ref({ x: 0, z: 0 });
const tileCache = new Map<string, HTMLImageElement | 'loading' | 'empty' | 'error'>();
const existingRegions = new Set<string>();
let regionsLoaded = false;
const MAX_CONCURRENT_TILES = 6;
let activeTileFetches = 0;
const tileQueue: Array<{ instanceId: string; rx: number; rz: number; key: string; dist: number; retries: number }> = [];
let isDragging = false;
let lastPointer = { x: 0, y: 0 };
let rafId: number | null = null;

function drawMap() {
  const canvas = canvasRef.value;
  if (!canvas || !props.instance) return;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  const rect = canvas.getBoundingClientRect();
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const w = Math.max(1, Math.floor(rect.width * dpr));
  const h = Math.max(1, Math.floor(rect.height * dpr));
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }

  ctx.save();
  ctx.scale(dpr, dpr);
  const cssW = rect.width;
  const cssH = rect.height;

  // Uniform dark ocean backdrop so rendered chunks stand out clearly
  ctx.fillStyle = '#070e18';
  ctx.fillRect(0, 0, cssW, cssH);

  const pxPerBlock = zoom.value * 0.5;
  const regionBlocks = 512;
  const tilePx = regionBlocks * pxPerBlock;

  const halfW = cssW / 2;
  const halfH = cssH / 2;
  const minBlockX = cameraX.value - halfW / pxPerBlock;
  const maxBlockX = cameraX.value + halfW / pxPerBlock;
  const minBlockZ = cameraZ.value - halfH / pxPerBlock;
  const maxBlockZ = cameraZ.value + halfH / pxPerBlock;

  const minRx = Math.floor(minBlockX / regionBlocks);
  const maxRx = Math.floor(maxBlockX / regionBlocks);
  const minRz = Math.floor(minBlockZ / regionBlocks);
  const maxRz = Math.floor(maxBlockZ / regionBlocks);

  const centerRx = cameraX.value / regionBlocks;
  const centerRz = cameraZ.value / regionBlocks;
  const toQueue: Array<{ instanceId: string; rx: number; rz: number; key: string; dist: number }> = [];

  for (let rx = minRx; rx <= maxRx; rx++) {
    for (let rz = minRz; rz <= maxRz; rz++) {
      const screenX = halfW + (rx * regionBlocks - cameraX.value) * pxPerBlock;
      const screenY = halfH + (rz * regionBlocks - cameraZ.value) * pxPerBlock;
      const key = `${props.instance.id}:${rx},${rz}:${seedInput.value}`;
      const cached = tileCache.get(key);

      if (cached instanceof HTMLImageElement && cached.complete && cached.naturalWidth > 0) {
        ctx.imageSmoothingEnabled = zoom.value < 2;
        ctx.drawImage(cached, screenX, screenY, tilePx, tilePx);
      } else if (!cached) {
        if (regionsLoaded && existingRegions.size > 0 && !existingRegions.has(`${rx},${rz}`)) {
          tileCache.set(key, 'empty');
          continue;
        }
        const dx = rx - centerRx;
        const dz = rz - centerRz;
        toQueue.push({ instanceId: props.instance.id, rx, rz, key, dist: dx * dx + dz * dz });
      }
    }
  }

  if (toQueue.length) {
    toQueue.sort((a, b) => a.dist - b.dist);
    for (const item of toQueue) {
      enqueueTile(item.instanceId, item.rx, item.rz, item.key, item.dist, 0);
    }
  }

  // Spawn crosshair (0, 0)
  const originX = halfW - cameraX.value * pxPerBlock;
  const originY = halfH - cameraZ.value * pxPerBlock;
  ctx.strokeStyle = 'rgba(244, 63, 94, 0.8)';
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.arc(originX, originY, 6, 0, Math.PI * 2);
  ctx.moveTo(originX - 10, originY);
  ctx.lineTo(originX + 10, originY);
  ctx.moveTo(originX, originY - 10);
  ctx.lineTo(originX, originY + 10);
  ctx.stroke();

  ctx.restore();
}

function scheduleDraw() {
  if (rafId !== null) return;
  rafId = requestAnimationFrame(() => {
    rafId = null;
    drawMap();
  });
}

function enqueueTile(
  instanceId: string,
  rx: number,
  rz: number,
  key: string,
  dist: number,
  retries: number
) {
  if (tileCache.get(key)) return;
  tileCache.set(key, 'loading');
  tileQueue.push({ instanceId, rx, rz, key, dist, retries });
  pumpTileQueue();
}

function pumpTileQueue() {
  while (activeTileFetches < MAX_CONCURRENT_TILES && tileQueue.length > 0) {
    const next = tileQueue.shift();
    if (!next) break;
    activeTileFetches++;
    void loadTile(next.instanceId, next.rx, next.rz, next.key, next.dist, next.retries).finally(() => {
      activeTileFetches--;
      pumpTileQueue();
    });
  }
}

async function loadTile(
  instanceId: string,
  rx: number,
  rz: number,
  key: string,
  dist: number,
  retries: number
) {
  try {
    const seedParam = seedInput.value.trim() ? `&seed=${encodeURIComponent(seedInput.value.trim())}` : '';
    const res = await fetch(`/api/instances/${instanceId}/world-map/tile?rx=${rx}&rz=${rz}${seedParam}`, {
      headers: { Authorization: `Bearer ${getToken()}` },
    });
    if (res.status === 204) {
      tileCache.set(key, 'empty');
      return;
    }
    if (!res.ok) {
      if (retries < 2) {
        tileCache.delete(key);
        setTimeout(() => enqueueTile(instanceId, rx, rz, key, dist, retries + 1), 350 * (retries + 1));
      } else {
        tileCache.set(key, 'error');
      }
      return;
    }
    const blob = await res.blob();
    if (!blob.size) {
      tileCache.set(key, 'empty');
      return;
    }
    const img = new Image();
    img.onload = () => {
      tileCache.set(key, img);
      scheduleDraw();
    };
    img.onerror = () => {
      tileCache.set(key, 'error');
    };
    img.src = URL.createObjectURL(blob);
  } catch {
    if (retries < 2) {
      tileCache.delete(key);
      setTimeout(() => enqueueTile(instanceId, rx, rz, key, dist, retries + 1), 350 * (retries + 1));
    } else {
      tileCache.set(key, 'error');
    }
  }
}

function onPointerDown(e: PointerEvent) {
  isDragging = true;
  lastPointer = { x: e.clientX, y: e.clientY };
  if (mapMode.value === 'paint') {
    void paintAtCursor();
  }
}

function onPointerMove(e: PointerEvent) {
  const canvas = canvasRef.value;
  if (!canvas) return;
  const rect = canvas.getBoundingClientRect();
  const pxPerBlock = zoom.value * 0.5;
  const bx = Math.round(cameraX.value + (e.clientX - rect.left - rect.width / 2) / pxPerBlock);
  const bz = Math.round(cameraZ.value + (e.clientY - rect.top - rect.height / 2) / pxPerBlock);
  cursorBlock.value = { x: bx, z: bz };

  if (!isDragging) return;
  if (mapMode.value === 'pan') {
    const dx = e.clientX - lastPointer.x;
    const dy = e.clientY - lastPointer.y;
    cameraX.value -= dx / pxPerBlock;
    cameraZ.value -= dy / pxPerBlock;
    lastPointer = { x: e.clientX, y: e.clientY };
    scheduleDraw();
  }
}

function onPointerUp() {
  isDragging = false;
}

function onWheel(e: WheelEvent) {
  e.preventDefault();
  const factor = e.deltaY < 0 ? 1.15 : 0.87;
  zoom.value = Math.max(0.2, Math.min(8, Number((zoom.value * factor).toFixed(2))));
  scheduleDraw();
}

function resetOrigin() {
  cameraX.value = 0;
  cameraZ.value = 0;
  zoom.value = 1.0;
  scheduleDraw();
}

async function paintAtCursor() {
  if (!props.instance) return;
  const radiusMap = { '1x1': 16, '3x3': 48, '5x5': 80, region: 256 };
  pregenBusy.value = true;
  try {
    await api(`/api/instances/${props.instance.id}/world-map/generate-area`, {
      method: 'POST',
      body: JSON.stringify({
        centerX: cursorBlock.value.x,
        centerZ: cursorBlock.value.z,
        radiusBlocks: radiusMap[brushSize.value],
      }),
    });
    tileCache.clear();
    scheduleDraw();
  } catch (e) {
    await showAlert(`Chunk generation failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    pregenBusy.value = false;
  }
}

async function fetchExistingRegions() {
  if (!props.instance) return;
  existingRegions.clear();
  regionsLoaded = false;
  try {
    const seedParam = seedInput.value.trim() ? `?seed=${encodeURIComponent(seedInput.value.trim())}` : '';
    const res = await api<{ regions?: Array<{ rx: number; rz: number }> }>(
      `/api/instances/${props.instance.id}/world-map/regions${seedParam}`
    );
    for (const r of res.regions || []) {
      existingRegions.add(`${r.rx},${r.rz}`);
    }
    regionsLoaded = true;
  } catch {
    regionsLoaded = false;
  }
}

async function loadWorldData() {
  if (!props.instance) return;
  try {
    const propsRes = await api<{ properties?: Record<string, string> }>(
      `/api/instances/${props.instance.id}/server-properties`
    ).catch(() => ({ properties: {} as Record<string, string> }));
    seedInput.value = propsRes.properties?.['level-seed'] || '';
    tileCache.clear();
    tileQueue.length = 0;
    await fetchExistingRegions();
    scheduleDraw();
  } catch {
    /* ignore */
  }
}

async function applySeedPreview() {
  tileCache.clear();
  tileQueue.length = 0;
  await fetchExistingRegions();
  scheduleDraw();
}

async function resetWorldSeed() {
  if (!props.instance) return;
  const ok = await showConfirm(
    'Wiping the world and applying a new seed will regenerate the world directory on next boot. Proceed?',
    'Wipe World & Try New Seed',
    'Wipe & Reset'
  );
  if (!ok) return;
  seedResetBusy.value = true;
  try {
    await api(`/api/instances/${props.instance.id}/world-map/reset-world-seed`, {
      method: 'POST',
      body: JSON.stringify({ seed: seedInput.value.trim() }),
    });
    tileCache.clear();
    scheduleDraw();
    await showAlert('World seed updated and world reset queued.');
  } catch (e) {
    await showAlert(`Reset failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    seedResetBusy.value = false;
  }
}

watch(
  () => props.instance?.id,
  () => void loadWorldData(),
  { immediate: true }
);

onMounted(() => {
  window.addEventListener('resize', scheduleDraw);
  scheduleDraw();
});

onUnmounted(() => {
  window.removeEventListener('resize', scheduleDraw);
  if (rafId !== null) cancelAnimationFrame(rafId);
});
</script>

<template>
  <div v-if="!instance" class="z-card p-8 text-center text-slate-400">
    Select a server instance to inspect world terrain and seeds.
  </div>

  <div v-else class="z-view-stage flex flex-col gap-4 h-full min-h-0">
    <!-- World Terrain & Seed Map Studio -->
    <ZCard class="z-piece-top p-4 flex flex-col gap-3 flex-1 min-h-[460px]">
      <div class="flex flex-wrap items-center justify-between gap-2.5">
        <div>
          <h2 class="text-sm font-extrabold text-white">World Terrain & Seed Map Studio</h2>
          <p class="text-[11px] text-slate-400">
            Inspect spawn terrain, pan & zoom across coordinates, and paint pre-generated chunks.
          </p>
        </div>

        <div class="flex items-center gap-2 flex-wrap">
          <div class="z-segmented-track inline-flex p-0.5 rounded-xl">
            <button
              type="button"
              class="px-3 py-1 rounded-lg text-xs font-bold transition-all"
              :class="mapMode === 'pan' ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
              @click="mapMode = 'pan'"
            >
              Pan Camera
            </button>
            <button
              type="button"
              class="px-3 py-1 rounded-lg text-xs font-bold transition-all"
              :class="mapMode === 'paint' ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
              @click="mapMode = 'paint'"
            >
              Paint Chunks
            </button>
          </div>

          <div v-if="mapMode === 'paint'" class="z-segmented-track inline-flex p-0.5 rounded-xl">
            <button
              v-for="b in (['1x1', '3x3', '5x5', 'region'] as const)"
              :key="b"
              type="button"
              class="px-2 py-1 rounded-lg text-[11px] font-bold uppercase transition-all"
              :class="brushSize === b ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
              @click="brushSize = b"
            >
              {{ b }}
            </button>
          </div>

          <ZButton variant="ghost" size="sm" @click="resetOrigin">Origin</ZButton>
          <span class="text-[11px] font-mono text-slate-400 tabular-nums">
            {{ zoom.toFixed(1) }}x • [{{ cursorBlock.x }}, {{ cursorBlock.z }}]
          </span>
        </div>
      </div>

      <!-- Seed Bar -->
      <div class="flex flex-col sm:flex-row items-stretch sm:items-center gap-2">
        <span class="text-[11px] font-bold uppercase tracking-widest text-[var(--color-accent)] shrink-0">
          World Seed
        </span>
        <ZInput
          v-model="seedInput"
          placeholder="Enter seed number or phrase (leave blank for random)…"
          class="flex-1 font-mono text-xs"
        />
        <ZButton variant="ghost" size="sm" @click="applySeedPreview">Apply Seed</ZButton>
        <ZButton variant="danger" size="sm" :loading="seedResetBusy" @click="resetWorldSeed">
          Wipe World & Try New Seed
        </ZButton>
      </div>

      <!-- Interactive Map Canvas -->
      <div class="relative flex-1 min-h-[300px] rounded-xl overflow-hidden border border-white/10">
        <canvas
          ref="canvasRef"
          class="w-full h-full block"
          :class="mapMode === 'paint' ? 'cursor-crosshair' : 'cursor-grab active:cursor-grabbing'"
          @pointerdown="onPointerDown"
          @pointermove="onPointerMove"
          @pointerup="onPointerUp"
          @pointerleave="onPointerUp"
          @wheel="onWheel"
        />
        <div
          v-if="pregenBusy"
          class="z-popover-glass absolute top-3 right-3 px-3 py-1.5 rounded-lg text-xs font-semibold text-[var(--color-accent-bright)]"
        >
          Generating chunks…
        </div>
      </div>
    </ZCard>
  </div>
</template>

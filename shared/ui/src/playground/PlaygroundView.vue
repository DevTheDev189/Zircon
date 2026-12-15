<script setup lang="ts">
import { ref } from 'vue';
import {
  ACCENT_PRESETS,
  SURFACE_PRESETS,
  ZAmbientCanvas,
  ZBadge,
  ZButton,
  ZCard,
  ZDrawer,
  ZInput,
  ZModal,
  ZPaneTransition,
  ZSelect,
  ZSlider,
  ZStageTransition,
  ZWell,
  useTheme,
  type BackgroundEngine,
} from '../index';

const { themeConfig } = useTheme();

const ramGb = ref(6);
const searchInput = ref('mc.example.com/survival');
const selectedLoader = ref('fabric');
const previewMode = ref<'desktop' | 'mobile'>('desktop');

// Spatial Pane Drill-Down Demo
const paneView = ref<'list' | 'detail'>('list');
const paneDirection = ref<'forward' | 'back'>('forward');
const selectedFile = ref('config/sodium-options.json');

// Stage Drop-Down Demo
const stageOpen = ref(false);

// Modal & Mobile Drawer Demos
const modalOpen = ref(false);
const drawerOpen = ref(false);

const backgroundOptions: { id: BackgroundEngine; label: string }[] = [
  { id: 'waves', label: 'Fluid Waves (DexPad)' },
  { id: 'orbs', label: 'Aurora Orbs' },
  { id: 'shapes', label: 'Floating Shapes' },
  { id: 'voxel-wave', label: '3D Voxel Wave (Zircon)' },
  { id: 'static', label: 'Static Minimal' },
];

const loaderOptions = [
  { value: 'fabric', label: 'Fabric 0.16.9' },
  { value: 'neoforge', label: 'NeoForge 21.1.72' },
  { value: 'forge', label: 'Forge 47.3.0' },
  { value: 'vanilla', label: 'Vanilla' },
];

function openDetail(file: string) {
  selectedFile.value = file;
  paneDirection.value = 'forward';
  paneView.value = 'detail';
}

function backToList() {
  paneDirection.value = 'back';
  paneView.value = 'list';
}
</script>

<template>
  <div class="relative min-h-screen w-full overflow-y-auto p-4 sm:p-6">
    <ZAmbientCanvas />

    <div class="relative z-10 mx-auto max-w-6xl space-y-5">
      <!-- Top Control Bar -->
      <ZCard elevated class="flex flex-wrap items-center justify-between gap-4">
        <div class="flex items-center gap-3">
          <div
            class="w-9 h-9 rounded-xl flex items-center justify-center font-black text-sm border border-[var(--color-accent-border)]"
            style="background: var(--selected-surface); color: var(--color-text-primary)"
          >
            Z
          </div>
          <div>
            <div class="flex items-center gap-2">
              <h1 class="text-base font-extrabold tracking-tight">@zircon/ui Playground</h1>
              <ZBadge tone="accent" dot pulse>LIVE DEV</ZBadge>
            </div>
            <p class="text-xs text-[var(--color-text-muted)]">
              Zircon Cyber-Obsidian + DexPad Specular Glass, Sliders, Background Engines & Spatial Cards
            </p>
          </div>
        </div>

        <div class="flex flex-wrap items-center gap-2">
          <button
            type="button"
            class="z-glass-pill px-3 py-1.5 text-xs font-semibold cursor-pointer"
            :class="{ 'is-active': previewMode === 'desktop' }"
            @click="previewMode = 'desktop'"
          >
            Desktop
          </button>
          <button
            type="button"
            class="z-glass-pill px-3 py-1.5 text-xs font-semibold cursor-pointer"
            :class="{ 'is-active': previewMode === 'mobile' }"
            @click="previewMode = 'mobile'"
          >
            Mobile (390px)
          </button>
          <ZButton variant="secondary" size="sm" @click="drawerOpen = true">Open Drawer</ZButton>
          <ZButton variant="primary" size="sm" @click="modalOpen = true">Open Modal</ZButton>
        </div>
      </ZCard>

      <!-- Responsive Preview Wrapper -->
      <div
        class="mx-auto transition-all duration-300"
        :class="previewMode === 'mobile' ? 'max-w-[390px]' : 'w-full'"
      >
        <div
          class="grid gap-5"
          :class="previewMode === 'mobile' ? 'grid-cols-1' : 'grid-cols-1 lg:grid-cols-12'"
        >
          <!-- Left Column: Theme & Glass Lab -->
          <ZCard :class="previewMode === 'mobile' ? '' : 'lg:col-span-5'" class="space-y-4">
            <div class="flex items-center justify-between">
              <h2 class="text-sm font-bold">Theme & Specular Glass Engine</h2>
              <ZBadge tone="neutral">useTheme.ts</ZBadge>
            </div>

            <div>
              <div class="text-[11px] font-semibold text-[var(--color-text-muted)] mb-2">
                Mineral Accents (YIQ contrast-safe)
              </div>
              <div class="flex flex-wrap gap-1.5">
                <button
                  v-for="preset in ACCENT_PRESETS"
                  :key="preset.id"
                  type="button"
                  class="z-glass-pill px-2.5 py-1 text-[11px] flex items-center gap-1.5 cursor-pointer"
                  :class="{ 'is-active': themeConfig.accentId === preset.id }"
                  @click="themeConfig.accentId = preset.id"
                >
                  <span
                    class="w-2.5 h-2.5 rounded-full shrink-0"
                    :style="{ backgroundColor: preset.hex }"
                  ></span>
                  <span>{{ preset.name }}</span>
                </button>
              </div>
            </div>

            <div>
              <div class="text-[11px] font-semibold text-[var(--color-text-muted)] mb-2">
                Surface Theme
              </div>
              <div class="grid grid-cols-2 gap-1.5">
                <button
                  v-for="surf in SURFACE_PRESETS"
                  :key="surf.id"
                  type="button"
                  class="z-glass-pill px-2.5 py-1.5 text-[11px] text-left cursor-pointer"
                  :class="{ 'is-active': themeConfig.surfaceId === surf.id }"
                  @click="themeConfig.surfaceId = surf.id"
                >
                  {{ surf.name }}
                </button>
              </div>
            </div>

            <div>
              <div class="text-[11px] font-semibold text-[var(--color-text-muted)] mb-2">
                Background Engine
              </div>
              <div class="flex flex-wrap gap-1.5">
                <button
                  v-for="bg in backgroundOptions"
                  :key="bg.id"
                  type="button"
                  class="z-glass-pill px-2.5 py-1 text-[11px] cursor-pointer"
                  :class="{ 'is-active': themeConfig.backgroundEngine === bg.id }"
                  @click="themeConfig.backgroundEngine = bg.id"
                >
                  {{ bg.label }}
                </button>
              </div>
            </div>

            <ZWell class="space-y-3">
              <div>
                <div class="flex justify-between text-xs mb-1">
                  <span>Glass Blur</span>
                  <span class="font-mono tabular-nums text-[var(--color-accent-bright)]">
                    {{ themeConfig.glassBlur }}px
                  </span>
                </div>
                <ZSlider v-model="themeConfig.glassBlur" :min="0" :max="32" :step="2" />
              </div>

              <div>
                <div class="flex justify-between text-xs mb-1">
                  <span>RAM Allocation (ZSlider)</span>
                  <span class="font-mono tabular-nums text-[var(--color-accent-bright)]">
                    {{ ramGb }} GB
                  </span>
                </div>
                <ZSlider v-model="ramGb" :min="2" :max="16" :step="1" />
              </div>
            </ZWell>
          </ZCard>

          <!-- Right Column: Primitives + Spatial Card Choreography -->
          <div :class="previewMode === 'mobile' ? '' : 'lg:col-span-7'" class="space-y-5">
            <!-- Buttons, Badges & Inputs -->
            <ZCard class="space-y-4">
              <div class="flex items-center justify-between">
                <h2 class="text-sm font-bold">Core Primitives</h2>
                <div class="flex gap-1.5 flex-wrap">
                  <ZBadge tone="success" dot>Online</ZBadge>
                  <ZBadge tone="warning">Waking</ZBadge>
                  <ZBadge tone="danger">Crashed</ZBadge>
                </div>
              </div>

              <div class="flex flex-wrap gap-2">
                <ZButton variant="primary">Launch Server</ZButton>
                <ZButton variant="secondary">Share Link</ZButton>
                <ZButton variant="ghost">Inspect Logs</ZButton>
                <ZButton variant="danger">Stop Server</ZButton>
                <ZButton variant="primary" loading>Syncing</ZButton>
              </div>

              <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                <div>
                  <label class="block text-[11px] text-[var(--color-text-muted)] mb-1">
                    Server Path Address
                  </label>
                  <ZInput v-model="searchInput" placeholder="mc.example.com/survival" />
                </div>
                <div>
                  <label class="block text-[11px] text-[var(--color-text-muted)] mb-1">
                    Mod Loader
                  </label>
                  <ZSelect v-model="selectedLoader" :options="loaderOptions" />
                </div>
              </div>
            </ZCard>

            <!-- Spatial Card Drill-Down & Stage Drop Demo (DexPad Choreography) -->
            <ZCard class="relative min-h-[260px] flex flex-col">
              <div class="flex items-center justify-between gap-2 mb-3">
                <div>
                  <h2 class="text-sm font-bold">Spatial Card Drill-Down & Stage Drop</h2>
                  <p class="text-[11px] text-[var(--color-text-muted)]">
                    Click a file to slide into the editor, or trigger the Stage Drop wizard.
                  </p>
                </div>
                <ZButton variant="secondary" size="sm" @click="stageOpen = !stageOpen">
                  {{ stageOpen ? 'Close Stage' : 'Stage Drop' }}
                </ZButton>
              </div>

              <div class="relative flex-1 min-h-[180px]">
                <ZPaneTransition :direction="paneDirection">
                  <div v-if="paneView === 'list'" key="list" class="space-y-2">
                    <div
                      v-for="file in ['server.properties', 'config/sodium-options.json', 'mods/fabric-api.jar']"
                      :key="file"
                      class="z-list-row px-3.5 py-2.5 flex items-center justify-between cursor-pointer"
                      @click="openDetail(file)"
                    >
                      <span class="font-mono text-xs">{{ file }}</span>
                      <ZBadge tone="accent">Edit →</ZBadge>
                    </div>
                  </div>

                  <ZWell v-else key="detail" class="space-y-3">
                    <div class="flex items-center justify-between">
                      <button
                        type="button"
                        class="z-glass-pill px-2.5 py-1 text-xs font-semibold cursor-pointer"
                        @click="backToList"
                      >
                        ← Back to Files
                      </button>
                      <span class="font-mono text-xs text-[var(--color-accent-bright)]">
                        {{ selectedFile }}
                      </span>
                    </div>
                    <pre class="text-xs font-mono text-[var(--color-text-secondary)] overflow-x-auto">
server-port=25565
motd=Zircon Cyber-Obsidian SMP
max-players=20</pre>
                  </ZWell>
                </ZPaneTransition>

                <ZStageTransition :active="stageOpen">
                  <ZCard elevated class="w-full flex flex-col justify-between">
                    <div>
                      <div class="flex items-center justify-between mb-2">
                        <h3 class="text-sm font-bold">Zirky Remediation / Wizard Stage</h3>
                        <ZBadge tone="accent">STAGE DROP</ZBadge>
                      </div>
                      <p class="text-xs text-[var(--color-text-secondary)]">
                        Workspace parts smoothly while a focused wizard or Zirky fix drops in cleanly.
                      </p>
                    </div>
                    <div class="flex justify-end gap-2 mt-4">
                      <ZButton variant="ghost" size="sm" @click="stageOpen = false">Cancel</ZButton>
                      <ZButton variant="primary" size="sm" @click="stageOpen = false">
                        Apply Fix & Reboot
                      </ZButton>
                    </div>
                  </ZCard>
                </ZStageTransition>
              </div>
            </ZCard>
          </div>
        </div>
      </div>
    </div>

    <ZModal :open="modalOpen" title="Share Server Link" @close="modalOpen = false">
      <div class="space-y-3">
        <p class="text-xs text-[var(--color-text-secondary)]">
          Send this path link to friends—only port <span class="font-mono">25565</span> needs to be open.
        </p>
        <ZInput v-model="searchInput" />
      </div>
      <template #footer>
        <ZButton variant="ghost" size="sm" @click="modalOpen = false">Close</ZButton>
        <ZButton variant="primary" size="sm" @click="modalOpen = false">Copy Invite Link</ZButton>
      </template>
    </ZModal>

    <ZDrawer :open="drawerOpen" title="Server Instances" @close="drawerOpen = false">
      <div class="space-y-2">
        <div class="z-list-row p-3 flex items-center justify-between">
          <div>
            <div class="text-xs font-bold">Survival SMP</div>
            <div class="text-[11px] font-mono text-[var(--color-text-muted)]">mc.example.com/survival</div>
          </div>
          <ZBadge tone="success" dot>Online</ZBadge>
        </div>
        <div class="z-list-row p-3 flex items-center justify-between">
          <div>
            <div class="text-xs font-bold">Creative Sandbox</div>
            <div class="text-[11px] font-mono text-[var(--color-text-muted)]">mc.example.com/creative</div>
          </div>
          <ZBadge tone="neutral">Sleeping</ZBadge>
        </div>
      </div>
    </ZDrawer>
  </div>
</template>

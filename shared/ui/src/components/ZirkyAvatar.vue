<template>
  <div
    class="zirky-avatar-wrap"
    :class="[`is-${state}`]"
    :style="{ width: `${size}px`, height: `${size}px` }"
    role="img"
    :aria-label="`Zirky AI (${state})`"
  >
    <svg
      viewBox="0 0 320 320"
      width="100%"
      height="100%"
      class="zirky-svg"
      xmlns="http://www.w3.org/2000/svg"
    >
      <defs>
        <radialGradient :id="`${uid}-aura`" cx="50%" cy="45%" r="55%">
          <stop offset="0%" class="zirky-stop-accent" stop-opacity="0.28" />
          <stop offset="60%" class="zirky-stop-accent" stop-opacity="0.06" />
          <stop offset="100%" stop-color="#05080e" stop-opacity="0" />
        </radialGradient>

        <linearGradient :id="`${uid}-chassis-body`" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stop-color="#172130" />
          <stop offset="48%" stop-color="#0c121c" />
          <stop offset="100%" stop-color="#06090e" />
        </linearGradient>

        <linearGradient :id="`${uid}-chassis-head`" x1="20%" y1="0%" x2="80%" y2="100%">
          <stop offset="0%" stop-color="#222f42" />
          <stop offset="38%" stop-color="#121a27" />
          <stop offset="100%" stop-color="#070b12" />
        </linearGradient>

        <linearGradient :id="`${uid}-ear-grad`" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stop-color="#2b3a4f" />
          <stop offset="55%" stop-color="#182232" />
          <stop offset="100%" stop-color="#0b111b" />
        </linearGradient>

        <linearGradient :id="`${uid}-thruster`" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stop-color="#2a384b" />
          <stop offset="50%" stop-color="#182230" />
          <stop offset="100%" stop-color="#080d14" />
        </linearGradient>

        <linearGradient :id="`${uid}-screen`" x1="0%" y1="0%" x2="0%" y2="100%">
          <stop offset="0%" stop-color="#02050a" />
          <stop offset="100%" stop-color="#061019" />
        </linearGradient>

        <clipPath :id="`${uid}-screen-clip`">
          <rect x="108" y="86" width="104" height="74" rx="14" />
        </clipPath>

        <filter :id="`${uid}-neon`" x="-30%" y="-30%" width="160%" height="160%">
          <feGaussianBlur stdDeviation="3" result="blur" />
          <feMerge>
            <feMergeNode in="blur" />
            <feMergeNode in="SourceGraphic" />
          </feMerge>
        </filter>

        <filter :id="`${uid}-shadow`" x="-20%" y="-20%" width="140%" height="140%">
          <feDropShadow dx="0" dy="8" stdDeviation="6" flood-color="#000000" flood-opacity="0.45" />
        </filter>
      </defs>

      <!-- Ambient Backdrop Aura -->
      <circle cx="160" cy="155" r="140" :fill="`url(#${uid}-aura)`" />

      <!-- Ground Shadow -->
      <ellipse cx="160" cy="288" rx="46" ry="6" fill="#020617" opacity="0.55" />

      <!-- Floating Warning Exclamation Badge (Alert state) -->
      <g class="zirky-alert-badge" :class="{ 'is-active': state === 'alert' }" transform-origin="236 58">
        <circle cx="236" cy="58" r="13" fill="#ef4444" stroke="#ffffff" stroke-width="1.8" :filter="`url(#${uid}-neon)`" />
        <text x="236" y="64" font-family="'JetBrains Mono', monospace" font-size="16" font-weight="900" fill="#ffffff" text-anchor="middle">!</text>
      </g>

      <!-- Continuously Mounted Floating Character Rig -->
      <g class="zirky-float-rig">
        <!-- LAYER 1: Rocket Flame Plume -->
        <g class="zirky-jet-flicker" transform-origin="160 244">
          <polygon
            points="148,242 160,277 172,242"
            class="zirky-fill-accent"
            :filter="`url(#${uid}-neon)`"
            opacity="0.9"
          />
          <polygon points="152,242 160,267 168,242" class="zirky-fill-bright" />
          <polygon points="155,242 160,258 165,242" fill="#ffffff" />
          <circle cx="155" cy="279" r="1.6" class="zirky-fill-bright" opacity="0.8" />
          <circle cx="165" cy="281" r="1.4" class="zirky-fill-accent" opacity="0.9" />
        </g>

        <!-- LAYER 2: Rocket Thruster Pill -->
        <rect
          x="141"
          y="232"
          width="38"
          height="15"
          rx="5"
          :fill="`url(#${uid}-thruster)`"
          class="zirky-stroke-rim"
          stroke-width="1.5"
        />

        <!-- LAYER 3: Glassmorphic Obsidian Torso -->
        <g>
          <rect
            x="122"
            y="179"
            width="76"
            height="59"
            rx="14"
            :fill="`url(#${uid}-chassis-body)`"
            class="zirky-stroke-rim"
            stroke-width="2"
          />
          <!-- Top-edge glass specular highlight -->
          <path
            d="M 134 181 H 186"
            stroke="rgba(255, 255, 255, 0.16)"
            stroke-width="1.4"
            stroke-linecap="round"
          />

          <!-- Chest Reactor Housing -->
          <rect
            x="142"
            y="191"
            width="36"
            height="34"
            rx="8"
            fill="#041218"
            class="zirky-stroke-accent"
            stroke-width="1.8"
            :filter="`url(#${uid}-neon)`"
          />

          <!-- Official Zircon "Z" Emblem -->
          <g
            class="zirky-rune-pulse"
            transform="translate(160, 208) scale(0.44) translate(-32, -32)"
            :filter="`url(#${uid}-neon)`"
          >
            <path
              d="M 10.73489,12.12731 v 11.06289 h 4.615739 l 3.522265,-4.46794 h 17.74052 v 5.34179 l -25.864055,16.18351 v 11.62513 h 42.511617 v -12.93668 h -4.618839 l -3.52485,4.47053 H 27.401056 v -3.15898 l 25.864054,-16.18351 v -11.93674 H 13.462372 Z"
              class="zirky-fill-accent zirky-stroke-bright"
              stroke-width="1.2"
              stroke-linejoin="round"
            />
          </g>

          <!-- Chassis Accent Circuits -->
          <line x1="129" y1="195" x2="136" y2="195" class="zirky-stroke-accent" stroke-width="1.5" opacity="0.6" stroke-linecap="round" />
          <line x1="129" y1="201" x2="134" y2="201" class="zirky-stroke-accent" stroke-width="1.5" opacity="0.4" stroke-linecap="round" />
          <line x1="184" y1="195" x2="191" y2="195" class="zirky-stroke-accent" stroke-width="1.5" opacity="0.6" stroke-linecap="round" />
          <line x1="186" y1="201" x2="191" y2="201" class="zirky-stroke-accent" stroke-width="1.5" opacity="0.4" stroke-linecap="round" />
        </g>

        <!-- LAYER 4: Floating Magnetic Hands -->
        <g class="zirky-hand-l" transform-origin="88 200" :filter="`url(#${uid}-shadow)`">
          <rect x="74" y="184" width="28" height="28" rx="8" :fill="`url(#${uid}-chassis-body)`" class="zirky-stroke-rim" stroke-width="2" />
          <rect x="80" y="190" width="16" height="16" rx="4" fill="#041218" />
          <circle cx="88" cy="198" r="3.5" class="zirky-fill-accent" :filter="`url(#${uid}-neon)`" />
        </g>

        <g class="zirky-hand-r" transform-origin="232 200" :filter="`url(#${uid}-shadow)`">
          <rect x="218" y="184" width="28" height="28" rx="8" :fill="`url(#${uid}-chassis-body)`" class="zirky-stroke-rim" stroke-width="2" />
          <rect x="224" y="190" width="16" height="16" rx="4" fill="#041218" />
          <circle cx="232" cy="198" r="3.5" class="zirky-fill-accent" :filter="`url(#${uid}-neon)`" />
        </g>

        <!-- LAYER 5: Head Rig -->
        <g class="zirky-head-rig" transform-origin="160 120" :filter="`url(#${uid}-shadow)`">
          <!-- Left D-Shaped Ear -->
          <path
            d="M 94 105 L 87 105 Q 80 105 80 112 L 80 130 Q 80 137 87 137 L 94 137 Z"
            :fill="`url(#${uid}-ear-grad)`"
            class="zirky-stroke-rim"
            stroke-width="1.5"
            stroke-linejoin="round"
          />
          <path
            d="M 94 109 L 88 109 Q 83 109 83 114 L 83 128 Q 83 133 88 133 L 94 133 Z"
            fill="#0d1520"
            stroke="rgba(255, 255, 255, 0.1)"
            stroke-width="0.8"
          />

          <!-- Right D-Shaped Ear -->
          <path
            d="M 226 105 L 233 105 Q 240 105 240 112 L 240 130 Q 240 137 233 137 L 226 137 Z"
            :fill="`url(#${uid}-ear-grad)`"
            class="zirky-stroke-rim"
            stroke-width="1.5"
            stroke-linejoin="round"
          />
          <path
            d="M 226 109 L 232 109 Q 237 109 237 114 L 237 128 Q 237 133 232 133 L 226 133 Z"
            fill="#0d1520"
            stroke="rgba(255, 255, 255, 0.1)"
            stroke-width="0.8"
          />

          <!-- Main Glassmorphic Head Chassis -->
          <rect
            x="94"
            y="68"
            width="132"
            height="106"
            rx="20"
            :fill="`url(#${uid}-chassis-head)`"
            class="zirky-stroke-rim"
            stroke-width="2.2"
          />
          <!-- Top-edge glass specular highlight -->
          <path
            d="M 112 70.5 H 208"
            stroke="rgba(255, 255, 255, 0.18)"
            stroke-width="1.6"
            stroke-linecap="round"
          />

          <!-- OLED-under-Glass Visor -->
          <rect
            x="108"
            y="86"
            width="104"
            height="74"
            rx="14"
            :fill="`url(#${uid}-screen)`"
            stroke="rgba(255, 255, 255, 0.1)"
            stroke-width="1.4"
          />

          <!-- Cross-fading Visor Expressions -->
          <g :clip-path="`url(#${uid}-screen-clip)`">
            <!-- IDLE -->
            <g class="zirky-expr" :class="{ 'is-active': state === 'idle' }" transform-origin="160 122">
              <g class="zirky-eye-blink" transform-origin="160 122">
                <g :filter="`url(#${uid}-neon)`">
                  <rect x="124" y="108" width="22" height="26" rx="7" class="zirky-fill-accent" />
                  <rect x="127" y="111" width="8" height="9" rx="3" fill="#ffffff" />
                  <circle cx="140" cy="128" r="2.2" fill="#ffffff" opacity="0.9" />
                </g>
                <rect x="121" y="138" width="12" height="3.5" rx="1.7" class="zirky-fill-accent" opacity="0.45" />
                <g :filter="`url(#${uid}-neon)`">
                  <rect x="174" y="108" width="22" height="26" rx="7" class="zirky-fill-accent" />
                  <rect x="177" y="111" width="8" height="9" rx="3" fill="#ffffff" />
                  <circle cx="190" cy="128" r="2.2" fill="#ffffff" opacity="0.9" />
                </g>
                <rect x="187" y="138" width="12" height="3.5" rx="1.7" class="zirky-fill-accent" opacity="0.45" />
                <path d="M 154 135 Q 160 141 166 135" fill="none" class="zirky-stroke-bright" stroke-width="2.5" stroke-linecap="round" :filter="`url(#${uid}-neon)`" />
              </g>
            </g>

            <!-- THINKING / TINKERING (Seamless Infinite Scrolling Terminal) -->
            <g class="zirky-expr" :class="{ 'is-active': state === 'thinking' }" transform-origin="160 122">
              <g class="zirky-term-scroll" opacity="0.9">
                <!-- Tile A (6 rows x 9px = 54px) -->
                <rect x="116" y="92" width="44" height="3.5" rx="1.7" class="zirky-fill-accent" />
                <rect x="116" y="101" width="76" height="3.5" rx="1.7" class="zirky-fill-bright" />
                <rect x="116" y="110" width="58" height="3.5" rx="1.7" class="zirky-fill-accent" opacity="0.7" />
                <rect x="116" y="119" width="82" height="3.5" rx="1.7" class="zirky-fill-bright" opacity="0.85" />
                <rect x="116" y="128" width="49" height="3.5" rx="1.7" class="zirky-fill-accent" opacity="0.65" />
                <rect x="116" y="137" width="68" height="3.5" rx="1.7" class="zirky-fill-bright" />
                <!-- Tile B (exact +54px offset for seamless loop) -->
                <rect x="116" y="146" width="44" height="3.5" rx="1.7" class="zirky-fill-accent" />
                <rect x="116" y="155" width="76" height="3.5" rx="1.7" class="zirky-fill-bright" />
                <rect x="116" y="164" width="58" height="3.5" rx="1.7" class="zirky-fill-accent" opacity="0.7" />
                <rect x="116" y="173" width="82" height="3.5" rx="1.7" class="zirky-fill-bright" opacity="0.85" />
                <rect x="116" y="182" width="49" height="3.5" rx="1.7" class="zirky-fill-accent" opacity="0.65" />
                <rect x="116" y="191" width="68" height="3.5" rx="1.7" class="zirky-fill-bright" />
              </g>
              <rect x="116" y="148" width="10" height="4" rx="1" fill="#ffffff" class="zirky-cursor-blink" />
            </g>

            <!-- ALERT (Cute startled wide eyes + sweat drop + 'o' mouth from svgs/zirky-alert.svg) -->
            <g class="zirky-expr" :class="{ 'is-active': state === 'alert' }" transform-origin="160 122">
              <g :filter="`url(#${uid}-neon)`">
                <rect x="122" y="104" width="24" height="28" rx="10" fill="#f97316" />
                <rect x="125" y="107" width="8" height="9" rx="3" fill="#ffffff" />
                <circle cx="138" cy="124" r="2.5" fill="#ffffff" opacity="0.9" />
              </g>
              <path d="M 118 108 Q 115 113 118 116 Q 121 113 118 108 Z" fill="#38bdf8" opacity="0.85" />
              <g :filter="`url(#${uid}-neon)`">
                <rect x="174" y="104" width="24" height="28" rx="10" fill="#f97316" />
                <rect x="177" y="107" width="8" height="9" rx="3" fill="#ffffff" />
                <circle cx="190" cy="124" r="2.5" fill="#ffffff" opacity="0.9" />
              </g>
              <ellipse cx="160" cy="138" rx="4.5" ry="6" fill="#f97316" stroke="#ffffff" stroke-width="1" :filter="`url(#${uid}-neon)`" />
            </g>

            <!-- CELEBRATING -->
            <g class="zirky-expr" :class="{ 'is-active': state === 'celebrating' }" transform-origin="160 122">
              <g :filter="`url(#${uid}-neon)`">
                <path d="M 122 124 Q 134 108 146 124" fill="none" class="zirky-stroke-bright" stroke-width="4.5" stroke-linecap="round" />
                <path d="M 174 124 Q 186 108 198 124" fill="none" class="zirky-stroke-bright" stroke-width="4.5" stroke-linecap="round" />
                <path d="M 148 134 Q 160 146 172 134" fill="none" class="zirky-stroke-accent" stroke-width="3.2" stroke-linecap="round" />
              </g>
            </g>

            <!-- SLEEPING -->
            <g class="zirky-expr" :class="{ 'is-active': state === 'sleeping' }" transform-origin="160 122">
              <line x1="122" y1="122" x2="146" y2="122" class="zirky-stroke-accent" stroke-width="3.5" stroke-linecap="round" opacity="0.7" />
              <line x1="174" y1="122" x2="198" y2="122" class="zirky-stroke-accent" stroke-width="3.5" stroke-linecap="round" opacity="0.7" />
              <circle cx="160" cy="138" r="3" class="zirky-fill-bright" opacity="0.55" />
            </g>
          </g>

          <!-- Diagonal Glass Visor Sheen -->
          <path
            d="M 112 90 L 198 90 Q 206 90 206 98 L 206 106 L 112 90 Z"
            fill="rgba(255, 255, 255, 0.085)"
            pointer-events="none"
          />
        </g>
      </g>
    </svg>
  </div>
</template>

<script setup lang="ts">
import { useId } from 'vue';

withDefaults(
  defineProps<{
    state?: 'idle' | 'thinking' | 'alert' | 'celebrating' | 'sleeping';
    size?: number;
  }>(),
  {
    state: 'idle',
    size: 48,
  }
);

const uid = useId().replace(/[^a-zA-Z0-9_-]/g, '');
</script>

<style scoped>
.zirky-avatar-wrap {
  --zirky-accent: var(--color-accent, #2dd4bf);
  --zirky-bright: var(--color-accent-bright, #5eead4);
  --zirky-rim: rgba(71, 210, 201, 0.42);
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.zirky-avatar-wrap.is-alert {
  --zirky-accent: #f97316;
  --zirky-bright: #fbbf24;
  --zirky-rim: rgba(249, 115, 22, 0.55);
}

.zirky-alert-badge {
  opacity: 0;
  transform: scale(0.7);
  transition: opacity 200ms ease, transform 220ms cubic-bezier(0.22, 1, 0.36, 1);
  pointer-events: none;
}

.zirky-alert-badge.is-active {
  opacity: 1;
  transform: scale(1);
  animation: badgeBob 1.2s ease-in-out infinite alternate;
}

.zirky-avatar-wrap.is-celebrating {
  --zirky-accent: #10b981;
  --zirky-bright: var(--color-accent-bright, #6ee7b7);
  --zirky-rim: rgba(52, 211, 153, 0.55);
}

.zirky-avatar-wrap.is-sleeping {
  --zirky-accent: rgba(71, 210, 201, 0.55);
  --zirky-bright: rgba(148, 163, 184, 0.8);
  --zirky-rim: rgba(148, 163, 184, 0.25);
}

.zirky-stop-accent {
  stop-color: var(--zirky-accent);
  transition: stop-color 350ms ease;
}

.zirky-fill-accent {
  fill: var(--zirky-accent);
  transition: fill 350ms ease;
}

.zirky-fill-bright {
  fill: var(--zirky-bright);
  transition: fill 350ms ease;
}

.zirky-stroke-accent {
  stroke: var(--zirky-accent);
  transition: stroke 350ms ease;
}

.zirky-stroke-bright {
  stroke: var(--zirky-bright);
  transition: stroke 350ms ease;
}

.zirky-stroke-rim {
  stroke: var(--zirky-rim);
  transition: stroke 350ms ease;
}

/* Smooth cross-fade for visor expressions */
.zirky-expr {
  opacity: 0;
  transform: scale(0.92);
  transition:
    opacity 180ms cubic-bezier(0.22, 1, 0.36, 1),
    transform 220ms cubic-bezier(0.22, 1, 0.36, 1);
}

.zirky-expr.is-active {
  opacity: 1;
  transform: scale(1);
}

/* Continuous physics layers */
.zirky-float-rig {
  animation: zirkyHover 3.2s ease-in-out infinite alternate;
}

.zirky-hand-l {
  animation: handBobL 3.2s ease-in-out infinite alternate;
  transition: transform 350ms ease;
}

.zirky-hand-r {
  animation: handBobR 3.2s ease-in-out infinite alternate -0.5s;
  transition: transform 350ms ease;
}

.zirky-jet-flicker {
  animation: jetFlicker 1.5s ease-in-out infinite alternate;
}

.zirky-eye-blink {
  animation: eyeGlow 3.6s ease-in-out infinite;
}

.zirky-rune-pulse {
  animation: runeShine 2.5s ease-in-out infinite alternate;
}

.zirky-term-scroll {
  animation: termScroll 2.2s linear infinite;
}

.zirky-cursor-blink {
  animation: cursorBlink 0.9s steps(2, start) infinite;
}

.is-alert .zirky-head-rig {
  animation: alertJitter 0.32s ease-in-out infinite alternate;
}

.is-thinking .zirky-head-rig {
  animation: headSway 3.4s ease-in-out infinite alternate;
}

@keyframes zirkyHover {
  0% { transform: translateY(0px); }
  100% { transform: translateY(-10px); }
}

@keyframes handBobL {
  0% { transform: translateY(0px) rotate(0deg); }
  100% { transform: translateY(-12px) rotate(-4deg); }
}

@keyframes handBobR {
  0% { transform: translateY(0px) rotate(0deg); }
  100% { transform: translateY(-10px) rotate(5deg); }
}

@keyframes jetFlicker {
  0% { transform: scaleY(0.92) scaleX(0.96); opacity: 0.85; }
  100% { transform: scaleY(1.1) scaleX(1.04); opacity: 1; }
}

@keyframes eyeGlow {
  0%, 90%, 100% { transform: scaleY(1); }
  94% { transform: scaleY(0.08); }
}

@keyframes runeShine {
  0% { opacity: 0.85; }
  100% { opacity: 1; }
}

@keyframes termScroll {
  0% { transform: translateY(0px); }
  100% { transform: translateY(-54px); }
}

@keyframes cursorBlink {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.15; }
}

@keyframes alertJitter {
  0% { transform: translate(-1.5px, 0.5px) rotate(-0.8deg); }
  100% { transform: translate(1.5px, -0.5px) rotate(0.8deg); }
}

@keyframes badgeBob {
  0% { transform: translateY(0px) scale(0.96); }
  100% { transform: translateY(-4px) scale(1.04); }
}

@keyframes headSway {
  0% { transform: rotate(-3deg); }
  100% { transform: rotate(3.5deg); }
}

@media (prefers-reduced-motion: reduce) {
  .zirky-float-rig,
  .zirky-hand-l,
  .zirky-hand-r,
  .zirky-jet-flicker,
  .zirky-eye-blink,
  .zirky-term-scroll,
  .zirky-head-rig {
    animation: none !important;
  }
}
</style>

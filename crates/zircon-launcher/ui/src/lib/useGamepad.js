/**
 * Composable for controller detection, Xbox/PlayStation/Nintendo glyph mapping,
 * spatial focus navigation, and instant "press any button" pairing.
 */
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';

export function detectControllerFamily(id = '') {
  const lower = id.toLowerCase();
  if (
    lower.includes('dualsense') ||
    lower.includes('dualshock') ||
    lower.includes('playstation') ||
    lower.includes('054c') ||
    lower.includes('sony')
  ) {
    return 'playstation';
  }
  if (
    lower.includes('nintendo') ||
    lower.includes('switch') ||
    lower.includes('pro controller') ||
    lower.includes('joy-con') ||
    lower.includes('057e')
  ) {
    return 'nintendo';
  }
  return 'xbox';
}

export function getControllerGlyphs(family = 'xbox') {
  if (family === 'playstation') {
    return { confirm: '✕', back: '◯', alt: '△', secondary: '□', start: 'OPTIONS' };
  }
  if (family === 'nintendo') {
    return { confirm: 'A', back: 'B', alt: 'X', secondary: 'Y', start: '+' };
  }
  return { confirm: 'A', back: 'B', alt: 'Y', secondary: 'X', start: 'Menu' };
}

export function getShortControllerName(id = '', index = 0) {
  const family = detectControllerFamily(id);
  if (family === 'playstation') return `PlayStation Pad ${index + 1}`;
  if (family === 'nintendo') return `Switch Pro ${index + 1}`;
  const lower = id.toLowerCase();
  if (lower.includes('xbox') || lower.includes('xinput')) return `Xbox Controller ${index + 1}`;
  return `Controller ${index + 1}`;
}

export function useGamepad(options = {}) {
  const gamepads = ref([]);
  const usingGamepad = ref(false);
  const lastActiveFamily = ref('xbox');

  const glyphs = computed(() => getControllerGlyphs(lastActiveFamily.value));

  let rafId = null;
  let lastNavAt = 0;
  const prevButtonStates = new Map();

  function scanGamepads() {
    if (typeof navigator === 'undefined' || !navigator.getGamepads) {
      gamepads.value = [];
      return;
    }
    const raw = navigator.getGamepads();
    const list = [];
    for (let i = 0; i < raw.length; i++) {
      const gp = raw[i];
      if (!gp || !gp.connected) continue;
      const family = detectControllerFamily(gp.id);
      list.push({
        id: gp.id,
        index: gp.index,
        family,
        shortName: getShortControllerName(gp.id, gp.index),
        glyphs: getControllerGlyphs(family),
      });
    }
    gamepads.value = list;
  }

  function pollLoop(ts) {
    if (typeof navigator !== 'undefined' && navigator.getGamepads) {
      const raw = navigator.getGamepads();
      for (let i = 0; i < raw.length; i++) {
        const gp = raw[i];
        if (!gp || !gp.connected) continue;

        const family = detectControllerFamily(gp.id);
        const prev = prevButtonStates.get(gp.index) || [];
        const pressedNow = gp.buttons.map((b) => Boolean(b?.pressed));

        for (let bIdx = 0; bIdx < pressedNow.length; bIdx++) {
          if (pressedNow[bIdx] && !prev[bIdx]) {
            usingGamepad.value = true;
            lastActiveFamily.value = family;
            if (typeof options.onButtonPress === 'function') {
              options.onButtonPress({
                gamepadId: gp.id,
                gamepadIndex: gp.index,
                family,
                shortName: getShortControllerName(gp.id, gp.index),
                buttonIndex: bIdx,
              });
            }
          }
        }
        prevButtonStates.set(gp.index, pressedNow);

        // Optional directional navigation from stick / d-pad
        if (typeof options.onDirection === 'function' && ts - lastNavAt > 210) {
          const lx = gp.axes?.[0] ?? 0;
          const ly = gp.axes?.[1] ?? 0;
          let dir = null;
          if (gp.buttons?.[12]?.pressed || ly < -0.65) dir = 'up';
          else if (gp.buttons?.[13]?.pressed || ly > 0.65) dir = 'down';
          else if (gp.buttons?.[14]?.pressed || lx < -0.65) dir = 'left';
          else if (gp.buttons?.[15]?.pressed || lx > 0.65) dir = 'right';
          if (dir) {
            usingGamepad.value = true;
            lastActiveFamily.value = family;
            lastNavAt = ts;
            options.onDirection(dir, gp);
          }
        }
      }
    }
    rafId = requestAnimationFrame(pollLoop);
  }

  function onMouseMove() {
    usingGamepad.value = false;
  }

  onMounted(() => {
    scanGamepads();
    window.addEventListener('gamepadconnected', scanGamepads);
    window.addEventListener('gamepaddisconnected', scanGamepads);
    window.addEventListener('mousemove', onMouseMove, { passive: true });
    rafId = requestAnimationFrame(pollLoop);
  });

  onBeforeUnmount(() => {
    window.removeEventListener('gamepadconnected', scanGamepads);
    window.removeEventListener('gamepaddisconnected', scanGamepads);
    window.removeEventListener('mousemove', onMouseMove);
    if (rafId !== null) cancelAnimationFrame(rafId);
  });

  return {
    gamepads,
    usingGamepad,
    lastActiveFamily,
    glyphs,
    scanGamepads,
  };
}

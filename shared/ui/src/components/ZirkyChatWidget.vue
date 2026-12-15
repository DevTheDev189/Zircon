<template>
  <Teleport to="body">
    <template v-if="enabled">
    <!-- Floating Zirky Launcher Button -->
    <button
      type="button"
      class="zirky-fab"
      :class="{ 'is-open': open, 'is-hide-mobile-fab': hideMobileFab }"
      :title="open ? 'Close Zirky Chat (Ctrl+/)' : 'Ask Zirky AI (Ctrl+/)'"
      aria-label="Toggle Zirky AI Chat"
      @click="open = !open"
    >
      <ZirkyAvatar :state="loading ? 'thinking' : hasAlert ? 'alert' : 'idle'" :size="48" />
      <span v-if="!open" class="zirky-fab-pill">Ask Zirky</span>
    </button>

    <!-- Floating Cyber-Obsidian Chat Panel -->
    <Transition name="zirky-panel">
      <section v-if="open" class="zirky-chat-panel" role="dialog" aria-label="Zirky AI Assistant">
        <header class="zirky-chat-header">
          <div class="zirky-chat-brand">
            <ZirkyAvatar :state="loading ? 'thinking' : 'idle'" :size="38" />
            <div>
              <div class="zirky-chat-title">Zirky AI</div>
              <div class="zirky-chat-context">{{ contextLabel || 'Ready to help' }}</div>
            </div>
          </div>
          <div class="zirky-chat-header-actions">
            <button
              v-if="messages.length"
              type="button"
              class="zirky-icon-btn"
              title="Clear conversation"
              @click="clearChat"
            >
              Clear
            </button>
            <button
              type="button"
              class="zirky-icon-btn"
              title="Close (Esc)"
              @click="open = false"
            >
              ✕
            </button>
          </div>
        </header>

        <div ref="scrollEl" class="zirky-chat-messages">
          <div v-if="!configured && !messages.length" class="zirky-empty-state">
            <ZirkyAvatar state="sleeping" :size="68" />
            <p class="zirky-empty-title">Zirky AI isn’t configured yet</p>
            <p class="zirky-empty-sub">
              Add an AI provider (OpenAI, OpenRouter, Anthropic, or local Ollama) to use Zirky, or disable Zirky in Settings if you prefer no AI features.
            </p>
            <div class="zirky-setup-actions">
              <button
                type="button"
                class="zirky-setup-primary"
                @click="open = false; emit('open-settings', 'provider')"
              >
                Add AI Provider
              </button>
              <button
                type="button"
                class="zirky-setup-ghost"
                @click="open = false; emit('open-settings', 'disable')"
              >
                Disable Zirky
              </button>
            </div>
          </div>

          <div v-else-if="!messages.length" class="zirky-empty-state">
            <ZirkyAvatar state="idle" :size="68" />
            <p class="zirky-empty-title">What can I help you build or fix?</p>
            <p class="zirky-empty-sub">
              I can diagnose crashes, edit configs, manage mods &amp; players, or change your Zircon theme.
            </p>
            <div class="zirky-quick-grid">
              <button
                v-for="prompt in quickPrompts"
                :key="prompt"
                type="button"
                class="zirky-quick-chip"
                @click="sendPrompt(prompt)"
              >
                {{ prompt }}
              </button>
            </div>
          </div>

          <div
            v-for="(msg, idx) in messages"
            :key="idx"
            class="zirky-msg"
            :class="`is-${msg.role}`"
          >
            <div v-if="msg.toolEvents?.length" class="zirky-tool-list">
              <span
                v-for="(ev, tIdx) in msg.toolEvents"
                :key="tIdx"
                class="zirky-tool-chip"
                :class="ev.success ? 'is-ok' : 'is-err'"
                :title="ev.summary"
              >
                {{ ev.success ? '✓' : '!' }} {{ ev.tool }}
              </span>
            </div>
            <div class="zirky-msg-bubble">{{ msg.content }}</div>
          </div>

          <div v-if="loading" class="zirky-msg is-assistant">
            <div class="zirky-msg-bubble is-thinking">Thinking &amp; running tools...</div>
          </div>
        </div>

        <form class="zirky-chat-input-bar" @submit.prevent="submitInput">
          <textarea
            v-model="draft"
            rows="1"
            class="zirky-chat-input"
            :placeholder="configured ? 'Ask Zirky to fix a crash, edit a config, or change theme...' : 'Configure an AI provider in Settings to chat with Zirky...'"
            :disabled="loading || !configured"
            @keydown.enter.exact.prevent="submitInput"
          />
          <button
            type="submit"
            class="zirky-send-btn"
            :disabled="loading || !configured || !draft.trim()"
          >
            Send
          </button>
        </form>
      </section>
    </Transition>
    </template>
  </Teleport>
</template>

<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from 'vue';
import ZirkyAvatar from './ZirkyAvatar.vue';

export interface ZirkyWidgetToolEvent {
  tool: string;
  success: boolean;
  summary: string;
}

export interface ZirkyWidgetMessage {
  role: 'user' | 'assistant';
  content: string;
  toolEvents?: ZirkyWidgetToolEvent[];
}

export interface ZirkyWidgetResult {
  reply: string;
  toolEvents?: ZirkyWidgetToolEvent[];
}

const props = withDefaults(
  defineProps<{
    enabled?: boolean;
    configured?: boolean;
    hideMobileFab?: boolean;
    contextLabel?: string;
    hasAlert?: boolean;
    quickPrompts?: string[];
    onSend: (history: { role: 'user' | 'assistant'; content: string }[]) => Promise<ZirkyWidgetResult>;
  }>(),
  {
    enabled: true,
    configured: true,
    hideMobileFab: false,
    contextLabel: 'Zircon Copilot',
    hasAlert: false,
    quickPrompts: () => [
      'Check why my server crashed',
      'Switch theme to Amethyst Purple',
      'List installed mods',
      'Set view-distance to 8',
    ],
  }
);

const emit = defineEmits<{
  'open-settings': [focus: 'provider' | 'disable'];
}>();

const open = ref(false);
const loading = ref(false);
const draft = ref('');
const messages = ref<ZirkyWidgetMessage[]>([]);
const scrollEl = ref<HTMLElement | null>(null);

async function scrollToBottom() {
  await nextTick();
  if (scrollEl.value) {
    scrollEl.value.scrollTop = scrollEl.value.scrollHeight;
  }
}

function clearChat() {
  messages.value = [];
}

function sendPrompt(text: string) {
  draft.value = text;
  submitInput();
}

async function submitInput() {
  const text = draft.value.trim();
  if (!text || loading.value) return;
  draft.value = '';
  messages.value.push({ role: 'user', content: text });
  await scrollToBottom();

  loading.value = true;
  try {
    const history = messages.value.map((m) => ({ role: m.role, content: m.content }));
    const res = await props.onSend(history);
    messages.value.push({
      role: 'assistant',
      content: res.reply || 'Done.',
      toolEvents: res.toolEvents,
    });
  } catch (e) {
    messages.value.push({
      role: 'assistant',
      content: `Error: ${e instanceof Error ? e.message : String(e)}`,
    });
  } finally {
    loading.value = false;
    await scrollToBottom();
  }
}

function onKeyDown(e: KeyboardEvent) {
  if ((e.ctrlKey || e.metaKey) && e.key === '/') {
    e.preventDefault();
    open.value = !open.value;
  } else if (e.key === 'Escape' && open.value) {
    open.value = false;
  }
}

function onZirkyDiagnoseEvent(e: Event) {
  const ce = e as CustomEvent<{ prompt?: string }>;
  open.value = true;
  sendPrompt(ce.detail?.prompt || 'Check why my server crashed');
}

function onZirkyToggleEvent() {
  open.value = !open.value;
}

onMounted(() => {
  window.addEventListener('keydown', onKeyDown);
  window.addEventListener('zircon:zirky-diagnose', onZirkyDiagnoseEvent);
  window.addEventListener('zircon:zirky-toggle', onZirkyToggleEvent);
});
onUnmounted(() => {
  window.removeEventListener('keydown', onKeyDown);
  window.removeEventListener('zircon:zirky-diagnose', onZirkyDiagnoseEvent);
  window.removeEventListener('zircon:zirky-toggle', onZirkyToggleEvent);
});
</script>

<style scoped>
.zirky-fab {
  position: fixed;
  right: 20px;
  bottom: 20px;
  z-index: 60;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 6px 12px 6px 6px;
  border-radius: 999px;
  background: rgba(11, 16, 24, 0.88);
  backdrop-filter: blur(14px);
  border: 1px solid rgba(71, 210, 201, 0.42);
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.55), 0 0 18px var(--color-accent-glow, rgba(71, 210, 201, 0.2));
  color: #f8fafc;
  cursor: pointer;
  transition: transform 0.2s ease, border-color 0.2s ease;
}

.zirky-fab.is-open {
  padding: 6px;
}

.zirky-fab:hover {
  transform: translateY(-2px);
  border-color: var(--color-accent-bright, #6ef3eb);
}

.zirky-fab-pill {
  font-size: 0.78rem;
  font-weight: 700;
  letter-spacing: 0.02em;
  color: var(--color-accent-bright, #6ef3eb);
}

.zirky-chat-panel {
  position: fixed;
  right: 20px;
  bottom: 84px;
  z-index: 60;
  width: min(410px, calc(100vw - 24px));
  height: min(560px, calc(100vh - 110px));
  display: flex;
  flex-direction: column;
  border-radius: 18px;
  background: rgba(8, 12, 19, 0.94);
  backdrop-filter: blur(18px);
  border: 1px solid rgba(71, 210, 201, 0.35);
  box-shadow: 0 22px 60px rgba(0, 0, 0, 0.65);
  overflow: hidden;
}

.zirky-chat-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 14px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  background: rgba(255, 255, 255, 0.02);
}

.zirky-chat-brand {
  display: flex;
  align-items: center;
  gap: 10px;
}

.zirky-chat-title {
  font-size: 0.9rem;
  font-weight: 800;
  color: #f8fafc;
}

.zirky-chat-context {
  font-size: 0.72rem;
  color: var(--color-accent-bright, #6ef3eb);
}

.zirky-chat-header-actions {
  display: flex;
  align-items: center;
  gap: 6px;
}

.zirky-icon-btn {
  padding: 4px 9px;
  border-radius: 8px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  background: transparent;
  color: #cbd5e1;
  font-size: 0.74rem;
  cursor: pointer;
}

.zirky-icon-btn:hover {
  background: rgba(255, 255, 255, 0.08);
  color: #ffffff;
}

.zirky-chat-messages {
  flex: 1;
  overflow-y: auto;
  padding: 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.zirky-empty-state {
  margin: auto 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 8px;
  padding: 12px;
}

.zirky-empty-title {
  margin: 0;
  font-size: 0.92rem;
  font-weight: 700;
  color: #f8fafc;
}

.zirky-empty-sub {
  margin: 0;
  font-size: 0.78rem;
  color: #94a3b8;
  max-width: 300px;
}

.zirky-quick-grid {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 6px;
  margin-top: 6px;
}

.zirky-quick-chip {
  padding: 6px 10px;
  border-radius: 999px;
  border: 1px solid rgba(71, 210, 201, 0.3);
  background: rgba(71, 210, 201, 0.08);
  color: #e2e8f0;
  font-size: 0.73rem;
  cursor: pointer;
}

.zirky-quick-chip:hover {
  background: rgba(71, 210, 201, 0.18);
}

.zirky-setup-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
  margin-top: 8px;
}

.zirky-setup-primary {
  padding: 7px 14px;
  border-radius: 10px;
  border: 1px solid var(--color-accent, #47d2c9);
  background: rgba(71, 210, 201, 0.2);
  color: #f8fafc;
  font-size: 0.78rem;
  font-weight: 700;
  cursor: pointer;
}

.zirky-setup-primary:hover {
  background: rgba(71, 210, 201, 0.3);
}

.zirky-setup-ghost {
  padding: 7px 14px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.14);
  background: rgba(255, 255, 255, 0.04);
  color: #cbd5e1;
  font-size: 0.78rem;
  font-weight: 600;
  cursor: pointer;
}

.zirky-setup-ghost:hover {
  background: rgba(255, 255, 255, 0.1);
  color: #ffffff;
}

.zirky-msg {
  display: flex;
  flex-direction: column;
  gap: 4px;
  max-width: 88%;
}

.zirky-msg.is-user {
  align-self: flex-end;
}

.zirky-msg.is-assistant {
  align-self: flex-start;
}

.zirky-tool-list {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.zirky-tool-chip {
  font-family: ui-monospace, monospace;
  font-size: 0.68rem;
  padding: 2px 7px;
  border-radius: 6px;
}

.zirky-tool-chip.is-ok {
  background: rgba(16, 185, 129, 0.16);
  border: 1px solid rgba(16, 185, 129, 0.35);
  color: #6ee7b7;
}

.zirky-tool-chip.is-err {
  background: rgba(244, 63, 94, 0.16);
  border: 1px solid rgba(244, 63, 94, 0.35);
  color: #fda4af;
}

.zirky-msg-bubble {
  padding: 9px 12px;
  border-radius: 12px;
  font-size: 0.82rem;
  line-height: 1.45;
  white-space: pre-wrap;
  word-break: break-word;
}

.zirky-msg.is-user .zirky-msg-bubble {
  background: rgba(71, 210, 201, 0.18);
  border: 1px solid rgba(71, 210, 201, 0.35);
  color: #f8fafc;
}

.zirky-msg.is-assistant .zirky-msg-bubble {
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.08);
  color: #e2e8f0;
}

.zirky-msg-bubble.is-thinking {
  color: var(--color-accent-bright, #6ef3eb);
  font-style: italic;
}

.zirky-chat-input-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 12px;
  border-top: 1px solid rgba(255, 255, 255, 0.08);
  background: rgba(5, 8, 13, 0.9);
}

.zirky-chat-input {
  flex: 1;
  resize: none;
  padding: 8px 10px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: rgba(15, 23, 34, 0.85);
  color: #f8fafc;
  font-size: 0.82rem;
  font-family: inherit;
  outline: none;
}

.zirky-chat-input:focus {
  border-color: var(--color-accent, #47d2c9);
}

.zirky-send-btn {
  padding: 8px 14px;
  border-radius: 10px;
  border: 1px solid var(--color-accent, #47d2c9);
  background: rgba(71, 210, 201, 0.2);
  color: #f8fafc;
  font-size: 0.8rem;
  font-weight: 700;
  cursor: pointer;
}

.zirky-send-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.zirky-panel-enter-active,
.zirky-panel-leave-active {
  transition: opacity 0.18s ease, transform 0.2s cubic-bezier(0.22, 1, 0.36, 1);
}

.zirky-panel-enter-from,
.zirky-panel-leave-to {
  opacity: 0;
  transform: translateY(10px) scale(0.97);
}

@media (max-width: 767px) {
  .zirky-fab.is-hide-mobile-fab {
    display: none;
  }
  .zirky-chat-panel {
    top: 64px;
    right: 12px;
    bottom: auto;
    height: min(520px, calc(100vh - 140px));
  }
}
</style>

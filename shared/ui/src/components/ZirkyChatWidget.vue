<template>
  <Teleport to="body">
    <template v-if="enabled">
    <!-- Floating Zirky Launcher Dot/Pill (expands into chat panel) -->
    <Transition name="zirky-fab">
      <button
        v-if="!open"
        type="button"
        class="zirky-fab"
        :class="{ 'is-hide-mobile-fab': hideMobileFab }"
        title="Ask Zirky AI (Ctrl+/)"
        aria-label="Open Zirky AI Chat"
        @click="open = true"
      >
        <ZirkyAvatar :state="zirkyState" :size="48" />
        <span class="zirky-fab-pill">Ask Zirky</span>
      </button>
    </Transition>

    <!-- Floating Cyber-Obsidian Chat Panel (expands from bottom-right dot) -->
    <Transition name="zirky-panel">
      <section v-if="open" class="zirky-chat-panel" role="dialog" aria-label="Zirky AI Assistant">
        <!-- Single Unified Zirky Avatar: big in empty-state hero, flies up to header corner when active -->
        <div class="zirky-stage-avatar" :class="{ 'is-hero': isHeroZirky }">
          <ZirkyAvatar :state="zirkyState" :size="isHeroZirky ? 96 : 38" />
        </div>

        <header class="zirky-chat-header">
          <div class="zirky-chat-brand" :class="{ 'has-corner-avatar': !isHeroZirky }">
            <div>
              <div class="zirky-chat-title">Zirky AI</div>
              <div class="zirky-chat-context">{{ zirkyStatusSubtitle }}</div>
            </div>
          </div>
          <div class="zirky-chat-header-actions">
            <button
              v-if="onSaveSession || sessions?.length"
              type="button"
              class="zirky-icon-btn"
              :class="{ 'is-active': showHistory }"
              title="Past chat sessions"
              @click="showHistory = !showHistory"
            >
              History{{ sessions?.length ? ` (${sessions.length})` : '' }}
            </button>
            <button
              v-if="messages.length"
              type="button"
              class="zirky-icon-btn"
              title="Start new chat"
              @click="clearChat"
            >
              New Chat
            </button>
            <button
              type="button"
              class="zirky-icon-btn"
              title="Minimize to corner (Esc)"
              aria-label="Minimize Zirky AI Chat"
              @click="open = false"
            >
              ✕
            </button>
          </div>
        </header>

        <!-- Saved Sessions Drawer -->
        <div v-if="showHistory" class="zirky-history-panel">
          <div class="zirky-history-head">
            <span>Saved Conversations</span>
            <button type="button" class="zirky-icon-btn" @click="showHistory = false">Back</button>
          </div>
          <div v-if="!sessions?.length" class="zirky-history-empty">
            No saved sessions yet. Start a chat and it will be saved to disk automatically.
          </div>
          <div v-else class="zirky-history-list">
            <div
              v-for="sess in sessions"
              :key="sess.id"
              class="zirky-history-item"
              :class="{ 'is-current': sess.id === currentSessionId }"
              @click="resumeSession(sess)"
            >
              <div class="zirky-history-meta">
                <div class="zirky-history-title">{{ sess.title || 'Untitled chat' }}</div>
                <div class="zirky-history-sub">
                  {{ sess.messages?.length || 0 }} msgs · {{ formatSessionTime(sess.updatedAt) }}
                </div>
              </div>
              <button
                v-if="onDeleteSession"
                type="button"
                class="zirky-history-del"
                title="Delete session"
                @click.stop="onDeleteSession(sess.id)"
              >
                ✕
              </button>
            </div>
          </div>
        </div>

        <div ref="scrollEl" class="zirky-chat-messages">
          <div v-if="!configured && !messages.length" class="zirky-empty-state is-hero-padded">
            <p class="zirky-empty-title">Zirky AI isn’t configured yet</p>
            <p class="zirky-empty-sub">
              Add an OpenRouter API key for instant access to Claude, GPT, Gemini, and free models — or run a local model with Ollama or LM Studio.
            </p>
            <div class="zirky-setup-actions">
              <button
                type="button"
                class="zirky-setup-primary"
                @click="open = false; emit('open-settings', 'provider')"
              >
                Add OpenRouter Key
              </button>
              <button
                type="button"
                class="zirky-setup-ghost"
                @click="open = false; emit('open-settings', 'local')"
              >
                Set up Locally
              </button>
              <button
                type="button"
                class="zirky-setup-ghost"
                @click="open = false"
              >
                Dismiss Zirky Window
              </button>
            </div>
          </div>

          <div v-else-if="!messages.length" class="zirky-empty-state is-hero-padded">
            <p class="zirky-empty-title">What can I help you build or fix?</p>
            <p class="zirky-empty-sub">
              I can diagnose crashes, edit configs, manage mods &amp; players, or change your Zircon theme.
            </p>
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
            <div v-if="msg.role === 'assistant' && msg.thinking" class="zirky-thinking-box">
              <details>
                <summary class="zirky-thinking-summary">
                  <span>Thinking</span>
                  <span class="zirky-thinking-len">{{ msg.thinking.length }} chars</span>
                </summary>
                <div class="zirky-thinking-content">{{ msg.thinking }}</div>
              </details>
            </div>
            <div v-if="msg.role === 'assistant' && msg.content" class="zirky-output-label">Output</div>
            <div
              v-if="msg.role === 'assistant' && msg.content"
              class="zirky-msg-bubble zirky-md-body"
              v-html="formatZirkyMarkdown(msg.content)"
            />
            <div v-else-if="msg.role === 'user'" class="zirky-msg-bubble">{{ msg.content }}</div>

            <!-- Interactive 1-4 Options Prompt -->
            <div v-if="msg.role === 'assistant' && msg.options" class="zirky-options-card">
              <div class="zirky-options-q">{{ msg.options.question }}</div>
              <div class="zirky-options-grid">
                <button
                  v-for="(opt, oIdx) in msg.options.options.slice(0, 4)"
                  :key="oIdx"
                  type="button"
                  class="zirky-option-btn"
                  :class="{ 'is-chosen': msg.options.chosen === opt.label }"
                  :disabled="loading || Boolean(msg.options.chosen)"
                  @click="chooseOption(msg.options, opt)"
                >
                  {{ opt.label }}
                </button>
              </div>
            </div>

            <!-- High-Impact Tool Approval Gate -->
            <div v-if="msg.role === 'assistant' && msg.approval" class="zirky-approval-card">
              <div class="zirky-approval-head">
                <span class="zirky-approval-badge">Approval Required</span>
                <code class="zirky-inline-code">{{ msg.approval.tool }}</code>
              </div>
              <div class="zirky-approval-summary">{{ msg.approval.summary }}</div>
              <div v-if="!msg.approval.status || msg.approval.status === 'pending'" class="zirky-approval-actions">
                <button
                  type="button"
                  class="zirky-approve-btn"
                  :disabled="loading"
                  @click="handleApprovalDecision(msg.approval, true)"
                >
                  Approve &amp; Run
                </button>
                <button
                  type="button"
                  class="zirky-deny-btn"
                  :disabled="loading"
                  @click="handleApprovalDecision(msg.approval, false)"
                >
                  Deny
                </button>
              </div>
              <div v-else class="zirky-approval-resolved" :class="msg.approval.status === 'approved' ? 'is-ok' : 'is-denied'">
                {{
                  msg.approval.status === 'approved'
                    ? '✓ Approved'
                    : msg.approval.status === 'superseded'
                      ? '— Dismissed'
                      : '✕ Denied'
                }}
              </div>
            </div>
          </div>

          <div v-if="loading" class="zirky-msg is-assistant">
            <div class="zirky-msg-bubble is-thinking">
              <span class="zirky-throbber" aria-hidden="true">
                <span class="zirky-throbber-dot" />
                <span class="zirky-throbber-dot" />
                <span class="zirky-throbber-dot" />
              </span>
              <span>
                {{
                  activePhase === 'tools'
                    ? 'Running tools...'
                    : activePhase === 'output'
                      ? 'Streaming output...'
                      : 'Thinking...'
                }}
              </span>
            </div>
          </div>
        </div>

        <form class="zirky-chat-input-bar" @submit.prevent="submitInput">
          <textarea
            v-model="draft"
            rows="2"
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
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue';
import ZirkyAvatar from './ZirkyAvatar.vue';

export interface ZirkyWidgetToolEvent {
  tool: string;
  success: boolean;
  summary: string;
}

export interface ZirkyOptionItem {
  label: string;
  value: string;
}

export interface ZirkyOptionsPrompt {
  question: string;
  options: ZirkyOptionItem[];
  chosen?: string;
}

export interface ZirkyPendingApproval {
  id: string;
  tool: string;
  summary: string;
  arguments: Record<string, unknown>;
  status?: 'pending' | 'approved' | 'denied' | 'superseded';
}

export interface ZirkyApprovedCall {
  tool: string;
  arguments: Record<string, unknown>;
}

export interface ZirkyWidgetMessage {
  role: 'user' | 'assistant';
  content: string;
  thinking?: string;
  toolEvents?: ZirkyWidgetToolEvent[];
  options?: ZirkyOptionsPrompt;
  approval?: ZirkyPendingApproval;
}

export interface ZirkyWidgetResult {
  reply: string;
  toolEvents?: ZirkyWidgetToolEvent[];
  pendingOptions?: ZirkyOptionsPrompt;
  pendingApproval?: ZirkyPendingApproval;
}

export interface ZirkyStreamCallbacks {
  approvedCalls?: ZirkyApprovedCall[];
  onToken?: (chunk: string) => void;
  onThinking?: (chunk: string) => void;
  onPhase?: (phase: 'thinking' | 'tools' | 'output') => void;
  onToolEvent?: (ev: ZirkyWidgetToolEvent) => void;
  onOptions?: (prompt: ZirkyOptionsPrompt) => void;
  onApproval?: (approval: ZirkyPendingApproval) => void;
}

export interface ZirkyChatSession {
  id: string;
  title: string;
  updatedAt: number;
  messages: ZirkyWidgetMessage[];
}

const props = withDefaults(
  defineProps<{
    enabled?: boolean;
    configured?: boolean;
    hideMobileFab?: boolean;
    contextLabel?: string;
    hasAlert?: boolean;
    quickPrompts?: string[];
    sessions?: ZirkyChatSession[];
    onSaveSession?: (session: ZirkyChatSession) => Promise<void> | void;
    onDeleteSession?: (id: string) => Promise<void> | void;
    onSend: (
      history: { role: 'user' | 'assistant'; content: string }[],
      callbacks?: ZirkyStreamCallbacks
    ) => Promise<ZirkyWidgetResult>;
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
  'open-settings': [focus: 'provider' | 'local' | 'disable'];
}>();

const open = ref(false);
const showHistory = ref(false);
const loading = ref(false);
const activePhase = ref<'thinking' | 'tools' | 'output'>('thinking');
const draft = ref('');
const messages = ref<ZirkyWidgetMessage[]>([]);
const scrollEl = ref<HTMLElement | null>(null);
const currentSessionId = ref<string>(createSessionId());
const celebrating = ref(false);
const lastTurnHadError = ref(false);
let celebrateTimer: ReturnType<typeof setTimeout> | null = null;

const isHeroZirky = computed(() => !messages.value.length && !showHistory.value);

const zirkyState = computed<'idle' | 'thinking' | 'alert' | 'celebrating' | 'sleeping'>(() => {
  if (!props.configured) return 'sleeping';
  if (loading.value) return 'thinking';
  if (props.hasAlert || lastTurnHadError.value) return 'alert';
  if (celebrating.value) return 'celebrating';
  return 'idle';
});

const zirkyStatusSubtitle = computed(() => {
  if (!props.configured) return 'Setup required';
  if (loading.value) {
    if (activePhase.value === 'tools') return 'Running tools...';
    if (activePhase.value === 'output') return 'Writing response...';
    return 'Thinking...';
  }
  if (props.hasAlert || lastTurnHadError.value) return 'Attention needed';
  if (celebrating.value) return 'All set!';
  return props.contextLabel || 'Ready to help';
});

function triggerCelebration() {
  celebrating.value = true;
  if (celebrateTimer) clearTimeout(celebrateTimer);
  celebrateTimer = setTimeout(() => {
    celebrating.value = false;
  }, 2800);
}

function createSessionId(): string {
  return `z_${Date.now().toString(36)}_${Math.random().toString(36).slice(2, 7)}`;
}

function formatSessionTime(ts?: number): string {
  if (!ts) return '';
  const diffSec = Math.max(0, Math.floor((Date.now() - ts) / 1000));
  if (diffSec < 60) return 'just now';
  if (diffSec < 3600) return `${Math.floor(diffSec / 60)}m ago`;
  if (diffSec < 86400) return `${Math.floor(diffSec / 3600)}h ago`;
  return new Date(ts).toLocaleDateString();
}

function resumeSession(sess: ZirkyChatSession) {
  currentSessionId.value = sess.id;
  messages.value = (sess.messages || []).map((m) => ({
    role: m.role,
    content: m.content,
    toolEvents: m.toolEvents ? [...m.toolEvents] : undefined,
  }));
  showHistory.value = false;
  void scrollToBottom();
}

async function persistCurrentSession() {
  if (!props.onSaveSession || !messages.value.length) return;
  const firstUser = messages.value.find((m) => m.role === 'user')?.content?.trim() || 'Zirky chat';
  const title = firstUser.length > 52 ? `${firstUser.slice(0, 49)}...` : firstUser;
  await props.onSaveSession({
    id: currentSessionId.value,
    title,
    updatedAt: Date.now(),
    messages: messages.value.map((m) => ({
      role: m.role,
      content: m.content,
      toolEvents: m.toolEvents,
    })),
  });
}

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function formatInlineMarkdown(escaped: string): string {
  return escaped
    .replace(/`([^`\n]+)`/g, '<code class="zirky-inline-code">$1</code>')
    .replace(/\*\*([^*\n]+)\*\*/g, '<strong>$1</strong>')
    .replace(/(^|[^*])\*([^*\n]+)\*/g, '$1<em>$2</em>');
}

function formatZirkyMarkdown(raw: string): string {
  if (!raw) return '';
  const codeBlocks: string[] = [];
  const withTokens = raw.replace(/```([\w-]*)\n([\s\S]*?)```/g, (_m, _lang, code) => {
    const idx = codeBlocks.length;
    codeBlocks.push(`<pre class="zirky-code-block"><code>${escapeHtml(String(code).replace(/\n$/, ''))}</code></pre>`);
    return `\u0000CODEBLOCK_${idx}\u0000`;
  });

  const lines = withTokens.split(/\r?\n/);
  const out: string[] = [];
  let listType: 'ul' | 'ol' | null = null;

  const closeList = () => {
    if (listType) {
      out.push(`</${listType}>`);
      listType = null;
    }
  };

  for (const line of lines) {
    const trimmed = line.trim();
    const cbMatch = /^\u0000CODEBLOCK_(\d+)\u0000$/.exec(trimmed);
    if (cbMatch) {
      closeList();
      out.push(codeBlocks[Number(cbMatch[1])] || '');
      continue;
    }
    if (!trimmed) {
      closeList();
      continue;
    }
    const ulMatch = /^[-*]\s+(.+)$/.exec(trimmed);
    if (ulMatch) {
      if (listType !== 'ul') {
        closeList();
        listType = 'ul';
        out.push('<ul class="zirky-list">');
      }
      out.push(`<li>${formatInlineMarkdown(escapeHtml(ulMatch[1]))}</li>`);
      continue;
    }
    const olMatch = /^\d+\.\s+(.+)$/.exec(trimmed);
    if (olMatch) {
      if (listType !== 'ol') {
        closeList();
        listType = 'ol';
        out.push('<ol class="zirky-list is-ordered">');
      }
      out.push(`<li>${formatInlineMarkdown(escapeHtml(olMatch[1]))}</li>`);
      continue;
    }
    closeList();
    const hMatch = /^(#{1,3})\s+(.+)$/.exec(trimmed);
    if (hMatch) {
      out.push(`<p class="zirky-md-heading">${formatInlineMarkdown(escapeHtml(hMatch[2]))}</p>`);
    } else {
      out.push(`<p>${formatInlineMarkdown(escapeHtml(trimmed))}</p>`);
    }
  }
  closeList();
  return out.join('');
}

async function scrollToBottom() {
  await nextTick();
  if (scrollEl.value) {
    scrollEl.value.scrollTop = scrollEl.value.scrollHeight;
  }
}

function clearChat() {
  messages.value = [];
  currentSessionId.value = createSessionId();
  showHistory.value = false;
  lastTurnHadError.value = false;
  celebrating.value = false;
}

function sendPrompt(text: string) {
  draft.value = text;
  submitInput();
}

function chooseOption(prompt: ZirkyOptionsPrompt, opt: ZirkyOptionItem) {
  if (loading.value || prompt.chosen) return;
  prompt.chosen = opt.label;
  draft.value = opt.value;
  void submitInput();
}

function handleApprovalDecision(approval: ZirkyPendingApproval, approved: boolean) {
  if (loading.value) return;
  approval.status = approved ? 'approved' : 'denied';
  if (approved) {
    void submitWithText(
      `Approved: run ${approval.tool}.`,
      [{ tool: approval.tool, arguments: approval.arguments }],
      approval
    );
  } else {
    void submitWithText('I denied that action. Please suggest a safer alternative or ask how to proceed.');
  }
}

function dismissPendingApprovals() {
  for (const m of messages.value) {
    if (m.approval && (!m.approval.status || m.approval.status === 'pending')) {
      m.approval.status = 'superseded';
    }
  }
}

async function submitInput() {
  const text = draft.value.trim();
  if (!text || loading.value) return;
  dismissPendingApprovals();
  draft.value = '';
  await submitWithText(text);
}

async function submitWithText(
  text: string,
  approvedCalls?: ZirkyApprovedCall[],
  sourceApproval?: ZirkyPendingApproval
) {
  if (!text || loading.value) return;
  messages.value.push({ role: 'user', content: text });
  await scrollToBottom();

  loading.value = true;
  activePhase.value = 'thinking';
  lastTurnHadError.value = false;
  celebrating.value = false;
  if (celebrateTimer) {
    clearTimeout(celebrateTimer);
    celebrateTimer = null;
  }
  let turnErrored = false;
  let assistantIdx: number | null = null;
  const ensureAssistantMessage = () => {
    if (assistantIdx === null) {
      messages.value.push({ role: 'assistant', content: '', thinking: '', toolEvents: [] });
      assistantIdx = messages.value.length - 1;
    }
    return messages.value[assistantIdx];
  };

  try {
    const history = messages.value.map((m) => ({ role: m.role, content: m.content }));
    const res = await props.onSend(history, {
      approvedCalls,
      onToken: (chunk: string) => {
        if (!chunk) return;
        activePhase.value = 'output';
        const target = ensureAssistantMessage();
        target.content += chunk;
        void scrollToBottom();
      },
      onThinking: (chunk: string) => {
        if (!chunk) return;
        activePhase.value = 'thinking';
        const target = ensureAssistantMessage();
        target.thinking = (target.thinking || '') + chunk;
        void scrollToBottom();
      },
      onPhase: (phase) => {
        activePhase.value = phase;
      },
      onToolEvent: (ev: ZirkyWidgetToolEvent) => {
        activePhase.value = 'tools';
        const target = ensureAssistantMessage();
        target.toolEvents = [...(target.toolEvents || []), ev];
        void scrollToBottom();
      },
      onOptions: (prompt) => {
        const target = ensureAssistantMessage();
        target.options = prompt;
        void scrollToBottom();
      },
      onApproval: (approval) => {
        const target = ensureAssistantMessage();
        target.approval = { ...approval, status: 'pending' };
        void scrollToBottom();
      },
    });
    if (assistantIdx !== null) {
      const target = messages.value[assistantIdx];
      if (!target.content.trim() && !target.options && !target.approval) {
        target.content = res.reply || 'Done.';
      }
      if (res.toolEvents?.length && !target.toolEvents?.length) {
        target.toolEvents = res.toolEvents;
      }
      if (res.pendingOptions && !target.options) {
        target.options = res.pendingOptions;
      }
      if (res.pendingApproval && !target.approval) {
        target.approval = { ...res.pendingApproval, status: 'pending' };
      }
    } else {
      messages.value.push({
        role: 'assistant',
        content: res.reply || (res.pendingOptions || res.pendingApproval ? '' : 'Done.'),
        toolEvents: res.toolEvents,
        options: res.pendingOptions,
        approval: res.pendingApproval ? { ...res.pendingApproval, status: 'pending' } : undefined,
      });
    }
    const finalMsg = assistantIdx !== null ? messages.value[assistantIdx] : messages.value[messages.value.length - 1];
    const hasFailedTool = Boolean(finalMsg?.toolEvents?.some((ev) => !ev.success));
    if (hasFailedTool || (finalMsg?.content || '').trim().startsWith('Error:')) {
      turnErrored = true;
    }
  } catch (e) {
    turnErrored = true;
    if (sourceApproval && sourceApproval.status === 'approved') {
      sourceApproval.status = 'pending';
    }
    if (assistantIdx !== null && !messages.value[assistantIdx].content.trim()) {
      messages.value[assistantIdx].content = `Error: ${e instanceof Error ? e.message : String(e)}`;
    } else {
      messages.value.push({
        role: 'assistant',
        content: `Error: ${e instanceof Error ? e.message : String(e)}`,
      });
    }
  } finally {
    loading.value = false;
    activePhase.value = 'thinking';
    lastTurnHadError.value = turnErrored;
    if (!turnErrored) {
      triggerCelebration();
    }
    await persistCurrentSession();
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
  if (celebrateTimer) clearTimeout(celebrateTimer);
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
  bottom: 20px;
  z-index: 60;
  width: min(410px, calc(100vw - 24px));
  height: min(560px, calc(100vh - 40px));
  display: flex;
  flex-direction: column;
  border-radius: 18px;
  background: rgba(8, 12, 19, 0.94);
  backdrop-filter: blur(18px);
  border: 1px solid rgba(71, 210, 201, 0.35);
  box-shadow: 0 22px 60px rgba(0, 0, 0, 0.65);
  overflow: hidden;
  transform-origin: bottom right;
}

.zirky-stage-avatar {
  position: absolute;
  top: 11px;
  left: 14px;
  z-index: 10;
  transform: translateX(0);
  pointer-events: none;
  transition:
    top 440ms cubic-bezier(0.22, 1, 0.36, 1),
    left 440ms cubic-bezier(0.22, 1, 0.36, 1),
    transform 440ms cubic-bezier(0.22, 1, 0.36, 1);
}

.zirky-stage-avatar.is-hero {
  top: 76px;
  left: 50%;
  transform: translateX(-50%);
}

.zirky-stage-avatar :deep(.zirky-avatar-wrap) {
  transition:
    width 440ms cubic-bezier(0.22, 1, 0.36, 1),
    height 440ms cubic-bezier(0.22, 1, 0.36, 1);
}

.zirky-chat-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 60px;
  padding: 12px 14px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  background: rgba(255, 255, 255, 0.02);
}

.zirky-chat-brand {
  display: flex;
  align-items: center;
  gap: 10px;
  padding-left: 0;
  transition: padding-left 380ms cubic-bezier(0.22, 1, 0.36, 1);
}

.zirky-chat-brand.has-corner-avatar {
  padding-left: 48px;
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

.zirky-empty-state.is-hero-padded {
  padding-top: 108px;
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

.zirky-md-body {
  white-space: normal;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.zirky-md-body :deep(p) {
  margin: 0;
}

.zirky-md-body :deep(.zirky-md-heading) {
  font-weight: 700;
  color: #f8fafc;
}

.zirky-md-body :deep(strong) {
  color: #f8fafc;
  font-weight: 700;
}

.zirky-md-body :deep(.zirky-list) {
  margin: 0;
  padding-left: 1.15rem;
  list-style: disc;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.zirky-md-body :deep(.zirky-list.is-ordered) {
  list-style: decimal;
}

.zirky-md-body :deep(.zirky-inline-code) {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 0.75rem;
  padding: 1px 5px;
  border-radius: 5px;
  background: rgba(255, 255, 255, 0.1);
  color: var(--color-accent-bright, #6ef3eb);
}

.zirky-md-body :deep(.zirky-code-block) {
  margin: 2px 0;
  padding: 8px 10px;
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.45);
  border: 1px solid rgba(255, 255, 255, 0.1);
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 0.74rem;
  overflow-x: auto;
  white-space: pre;
}

.zirky-msg-bubble.is-thinking {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  color: var(--color-accent-bright, #6ef3eb);
  font-style: normal;
  font-weight: 600;
}

.zirky-throbber {
  display: inline-flex;
  align-items: center;
  gap: 3px;
}

.zirky-throbber-dot {
  width: 5px;
  height: 5px;
  border-radius: 999px;
  background: var(--color-accent-bright, #6ef3eb);
  animation: zirkyThrob 1.1s ease-in-out infinite;
}

.zirky-throbber-dot:nth-child(2) {
  animation-delay: 0.16s;
}

.zirky-throbber-dot:nth-child(3) {
  animation-delay: 0.32s;
}

@keyframes zirkyThrob {
  0%, 80%, 100% {
    opacity: 0.3;
    transform: scale(0.75);
  }
  40% {
    opacity: 1;
    transform: scale(1.15);
  }
}

.zirky-output-label {
  font-size: 0.64rem;
  font-weight: 700;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: #94a3b8;
  margin-left: 2px;
}

.zirky-thinking-box {
  border-radius: 10px;
  border: 1px solid rgba(110, 243, 235, 0.2);
  background: rgba(15, 23, 34, 0.65);
  padding: 6px 10px;
  font-size: 0.74rem;
  color: #94a3b8;
}

.zirky-thinking-summary {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  cursor: pointer;
  font-weight: 700;
  font-size: 0.7rem;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: var(--color-accent-bright, #6ef3eb);
  user-select: none;
}

.zirky-thinking-len {
  font-family: ui-monospace, monospace;
  font-weight: 500;
  color: #64748b;
  text-transform: none;
  letter-spacing: 0;
}

.zirky-thinking-content {
  margin-top: 6px;
  padding-top: 6px;
  border-top: 1px solid rgba(255, 255, 255, 0.08);
  white-space: pre-wrap;
  word-break: break-word;
  max-height: 150px;
  overflow-y: auto;
  line-height: 1.4;
}

.zirky-options-card,
.zirky-approval-card {
  border-radius: 12px;
  border: 1px solid rgba(110, 243, 235, 0.25);
  background: rgba(11, 18, 28, 0.85);
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.zirky-options-q {
  font-size: 0.78rem;
  font-weight: 600;
  color: #f8fafc;
}

.zirky-options-grid {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.zirky-option-btn {
  text-align: left;
  padding: 7px 10px;
  border-radius: 9px;
  border: 1px solid rgba(255, 255, 255, 0.14);
  background: rgba(255, 255, 255, 0.05);
  color: #e2e8f0;
  font-size: 0.76rem;
  font-weight: 600;
  cursor: pointer;
  transition: border-color 0.15s ease, background 0.15s ease;
}

.zirky-option-btn:hover:not(:disabled),
.zirky-option-btn.is-chosen {
  border-color: var(--color-accent, #47d2c9);
  background: rgba(71, 210, 201, 0.18);
  color: #ffffff;
}

.zirky-option-btn:disabled {
  opacity: 0.6;
  cursor: default;
}

.zirky-approval-card {
  border-color: rgba(245, 158, 11, 0.4);
  background: rgba(24, 18, 10, 0.75);
}

.zirky-approval-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.zirky-approval-badge {
  font-size: 0.66rem;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: #fbbf24;
}

.zirky-approval-summary {
  font-size: 0.78rem;
  color: #f8fafc;
  line-height: 1.4;
}

.zirky-approval-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.zirky-approve-btn {
  padding: 6px 12px;
  border-radius: 8px;
  border: 1px solid rgba(16, 185, 129, 0.6);
  background: rgba(16, 185, 129, 0.22);
  color: #6ee7b7;
  font-size: 0.75rem;
  font-weight: 700;
  cursor: pointer;
}

.zirky-approve-btn:hover:not(:disabled) {
  background: rgba(16, 185, 129, 0.35);
}

.zirky-deny-btn {
  padding: 6px 12px;
  border-radius: 8px;
  border: 1px solid rgba(255, 255, 255, 0.15);
  background: rgba(255, 255, 255, 0.05);
  color: #cbd5e1;
  font-size: 0.75rem;
  font-weight: 600;
  cursor: pointer;
}

.zirky-approval-resolved {
  font-size: 0.72rem;
  font-weight: 700;
}

.zirky-approval-resolved.is-ok {
  color: #6ee7b7;
}

.zirky-approval-resolved.is-denied {
  color: #fda4af;
}

.zirky-icon-btn.is-active {
  border-color: var(--color-accent, #47d2c9);
  color: var(--color-accent-bright, #6ef3eb);
  background: rgba(71, 210, 201, 0.14);
}

.zirky-history-panel {
  position: absolute;
  inset: 64px 0 0 0;
  z-index: 10;
  background: rgba(8, 12, 19, 0.98);
  backdrop-filter: blur(18px);
  display: flex;
  flex-direction: column;
  padding: 12px;
  gap: 10px;
}

.zirky-history-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 0.78rem;
  font-weight: 700;
  color: #f8fafc;
  padding-bottom: 6px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.zirky-history-empty {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  text-align: center;
  padding: 24px;
  font-size: 0.78rem;
  color: #94a3b8;
}

.zirky-history-list {
  flex: 1;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.zirky-history-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 9px 11px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  background: rgba(255, 255, 255, 0.03);
  cursor: pointer;
  transition: background 0.15s ease, border-color 0.15s ease;
}

.zirky-history-item:hover,
.zirky-history-item.is-current {
  background: rgba(71, 210, 201, 0.12);
  border-color: rgba(71, 210, 201, 0.35);
}

.zirky-history-meta {
  min-width: 0;
  flex: 1;
}

.zirky-history-title {
  font-size: 0.78rem;
  font-weight: 600;
  color: #f8fafc;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.zirky-history-sub {
  font-size: 0.68rem;
  color: #94a3b8;
  margin-top: 2px;
}

.zirky-history-del {
  background: transparent;
  border: none;
  color: #94a3b8;
  font-size: 0.75rem;
  cursor: pointer;
  padding: 4px 6px;
  border-radius: 6px;
}

.zirky-history-del:hover {
  color: #fda4af;
  background: rgba(244, 63, 94, 0.16);
}

.zirky-chat-input-bar {
  display: flex;
  align-items: flex-end;
  gap: 8px;
  padding: 10px 12px;
  border-top: 1px solid rgba(255, 255, 255, 0.08);
  background: rgba(5, 8, 13, 0.9);
}

.zirky-chat-input {
  flex: 1;
  resize: none;
  min-height: 52px;
  max-height: 120px;
  padding: 9px 11px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: rgba(15, 23, 34, 0.85);
  color: #f8fafc;
  font-size: 0.82rem;
  line-height: 1.4;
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

.zirky-fab-enter-active,
.zirky-fab-leave-active {
  transition: opacity 0.16s ease, transform 0.2s cubic-bezier(0.22, 1, 0.36, 1);
}

.zirky-fab-enter-from,
.zirky-fab-leave-to {
  opacity: 0;
  transform: scale(0.75);
}

.zirky-panel-enter-active,
.zirky-panel-leave-active {
  transition: opacity 0.2s ease, transform 0.24s cubic-bezier(0.22, 1, 0.36, 1);
}

.zirky-panel-enter-from,
.zirky-panel-leave-to {
  opacity: 0;
  transform: translate(12px, 12px) scale(0.28);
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

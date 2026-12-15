<script setup lang="ts">
import { ref } from 'vue';
import { ZButton, ZCard, ZInput } from '@zircon/ui';
import { useApi } from '../composables/useApi';

const emit = defineEmits<{
  (e: 'logged-in'): void;
}>();

const { login } = useApi();

const username = ref('admin');
const password = ref('');
const totpCode = ref('');
const showTotp = ref(false);
const loading = ref(false);
const error = ref('');

const isHttpInsecure =
  typeof window !== 'undefined' &&
  window.location.protocol === 'http:' &&
  !['localhost', '127.0.0.1', '::1', '[::1]'].includes(window.location.hostname);

async function handleSubmit() {
  error.value = '';
  loading.value = true;
  try {
    await login(username.value.trim(), password.value, totpCode.value.trim());
    emit('logged-in');
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    if (msg.toLowerCase().includes('2fa') || msg.toLowerCase().includes('totp')) {
      showTotp.value = true;
    }
    error.value = msg || 'Invalid credentials';
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div class="relative z-10 min-h-full w-full flex items-center justify-center p-4 sm:p-6">
    <ZCard class="w-full max-w-md p-6 sm:p-8 flex flex-col gap-6">
      <div class="flex flex-col items-center text-center gap-3">
        <img
          src="/zircon-title.svg"
          alt="Zircon"
          class="h-10 w-auto select-none drop-shadow-[0_0_14px_var(--color-accent-glow)]"
          draggable="false"
        />
        <div>
          <p class="text-[10px] tracking-[0.26em] uppercase font-bold text-slate-400">
            Server Manager
          </p>
          <h1 class="text-xl font-extrabold text-white mt-1">Sign in to Admin Console</h1>
        </div>
      </div>

      <div
        v-if="isHttpInsecure"
        class="rounded-xl border border-amber-500/35 bg-amber-500/10 px-3.5 py-2.5 text-xs text-amber-200 leading-relaxed"
      >
        <strong class="font-bold">Unencrypted HTTP connection:</strong> Consider accessing this panel over HTTPS or localhost.
      </div>

      <form class="flex flex-col gap-4" @submit.prevent="handleSubmit">
        <div class="flex flex-col gap-1.5">
          <label class="text-xs font-semibold text-slate-300" for="login-username">Username</label>
          <ZInput
            id="login-username"
            v-model="username"
            autocomplete="username"
            placeholder="admin"
            required
          />
        </div>

        <div class="flex flex-col gap-1.5">
          <label class="text-xs font-semibold text-slate-300" for="login-password">Password</label>
          <ZInput
            id="login-password"
            v-model="password"
            type="password"
            autocomplete="current-password"
            placeholder="••••••••••••"
            required
          />
        </div>

        <div v-if="showTotp" class="flex flex-col gap-1.5">
          <label class="text-xs font-semibold text-slate-300" for="login-totp">2FA Code</label>
          <ZInput
            id="login-totp"
            v-model="totpCode"
            inputmode="numeric"
            autocomplete="one-time-code"
            placeholder="6-digit authenticator code"
          />
        </div>

        <button
          v-else
          type="button"
          class="self-start text-xs text-slate-400 hover:text-[var(--color-accent)] transition-colors"
          @click="showTotp = true"
        >
          Have 2FA enabled? Enter TOTP code
        </button>

        <div
          v-if="error"
          class="rounded-xl border border-rose-500/40 bg-rose-500/15 px-3.5 py-2.5 text-xs text-rose-200"
        >
          {{ error }}
        </div>

        <ZButton
          type="submit"
          variant="primary"
          size="lg"
          :loading="loading"
          class="w-full z-btn-accent mt-1"
        >
          Sign In
        </ZButton>
      </form>
    </ZCard>
  </div>
</template>

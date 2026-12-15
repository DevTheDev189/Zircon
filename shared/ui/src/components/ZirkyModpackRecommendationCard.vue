<template>
  <div class="zirky-pack-card">
    <div class="zirky-pack-header">
      <div class="zirky-pack-title-group">
        <ZirkyAvatar state="idle" :size="40" />
        <div>
          <div class="zirky-pack-kicker">Zirky Modpack Architect</div>
          <h4 class="zirky-pack-title">{{ plan.packName }}</h4>
        </div>
      </div>
      <button
        v-if="showInstall"
        type="button"
        class="zirky-pack-install-btn"
        :disabled="installing"
        @click="$emit('install', plan)"
      >
        {{ installing ? 'Installing...' : 'Install Recommended Mods' }}
      </button>
    </div>

    <p class="zirky-pack-summary">{{ plan.themeSummary }}</p>

    <div class="zirky-pack-mods">
      <div v-for="mod in plan.recommendedMods" :key="mod.slugOrId + mod.title" class="zirky-pack-mod-row">
        <div class="zirky-pack-mod-top">
          <strong class="zirky-pack-mod-name">{{ mod.title }}</strong>
          <span class="zirky-pack-role">{{ mod.role }}</span>
        </div>
        <p class="zirky-pack-mod-reason">{{ mod.reason }}</p>
      </div>
    </div>

    <div v-if="plan.shaderSuggestion" class="zirky-pack-meta">
      Shader recommendation: <strong>{{ plan.shaderSuggestion }}</strong>
    </div>

    <ul v-if="plan.caveats?.length" class="zirky-pack-caveats">
      <li v-for="(note, idx) in plan.caveats" :key="idx">{{ note }}</li>
    </ul>
  </div>
</template>

<script setup lang="ts">
import ZirkyAvatar from './ZirkyAvatar.vue';

export interface ZirkyRecommendedMod {
  title: string;
  slugOrId: string;
  role: string;
  reason: string;
}

export interface ZirkyModpackPlan {
  packName: string;
  themeSummary: string;
  recommendedMods: ZirkyRecommendedMod[];
  shaderSuggestion?: string | null;
  caveats?: string[];
}

withDefaults(
  defineProps<{
    plan: ZirkyModpackPlan;
    showInstall?: boolean;
    installing?: boolean;
  }>(),
  {
    showInstall: true,
    installing: false,
  }
);

defineEmits<{
  install: [plan: ZirkyModpackPlan];
}>();
</script>

<style scoped>
.zirky-pack-card {
  display: flex;
  flex-direction: column;
  gap: 0.9rem;
  padding: 1.1rem;
  border-radius: var(--radius-card, 14px);
  background: var(--color-card, rgba(16, 20, 28, 0.86));
  border: 1px solid rgba(255, 255, 255, 0.1);
}

.zirky-pack-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8rem;
  flex-wrap: wrap;
}

.zirky-pack-title-group {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.zirky-pack-kicker {
  font-size: 0.68rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--color-accent-bright, #6ef3eb);
}

.zirky-pack-title {
  margin: 0.1rem 0 0;
  font-size: 1.05rem;
  color: #f8fafc;
}

.zirky-pack-install-btn {
  padding: 0.5rem 0.95rem;
  border-radius: 9px;
  border: 1px solid var(--color-accent, #47d2c9);
  background: rgba(71, 210, 201, 0.16);
  color: #f8fafc;
  font-size: 0.82rem;
  font-weight: 600;
  cursor: pointer;
}

.zirky-pack-summary {
  margin: 0;
  font-size: 0.88rem;
  color: rgba(226, 232, 240, 0.84);
}

.zirky-pack-mods {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 0.65rem;
}

.zirky-pack-mod-row {
  padding: 0.65rem 0.75rem;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.03);
  border: 1px solid rgba(255, 255, 255, 0.06);
}

.zirky-pack-mod-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.45rem;
}

.zirky-pack-mod-name {
  font-size: 0.86rem;
  color: #f8fafc;
}

.zirky-pack-role {
  font-size: 0.68rem;
  padding: 0.12rem 0.42rem;
  border-radius: 6px;
  background: rgba(71, 210, 201, 0.14);
  color: var(--color-accent-bright, #6ef3eb);
}

.zirky-pack-mod-reason {
  margin: 0.3rem 0 0;
  font-size: 0.78rem;
  color: rgba(203, 213, 225, 0.78);
}

.zirky-pack-meta {
  font-size: 0.82rem;
  color: rgba(226, 232, 240, 0.85);
}

.zirky-pack-caveats {
  margin: 0;
  padding-left: 1.15rem;
  font-size: 0.78rem;
  color: rgba(253, 224, 71, 0.85);
}
</style>

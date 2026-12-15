import { createApp } from 'vue';
import App from './App.vue';
import '@zircon/ui/styles/tokens.css';
import '@zircon/ui/styles/glass.css';
import '@zircon/ui/styles/obsidian.css';
import './style.css';
import { useTheme } from '@zircon/ui';
import { initI18n } from './composables/useI18n';

const { themeConfig } = useTheme();
// Mirror launcher's dark-only Cyber-Obsidian convention with 'orbs' ambient default
if (!localStorage.getItem('zircon-ui-theme-v1')) {
  themeConfig.value.backgroundEngine = 'orbs';
}
// Ensure dark mode is enforced
document.documentElement.classList.add('dark');
document.documentElement.classList.remove('theme-light');
if (themeConfig.value.surfaceId !== 'deep-void' && themeConfig.value.surfaceId !== 'oled-black' && themeConfig.value.surfaceId !== 'carbon-slate') {
  themeConfig.value.surfaceId = 'deep-void';
}

void initI18n();

createApp(App).mount('#app');

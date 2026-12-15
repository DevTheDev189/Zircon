import { createApp } from 'vue';
import './styles/tailwind.css';
import './styles/tokens.css';
import './styles/glass.css';
import PlaygroundView from './playground/PlaygroundView.vue';

createApp(PlaygroundView).mount('#app');

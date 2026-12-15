<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import ZBadge from './ZBadge.vue';
import ZWell from './ZWell.vue';

export interface RichModImage {
  url: string;
  thumbnailUrl?: string | null;
  title?: string | null;
  description?: string | null;
  featured?: boolean;
}

export interface RichModDependency {
  projectId?: string | null;
  title?: string | null;
  dependencyType: string;
}

export interface RichModDetails {
  id: string;
  slug: string;
  origin: string;
  title: string;
  summary: string;
  body: string;
  bodyFormat: 'markdown' | 'html' | string;
  iconUrl: string;
  author: string;
  downloads: number;
  followers?: number | null;
  clientSide?: string | null;
  serverSide?: string | null;
  categories: string[];
  loaders: string[];
  gameVersions: string[];
  license?: string | null;
  updatedAt?: string | null;
  projectUrl?: string | null;
  sourceUrl?: string | null;
  wikiUrl?: string | null;
  issuesUrl?: string | null;
  discordUrl?: string | null;
  gallery: RichModImage[];
  dependencies: RichModDependency[];
}

const props = withDefaults(
  defineProps<{
    details: RichModDetails | null;
    loading?: boolean;
    error?: string;
  }>(),
  {
    loading: false,
    error: '',
  }
);

const activeSection = ref<'overview' | 'gallery' | 'dependencies'>('overview');
const activeImgIdx = ref(0);
const showAllVersions = ref(false);

watch(
  () => props.details?.id,
  () => {
    activeSection.value = 'overview';
    activeImgIdx.value = 0;
    showAllVersions.value = false;
  }
);

const activeImage = computed(() => {
  const g = props.details?.gallery || [];
  if (!g.length) return null;
  return g[Math.min(activeImgIdx.value, g.length - 1)];
});

const visibleVersions = computed(() => {
  const list = props.details?.gameVersions || [];
  if (showAllVersions.value || list.length <= 14) return list;
  return list.slice(0, 14);
});

function prevImage() {
  const len = props.details?.gallery?.length || 0;
  if (!len) return;
  activeImgIdx.value = (activeImgIdx.value - 1 + len) % len;
}

function nextImage() {
  const len = props.details?.gallery?.length || 0;
  if (!len) return;
  activeImgIdx.value = (activeImgIdx.value + 1) % len;
}

function formatNumber(n?: number | null): string {
  if (n == null || isNaN(n)) return '0';
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}K`;
  return String(n);
}

function formatDate(iso?: string | null): string {
  if (!iso) return '—';
  const d = new Date(iso);
  return isNaN(d.getTime()) ? '—' : d.toLocaleDateString();
}

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function sanitizeUrl(url: string): string {
  const trimmed = url.trim();
  if (/^(https?:\/\/|mailto:)/i.test(trimmed)) return escapeHtml(trimmed);
  return '#';
}

function sanitizeHtml(html: string): string {
  const doc = new DOMParser().parseFromString(html, 'text/html');
  doc.querySelectorAll('script, style, iframe, object, embed, form, input').forEach((el) => el.remove());
  doc.querySelectorAll('*').forEach((el) => {
    for (const attr of Array.from(el.attributes)) {
      const name = attr.name.toLowerCase();
      if (name.startsWith('on')) {
        el.removeAttribute(attr.name);
      } else if ((name === 'href' || name === 'src') && !/^(https?:\/\/|data:image\/)/i.test(attr.value.trim())) {
        el.removeAttribute(attr.name);
      }
    }
    if (el.tagName === 'A') {
      el.setAttribute('target', '_blank');
      el.setAttribute('rel', 'noopener noreferrer');
    }
  });
  return doc.body.innerHTML;
}

function renderMarkdown(md: string): string {
  // Preserve fenced code blocks and inline code (escaped so code examples render literally)
  const codeBlocks: string[] = [];
  let text = md.replace(/```[\w-]*\n?([\s\S]*?)```/g, (_m, code) => {
    const idx = codeBlocks.length;
    codeBlocks.push(
      `<pre class="my-4 p-4 rounded-xl bg-black/55 border border-white/10 overflow-x-auto font-mono text-xs text-slate-200 leading-relaxed"><code>${escapeHtml(code.trimEnd())}</code></pre>`
    );
    return `\u0000CODEBLOCK_${idx}\u0000`;
  });

  text = text.replace(/`([^`\n]+)`/g, (_m, code) => {
    const idx = codeBlocks.length;
    codeBlocks.push(
      `<code class="px-1.5 py-0.5 rounded bg-black/45 text-[var(--color-accent-bright)] font-mono text-xs">${escapeHtml(code)}</code>`
    );
    return `\u0000CODEBLOCK_${idx}\u0000`;
  });

  // Convert Markdown syntax while preserving embedded HTML tags (<img>, <p>, <details>, etc.)
  text = text
    .replace(/^---+$|^\*\*\*+$/gm, '<hr class="my-5 border-white/10" />')
    .replace(/^> (.*)$/gm, '<blockquote class="my-3 pl-4 py-1 border-l-2 border-[var(--color-accent)] text-slate-300/90 italic">$1</blockquote>')
    .replace(/^#### (.*)$/gm, '<h5 class="text-sm font-bold text-white mt-5 mb-1.5">$1</h5>')
    .replace(/^### (.*)$/gm, '<h4 class="text-base font-bold text-white mt-6 mb-2">$1</h4>')
    .replace(/^## (.*)$/gm, '<h3 class="text-lg font-extrabold text-white mt-7 mb-2.5 pb-1.5 border-b border-white/10">$1</h3>')
    .replace(/^# (.*)$/gm, '<h2 class="text-xl font-extrabold text-white mt-7 mb-3 pb-2 border-b border-white/10">$1</h2>')
    .replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
    .replace(/__(.+?)__/g, '<strong>$1</strong>')
    .replace(/\*([^*\n]+)\*/g, '<em>$1</em>')
    .replace(/!\[([^\]]*)\]\(([^)]+)\)/g, (_m, alt, url) => {
      const safe = sanitizeUrl(url);
      return safe === '#'
        ? ''
        : `<img src="${safe}" alt="${escapeHtml(alt)}" loading="lazy" />`;
    })
    .replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_m, label, url) => {
      const safe = sanitizeUrl(url);
      return `<a href="${safe}">${label}</a>`;
    })
    .replace(/^\s*[-*] (.*)$/gm, '<li class="ml-5 list-disc my-1">$1</li>')
    .replace(/^\s*\d+\. (.*)$/gm, '<li class="ml-5 list-decimal my-1">$1</li>')
    .replace(/\n{2,}/g, '<br /><br />')
    .replace(/\n/g, '<br />');

  text = text.replace(/\u0000CODEBLOCK_(\d+)\u0000/g, (_m, i) => codeBlocks[Number(i)] || '');
  // Pass everything through DOMParser sanitizer: allows native HTML (<img>, <details>, <p>, etc.) while stripping all inline JS
  return sanitizeHtml(text);
}

const renderedBody = computed(() => {
  const body = props.details?.body || props.details?.summary || '';
  if (!body.trim()) return '';
  if (props.details?.bodyFormat === 'html') {
    return sanitizeHtml(body);
  }
  return renderMarkdown(body);
});
</script>

<template>
  <div class="w-full">
    <!-- Loading Skeleton -->
    <div v-if="loading" class="grid grid-cols-1 lg:grid-cols-12 gap-6 animate-pulse">
      <div class="lg:col-span-8 flex flex-col gap-4">
        <div class="h-64 rounded-2xl bg-white/5" />
        <div class="h-5 w-1/2 rounded bg-white/10" />
        <div class="h-4 w-full rounded bg-white/5" />
        <div class="h-4 w-5/6 rounded bg-white/5" />
      </div>
      <div class="lg:col-span-4 h-72 rounded-2xl bg-white/5" />
    </div>

    <!-- Error State -->
    <div v-else-if="error" class="z-well p-5 text-sm text-rose-300">
      {{ error }}
    </div>

    <!-- Website-Style 2-Column Mod Page -->
    <div v-else-if="details" class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
      <!-- MAIN CONTENT COLUMN (8 cols) -->
      <div class="lg:col-span-8 flex flex-col gap-5 min-w-0">
        <!-- Section Switcher (keeps page clean & scannable) -->
        <div class="z-segmented-track inline-flex p-1 rounded-xl self-start">
          <button
            type="button"
            class="px-4 py-1.5 rounded-lg text-xs font-bold transition-all"
            :class="activeSection === 'overview' ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
            @click="activeSection = 'overview'"
          >
            Description
          </button>
          <button
            v-if="details.gallery.length"
            type="button"
            class="px-4 py-1.5 rounded-lg text-xs font-bold transition-all"
            :class="activeSection === 'gallery' ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
            @click="activeSection = 'gallery'"
          >
            Gallery ({{ details.gallery.length }})
          </button>
          <button
            v-if="details.dependencies.length"
            type="button"
            class="px-4 py-1.5 rounded-lg text-xs font-bold transition-all"
            :class="activeSection === 'dependencies' ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
            @click="activeSection = 'dependencies'"
          >
            Dependencies ({{ details.dependencies.length }})
          </button>
        </div>

        <!-- OVERVIEW TAB (Featured Screenshot + Comfortable Reading Documentation) -->
        <template v-if="activeSection === 'overview'">
          <div
            v-if="details.gallery.length && activeImage"
            class="relative w-full max-h-80 rounded-2xl overflow-hidden bg-black/50 border border-white/10 flex items-center justify-center p-2"
          >
            <img
              :src="activeImage.url"
              :alt="activeImage.title || details.title"
              class="z-crisp-img max-h-76 max-w-full w-auto h-auto object-contain rounded-lg"
            />
            <button
              v-if="details.gallery.length > 1"
              type="button"
              class="absolute left-3 top-1/2 -translate-y-1/2 w-9 h-9 rounded-full bg-black/65 hover:bg-black/85 text-white border border-white/15 flex items-center justify-center cursor-pointer"
              @click="prevImage"
            >
              ◀
            </button>
            <button
              v-if="details.gallery.length > 1"
              type="button"
              class="absolute right-3 top-1/2 -translate-y-1/2 w-9 h-9 rounded-full bg-black/65 hover:bg-black/85 text-white border border-white/15 flex items-center justify-center cursor-pointer"
              @click="nextImage"
            >
              ▶
            </button>
            <div class="absolute bottom-3 right-3 px-2.5 py-0.5 rounded-full text-xs font-mono font-bold bg-black/75 text-slate-200 border border-white/10">
              {{ activeImgIdx + 1 }} / {{ details.gallery.length }}
            </div>
          </div>

          <ZWell class="p-5 sm:p-7">
            <div
              v-if="renderedBody"
              class="z-mod-prose text-sm sm:text-[15px] text-slate-200 leading-7 space-y-2 [&_h1]:text-xl [&_h1]:font-extrabold [&_h1]:text-white [&_h1]:mt-6 [&_h1]:mb-3 [&_h2]:text-lg [&_h2]:font-extrabold [&_h2]:text-white [&_h2]:mt-6 [&_h2]:mb-2.5 [&_h3]:text-base [&_h3]:font-bold [&_h3]:text-white [&_h3]:mt-5 [&_h3]:mb-2 [&_p]:leading-7 [&_ul]:pl-5 [&_ul]:list-disc [&_ol]:pl-5 [&_ol]:list-decimal [&_img]:max-w-full [&_img]:w-auto [&_img]:h-auto [&_img]:rounded-xl [&_img]:my-3 [&_table]:w-full [&_table]:border-collapse [&_th]:text-left [&_th]:p-2 [&_th]:border-b [&_th]:border-white/15 [&_td]:p-2 [&_td]:border-b [&_td]:border-white/5 [&_a]:text-[var(--color-accent-bright)] [&_a]:underline"
              v-html="renderedBody"
            />
            <p v-else class="text-sm text-slate-400">No extended documentation provided.</p>
          </ZWell>
        </template>

        <!-- GALLERY TAB -->
        <template v-else-if="activeSection === 'gallery'">
          <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <ZWell
              v-for="(img, idx) in details.gallery"
              :key="img.url"
              class="p-2.5 flex flex-col gap-2 cursor-pointer hover:border-[var(--color-accent-border)] transition-colors"
              @click="activeImgIdx = idx; activeSection = 'overview'"
            >
              <img :src="img.thumbnailUrl || img.url" :alt="img.title || ''" class="w-full aspect-video object-cover rounded-xl bg-black/40" loading="lazy" />
              <div v-if="img.title || img.description" class="px-1">
                <div v-if="img.title" class="text-xs font-bold text-white">{{ img.title }}</div>
                <div v-if="img.description" class="text-xs text-slate-400 mt-0.5">{{ img.description }}</div>
              </div>
            </ZWell>
          </div>
        </template>

        <!-- DEPENDENCIES TAB -->
        <template v-else>
          <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <ZWell
              v-for="(dep, idx) in details.dependencies"
              :key="idx"
              class="p-4 flex items-center justify-between gap-3"
            >
              <div class="min-w-0">
                <div class="text-sm font-bold text-white truncate">{{ dep.title || dep.projectId || 'Dependency' }}</div>
                <div v-if="dep.projectId" class="text-xs font-mono text-slate-400 truncate">{{ dep.projectId }}</div>
              </div>
              <ZBadge
                :tone="dep.dependencyType === 'required' ? 'warning' : dep.dependencyType === 'incompatible' ? 'danger' : 'neutral'"
              >
                {{ dep.dependencyType }}
              </ZBadge>
            </ZWell>
          </div>
        </template>
      </div>

      <!-- RIGHT SIDEBAR METADATA COLUMN (4 cols) -->
      <div class="lg:col-span-4 flex flex-col gap-4 lg:sticky lg:top-0">
        <ZWell class="p-4 sm:p-5 flex flex-col gap-4">
          <div class="grid grid-cols-2 gap-3">
            <div>
              <div class="text-[11px] uppercase tracking-wider text-slate-400 font-semibold">Downloads</div>
              <div class="text-lg font-extrabold text-white tabular-nums">{{ formatNumber(details.downloads) }}</div>
            </div>
            <div v-if="details.followers != null">
              <div class="text-[11px] uppercase tracking-wider text-slate-400 font-semibold">Followers</div>
              <div class="text-lg font-extrabold text-white tabular-nums">{{ formatNumber(details.followers) }}</div>
            </div>
            <div>
              <div class="text-[11px] uppercase tracking-wider text-slate-400 font-semibold">Updated</div>
              <div class="text-sm font-bold text-slate-200 tabular-nums">{{ formatDate(details.updatedAt) }}</div>
            </div>
            <div v-if="details.license">
              <div class="text-[11px] uppercase tracking-wider text-slate-400 font-semibold">License</div>
              <div class="text-sm font-bold text-slate-200 truncate">{{ details.license }}</div>
            </div>
          </div>

          <div v-if="details.clientSide || details.serverSide" class="pt-3 border-t border-white/10 flex flex-wrap gap-2">
            <ZBadge v-if="details.clientSide" tone="neutral">Client: {{ details.clientSide }}</ZBadge>
            <ZBadge v-if="details.serverSide" tone="neutral">Server: {{ details.serverSide }}</ZBadge>
          </div>

          <div v-if="details.loaders.length || details.categories.length" class="pt-3 border-t border-white/10 flex flex-col gap-2">
            <div class="text-[11px] uppercase tracking-wider text-slate-400 font-semibold">Loaders & Categories</div>
            <div class="flex flex-wrap gap-1.5">
              <span
                v-for="l in details.loaders"
                :key="`l-${l}`"
                class="px-2 py-0.5 rounded-md text-[11px] font-bold uppercase bg-[var(--color-accent-focus)] text-[var(--color-accent-bright)] border border-[var(--color-accent-border)]"
              >
                {{ l }}
              </span>
              <span
                v-for="c in details.categories"
                :key="`c-${c}`"
                class="px-2 py-0.5 rounded-md text-[11px] font-semibold bg-white/5 text-slate-300 border border-white/10"
              >
                {{ c }}
              </span>
            </div>
          </div>

          <div v-if="details.gameVersions.length" class="pt-3 border-t border-white/10 flex flex-col gap-2">
            <div class="text-[11px] uppercase tracking-wider text-slate-400 font-semibold">Supported Versions</div>
            <div class="flex flex-wrap gap-1.5">
              <span
                v-for="v in visibleVersions"
                :key="v"
                class="px-2 py-0.5 rounded text-[11px] font-mono bg-black/35 text-slate-200 border border-white/10"
              >
                {{ v }}
              </span>
            </div>
            <button
              v-if="details.gameVersions.length > 14"
              type="button"
              class="self-start text-xs font-semibold text-[var(--color-accent)] hover:underline cursor-pointer"
              @click="showAllVersions = !showAllVersions"
            >
              {{ showAllVersions ? 'Show fewer versions' : `Show all ${details.gameVersions.length} versions` }}
            </button>
          </div>

          <div class="pt-3 border-t border-white/10 flex flex-col gap-2">
            <div class="text-[11px] uppercase tracking-wider text-slate-400 font-semibold">Links</div>
            <div class="flex flex-wrap gap-x-4 gap-y-2 text-xs">
              <a
                v-if="details.projectUrl"
                :href="details.projectUrl"
                target="_blank"
                rel="noopener noreferrer"
                class="text-[var(--color-accent-bright)] hover:underline font-semibold"
              >
                Project Page ↗
              </a>
              <a
                v-if="details.wikiUrl"
                :href="details.wikiUrl"
                target="_blank"
                rel="noopener noreferrer"
                class="text-slate-300 hover:text-white hover:underline"
              >
                Wiki ↗
              </a>
              <a
                v-if="details.sourceUrl"
                :href="details.sourceUrl"
                target="_blank"
                rel="noopener noreferrer"
                class="text-slate-300 hover:text-white hover:underline"
              >
                Source ↗
              </a>
              <a
                v-if="details.issuesUrl"
                :href="details.issuesUrl"
                target="_blank"
                rel="noopener noreferrer"
                class="text-slate-300 hover:text-white hover:underline"
              >
                Issues ↗
              </a>
              <a
                v-if="details.discordUrl"
                :href="details.discordUrl"
                target="_blank"
                rel="noopener noreferrer"
                class="text-slate-300 hover:text-white hover:underline"
              >
                Discord ↗
              </a>
            </div>
          </div>
        </ZWell>
      </div>
    </div>
  </div>
</template>

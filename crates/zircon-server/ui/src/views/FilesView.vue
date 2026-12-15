<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { ZBadge, ZButton, ZCard, ZInput, ZPaneTransition, ZWell } from '@zircon/ui';
import type { FileEntry, ServerInstance } from '../types';
import { formatBytes, formatDate } from '../composables/useFormatters';
import { getToken, useApi } from '../composables/useApi';
import { showAlert, showConfirm, showPrompt } from '../composables/useAlerts';

const props = defineProps<{
  instance: ServerInstance | null;
}>();

const { api } = useApi();

const files = ref<FileEntry[]>([]);
const currentPath = ref('');
const loading = ref(false);
const searchQuery = ref('');
const isDragging = ref(false);

// Editor drill-down state (ZPaneTransition)
const editorActive = ref(false);
const editingFile = ref<FileEntry | null>(null);
const editorContent = ref('');
const editorSaving = ref(false);

const breadcrumbs = computed(() => {
  const parts = currentPath.value ? currentPath.value.split('/').filter(Boolean) : [];
  const crumbs = [{ name: 'server', path: '' }];
  let acc = '';
  for (const part of parts) {
    acc = acc ? `${acc}/${part}` : part;
    crumbs.push({ name: part, path: acc });
  }
  return crumbs;
});

const filteredFiles = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  const list = q ? files.value.filter((f) => f.name.toLowerCase().includes(q)) : files.value;
  return [...list].sort((a, b) => {
    if (a.isDir !== b.isDir) return a.isDir ? -1 : 1;
    return a.name.localeCompare(b.name);
  });
});

function fileKind(entry: FileEntry): 'dir' | 'jar' | 'config' | 'file' {
  if (entry.isDir) return 'dir';
  const lower = entry.name.toLowerCase();
  if (lower.endsWith('.jar') || lower.endsWith('.zip') || lower.endsWith('.mrpack')) return 'jar';
  if (
    lower.endsWith('.properties') ||
    lower.endsWith('.json') ||
    lower.endsWith('.toml') ||
    lower.endsWith('.yml') ||
    lower.endsWith('.yaml') ||
    lower.endsWith('.cfg') ||
    lower.endsWith('.txt')
  ) {
    return 'config';
  }
  return 'file';
}

function isSynced(entry: FileEntry): boolean {
  return Boolean(entry.isSyncedConfig || entry.is_synced_config || entry.synced);
}

async function loadFiles(path = currentPath.value) {
  if (!props.instance) return;
  loading.value = true;
  currentPath.value = path;
  try {
    const query = path ? `?path=${encodeURIComponent(path)}` : '';
    const data = await api<{ files?: FileEntry[] }>(`/api/instances/${props.instance.id}/files${query}`);
    files.value = data.files || [];
  } catch (e) {
    files.value = [];
    await showAlert(`Failed to list files: ${e instanceof Error ? e.message : e}`);
  } finally {
    loading.value = false;
  }
}

async function openEntry(entry: FileEntry) {
  if (entry.isDir) {
    await loadFiles(entry.path);
    return;
  }
  if (!props.instance) return;
  if (fileKind(entry) === 'jar') {
    await showAlert('Binary .jar / archive files cannot be opened in the text editor.');
    return;
  }
  try {
    const data = await api<{ content?: string }>(
      `/api/instances/${props.instance.id}/files/content?path=${encodeURIComponent(entry.path)}`
    );
    editingFile.value = entry;
    editorContent.value = data.content ?? '';
    editorActive.value = true;
  } catch (e) {
    await showAlert(`Could not open file: ${e instanceof Error ? e.message : e}`);
  }
}

async function toggleBomSync(entry: FileEntry) {
  if (!props.instance || entry.isDir) return;
  try {
    const res = await api<{ synced: boolean }>(`/api/instances/${props.instance.id}/files/sync-toggle`, {
      method: 'POST',
      body: JSON.stringify({ path: entry.path }),
    });
    entry.isSyncedConfig = res.synced;
    entry.is_synced_config = res.synced;
    entry.synced = res.synced;
  } catch (e) {
    await showAlert(`Cannot toggle BOM sync: ${e instanceof Error ? e.message : e}`);
  }
}

async function downloadFile(entry: FileEntry) {
  if (!props.instance || entry.isDir) return;
  try {
    const res = await fetch(
      `/api/instances/${props.instance.id}/files/download?path=${encodeURIComponent(entry.path)}`,
      { headers: { Authorization: `Bearer ${getToken()}` } }
    );
    if (!res.ok) throw new Error(await res.text());
    const blob = await res.blob();
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = entry.name;
    a.click();
    URL.revokeObjectURL(url);
  } catch (e) {
    await showAlert(`Download failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function saveEditor() {
  if (!props.instance || !editingFile.value) return;
  editorSaving.value = true;
  try {
    await api(`/api/instances/${props.instance.id}/files/content`, {
      method: 'PUT',
      body: JSON.stringify({ path: editingFile.value.path, content: editorContent.value }),
    });
    await showAlert('File saved!');
    editorActive.value = false;
    await loadFiles();
  } catch (e) {
    await showAlert(`Save failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    editorSaving.value = false;
  }
}

async function createItem(isDir: boolean) {
  if (!props.instance) return;
  const name = await showPrompt(
    `Enter ${isDir ? 'folder' : 'file'} name:`,
    '',
    isDir ? 'New Folder' : 'New File',
    'Create'
  );
  if (!name?.trim()) return;
  const targetPath = currentPath.value ? `${currentPath.value}/${name.trim()}` : name.trim();
  try {
    await api(`/api/instances/${props.instance.id}/files/create`, {
      method: 'POST',
      body: JSON.stringify({ path: targetPath, isDir }),
    });
    await loadFiles();
  } catch (e) {
    await showAlert(`Create failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function deleteEntry(entry: FileEntry) {
  if (!props.instance) return;
  const ok = await showConfirm(`Delete "${entry.name}"?`, 'Delete Item', 'Delete');
  if (!ok) return;
  try {
    await api(`/api/instances/${props.instance.id}/files/delete`, {
      method: 'POST',
      body: JSON.stringify({ path: entry.path }),
    });
    await loadFiles();
  } catch (e) {
    await showAlert(`Delete failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function uploadFiles(fileList: FileList | null) {
  if (!props.instance || !fileList?.length) return;
  for (const file of Array.from(fileList)) {
    const form = new FormData();
    form.append('file', file);
    const query = currentPath.value ? `?path=${encodeURIComponent(currentPath.value)}` : '';
    try {
      const res = await fetch(`/api/instances/${props.instance.id}/files/upload${query}`, {
        method: 'POST',
        headers: { Authorization: `Bearer ${getToken()}` },
        body: form,
      });
      if (!res.ok) throw new Error(await res.text());
    } catch (e) {
      await showAlert(`Upload failed for ${file.name}: ${e instanceof Error ? e.message : e}`);
    }
  }
  await loadFiles();
}

watch(
  () => props.instance?.id,
  () => {
    editorActive.value = false;
    editingFile.value = null;
    currentPath.value = '';
    void loadFiles('');
  },
  { immediate: true }
);
</script>

<template>
  <div v-if="!instance" class="z-card p-8 text-center text-slate-400">
    Select a server instance to browse files.
  </div>

  <div v-else class="z-view-stage flex flex-col gap-4 h-full min-h-0">
    <ZPaneTransition :direction="editorActive ? 'forward' : 'back'">
      <!-- FILE EDITOR SLIDE -->
      <ZCard v-if="editorActive && editingFile" key="editor" class="p-4 sm:p-5 flex flex-col gap-4 h-full min-h-[420px]">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div class="flex items-center gap-2.5 min-w-0">
            <ZButton variant="ghost" size="sm" @click="editorActive = false">← Back</ZButton>
            <span class="text-sm font-bold text-white truncate font-mono">{{ editingFile.path }}</span>
          </div>
          <ZButton variant="primary" size="sm" :loading="editorSaving" class="z-btn-accent" @click="saveEditor">
            Save Changes
          </ZButton>
        </div>

        <textarea
          v-model="editorContent"
          class="z-textarea flex-1 min-h-[360px] w-full rounded-xl p-4 font-mono text-xs leading-relaxed resize-none"
          spellcheck="false"
        />
      </ZCard>

      <!-- FILE BROWSER -->
      <ZCard
        v-else
        key="browser"
        class="p-4 flex flex-col gap-3 flex-1 min-h-0 max-h-[calc(100vh-8.5rem)] overflow-hidden"
        :class="{ 'ring-2 ring-[var(--color-accent)]': isDragging }"
        @dragover.prevent="isDragging = true"
        @dragleave.prevent="isDragging = false"
        @drop.prevent="isDragging = false; uploadFiles($event.dataTransfer?.files || null)"
      >
        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2.5">
          <div class="flex items-center gap-1 flex-wrap text-xs font-mono">
            <button
              v-for="(crumb, idx) in breadcrumbs"
              :key="crumb.path"
              type="button"
              class="px-2 py-1 rounded-lg hover:bg-white/10 transition-colors"
              :class="idx === breadcrumbs.length - 1 ? 'text-[var(--color-accent)] font-bold' : 'text-slate-400'"
              @click="loadFiles(crumb.path)"
            >
              {{ crumb.name }}<span v-if="idx < breadcrumbs.length - 1" class="text-slate-600 ml-1">/</span>
            </button>
          </div>

          <div class="flex items-center gap-2 flex-wrap">
            <ZInput v-model="searchQuery" placeholder="Filter files…" class="w-44" />
            <ZButton variant="ghost" size="sm" @click="createItem(false)">+ New File</ZButton>
            <ZButton variant="ghost" size="sm" @click="createItem(true)">+ New Folder</ZButton>
            <label class="cursor-pointer">
              <input type="file" multiple class="hidden" @change="uploadFiles(($event.target as HTMLInputElement).files)" />
              <span class="inline-flex items-center px-3 py-1.5 rounded-lg text-xs font-bold bg-[var(--color-accent-focus)] text-[var(--color-accent-bright)] border border-[var(--color-accent-border)] hover:brightness-110">
                Upload
              </span>
            </label>
          </div>
        </div>

        <div v-if="loading" class="py-10 text-center text-sm text-slate-400">Loading directory…</div>
        <div v-else-if="!filteredFiles.length" class="py-10 text-center text-sm text-slate-400">
          Directory is empty. Drag & drop files here to upload.
        </div>

        <!-- Desktop Table (md and up) inside scroll box -->
        <div v-else class="hidden md:block flex-1 min-h-0 overflow-y-auto overflow-x-auto pr-1">
          <table class="w-full text-left border-collapse text-xs">
            <thead>
              <tr class="border-b border-white/10 text-slate-400 uppercase tracking-wider text-[11px]">
                <th class="py-2.5 px-3 font-semibold">Name</th>
                <th class="py-2.5 px-3 font-semibold">Size</th>
                <th class="py-2.5 px-3 font-semibold">Modified</th>
                <th class="py-2.5 px-3 font-semibold">BOM Sync</th>
                <th class="py-2.5 px-3 text-right font-semibold">Actions</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-white/5">
              <tr
                v-for="entry in filteredFiles"
                :key="entry.path"
                class="hover:bg-white/5 transition-colors cursor-pointer"
                @click="openEntry(entry)"
              >
                <td class="py-2 px-3 font-medium text-white flex items-center gap-2.5">
                  <span v-if="fileKind(entry) === 'dir'" class="text-[var(--color-accent)]">📁</span>
                  <span v-else-if="fileKind(entry) === 'jar'" class="text-amber-300">📦</span>
                  <span v-else-if="fileKind(entry) === 'config'" class="text-sky-300">⚙</span>
                  <span v-else class="text-slate-400">📄</span>
                  <span>{{ entry.name }}</span>
                  <ZBadge v-if="fileKind(entry) === 'jar'" tone="neutral">JAR</ZBadge>
                </td>
                <td class="py-2 px-3 text-slate-400 tabular-nums">
                  {{ entry.isDir ? '—' : formatBytes(entry.size) }}
                </td>
                <td class="py-2 px-3 text-slate-400 tabular-nums">
                  {{ formatDate(entry.modified) }}
                </td>
                <td class="py-2 px-3" @click.stop>
                  <button
                    v-if="!entry.isDir && fileKind(entry) !== 'jar'"
                    type="button"
                    class="px-2.5 py-1 rounded-lg text-[11px] font-semibold border transition-colors"
                    :class="
                      isSynced(entry)
                        ? 'border-[var(--color-accent-border)] bg-[var(--color-accent-focus)] text-[var(--color-accent-bright)]'
                        : 'border-white/10 bg-white/5 text-slate-400 hover:text-white'
                    "
                    @click="toggleBomSync(entry)"
                  >
                    {{ isSynced(entry) ? '✓ Synced to BOM' : '+ Sync to BOM' }}
                  </button>
                  <span v-else class="text-slate-600">—</span>
                </td>
                <td class="py-2 px-3 text-right space-x-2" @click.stop>
                  <button
                    v-if="!entry.isDir"
                    type="button"
                    class="text-slate-400 hover:text-white transition-colors"
                    @click="downloadFile(entry)"
                  >
                    Download
                  </button>
                  <button
                    type="button"
                    class="text-rose-400 hover:underline"
                    @click="deleteEntry(entry)"
                  >
                    Delete
                  </button>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <!-- Mobile Card List (< md) inside scroll box -->
        <div v-if="filteredFiles.length" class="md:hidden flex-1 min-h-0 overflow-y-auto flex flex-col gap-2 pr-1">
          <ZWell
            v-for="entry in filteredFiles"
            :key="entry.path"
            class="p-3 flex items-center justify-between gap-3 cursor-pointer"
            @click="openEntry(entry)"
          >
            <div class="flex items-center gap-2.5 min-w-0">
              <span v-if="fileKind(entry) === 'dir'">📁</span>
              <span v-else-if="fileKind(entry) === 'jar'">📦</span>
              <span v-else>📄</span>
              <div class="min-w-0">
                <div class="text-sm font-semibold text-white truncate">{{ entry.name }}</div>
                <div class="text-[11px] text-slate-400 tabular-nums">
                  {{ entry.isDir ? '—' : formatBytes(entry.size) }} • {{ formatDate(entry.modified) }}
                </div>
              </div>
            </div>
            <ZButton variant="ghost" size="sm" @click.stop="deleteEntry(entry)">✕</ZButton>
          </ZWell>
        </div>
      </ZCard>
    </ZPaneTransition>
  </div>
</template>

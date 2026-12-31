<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { ZBadge, ZButton, ZCard, ZInput, ZModal, ZRichModDetails, ZSelect, ZWell, type RichModDetails } from '@zircon/ui';
import type { ModEntry, PackEntry, SearchModResult, ServerInstance } from '../types';
import { formatBytes } from '../composables/useFormatters';
import { getToken, useApi } from '../composables/useApi';
import { showAlert, showConfirm, showPrompt } from '../composables/useAlerts';

interface VersionOption {
  id: string;
  fileId?: string;
  name?: string;
  versionNumber?: string;
  displayName?: string;
  fileName?: string;
  gameVersions?: string[];
  loaders?: string[];
}

interface EnrichedSearchHit extends SearchModResult {
  origin?: string;
  websiteUrl?: string;
  projectUrl?: string;
  versionOptions?: VersionOption[];
  selectedVersionId?: string;
  versionsLoading?: boolean;
  isInstalled?: boolean;
  installedVersion?: string;
  installedMod?: ModEntry;
}

const props = defineProps<{
  instance: ServerInstance | null;
}>();

const { api } = useApi();

// Unified Content Scope
const contentScope = ref<'mod' | 'shaderpack' | 'resourcepack'>('mod');

// Installed lists
const installedMods = ref<ModEntry[]>([]);
const shaderpacks = ref<PackEntry[]>([]);
const resourcepacks = ref<PackEntry[]>([]);
const loadingList = ref(false);
const filterQuery = ref('');
const selectedMods = ref<Record<string, boolean>>({});
const modsRestartNeeded = ref(false);
const isDraggingUpload = ref(false);

// Unified Find & Install Search
const searchQuery = ref('');
const searchProvider = ref<'modrinth' | 'curseforge'>('modrinth');
const searchAllVersions = ref(false);
const searchAllLoaders = ref(false);
const searching = ref(false);
const searchResults = ref<EnrichedSearchHit[]>([]);
const installingIds = ref<Record<string, boolean>>({});
let searchSeq = 0;

// Rich Mod Details Inspector Modal + Cache
const inspectedHit = ref<EnrichedSearchHit | null>(null);
const richDetailsCache = ref<Record<string, RichModDetails>>({});
const richDetailsLoading = ref<Record<string, boolean>>({});
const richDetailsError = ref<Record<string, string>>({});

async function openRichDetails(hit: EnrichedSearchHit) {
  if (!props.instance) return;
  const pid = String(hit.projectId || hit.id || '');
  inspectedHit.value = hit;
  if (!pid) return;
  if (richDetailsCache.value[pid] || richDetailsLoading.value[pid]) return;

  richDetailsLoading.value[pid] = true;
  richDetailsError.value[pid] = '';
  try {
    const origin = hit.origin || searchProvider.value || 'modrinth';
    const params = new URLSearchParams({
      origin,
      projectId: pid,
      mcVersion: instanceMcVersion.value,
      loader: instanceLoader.value,
    });
    const details = await api<RichModDetails>(`/api/instances/${props.instance.id}/mods/details?${params}`);
    richDetailsCache.value[pid] = details;
  } catch (e) {
    richDetailsError.value[pid] = e instanceof Error ? e.message : String(e);
  } finally {
    richDetailsLoading.value[pid] = false;
  }
}

// CurseForge Drop Modal
const cfModal = ref<{
  open: boolean;
  title: string;
  projectUrl: string;
  targetFileName: string;
  iconUrl: string;
  uploading: boolean;
  dragging: boolean;
}>({
  open: false,
  title: '',
  projectUrl: '',
  targetFileName: '',
  iconUrl: '',
  uploading: false,
  dragging: false,
});

// Installed mod version caches & updaters
const installedVersionMap = ref<Record<string, VersionOption[]>>({});
const installedSelectedVersion = ref<Record<string, string>>({});
const installedVersionsLoading = ref<Record<string, boolean>>({});
const installedUpdating = ref<Record<string, boolean>>({});

function modProjectId(mod: ModEntry): string {
  return String(mod.id || mod.projectId || '').trim();
}

function modOrigin(mod: ModEntry): string {
  return String(mod.origin || mod.source || '').trim().toLowerCase();
}

function modTitle(mod: ModEntry): string {
  return mod.title || mod.name || mod.filename;
}

function modSize(mod: ModEntry): number | undefined {
  return mod.fileSize ?? mod.sizeBytes ?? mod.size;
}

function isCurrentInstalledOption(mod: ModEntry, opt: VersionOption): boolean {
  if (!mod.version) return false;
  const mv = mod.version.trim().toLowerCase();
  const ov = String(opt.versionNumber || opt.displayName || opt.name || '').trim().toLowerCase();
  return Boolean(ov && (ov === mv || opt.fileName === mod.filename));
}

function installedVersionSelectOptions(mod: ModEntry) {
  const pid = modProjectId(mod);
  const opts = installedVersionMap.value[pid] || [];
  return opts.map((v) => {
    const base = v.versionNumber || v.displayName || v.fileName || v.name || v.id;
    return {
      label: isCurrentInstalledOption(mod, v) ? `${base} (installed)` : base,
      value: v.id,
    };
  });
}

function hasUpdateFor(mod: ModEntry): boolean {
  if (modOrigin(mod) !== 'modrinth') return false;
  const pid = modProjectId(mod);
  const opts = installedVersionMap.value[pid];
  if (!opts?.length || !mod.version) return false;
  return !isCurrentInstalledOption(mod, opts[0]);
}

function canSwitchVersion(mod: ModEntry): boolean {
  const pid = modProjectId(mod);
  const selId = installedSelectedVersion.value[pid];
  if (!selId) return false;
  const opts = installedVersionMap.value[pid] || [];
  const chosen = opts.find((v) => v.id === selId);
  if (!chosen) return false;
  return !isCurrentInstalledOption(mod, chosen);
}

async function loadInstalledModVersions(mod: ModEntry, force = false) {
  if (!props.instance) return;
  const pid = modProjectId(mod);
  const origin = modOrigin(mod);
  if (!pid || (origin !== 'modrinth' && origin !== 'curseforge')) return;
  if (!force && (installedVersionMap.value[pid]?.length || installedVersionsLoading.value[pid])) return;

  installedVersionsLoading.value[pid] = true;
  try {
    let opts: VersionOption[] = [];
    if (origin === 'curseforge') {
      const q = new URLSearchParams({ modId: pid });
      const data = await api<{ files?: VersionOption[] }>(
        `/api/instances/${props.instance.id}/mods/curseforge/files?${q}`
      );
      opts = (data.files || []).map((f) => ({ ...f, id: String(f.id || f.fileId || '') }));
    } else {
      const q = new URLSearchParams({
        projectId: pid,
        mcVersion: instanceMcVersion.value,
        loader: instanceLoader.value,
      });
      let data = await api<{ versions?: VersionOption[] }>(
        `/api/instances/${props.instance.id}/mods/modrinth/versions?${q}`
      );
      if (!data.versions?.length && instanceLoader.value) {
        const fallbackQ = new URLSearchParams({
          projectId: pid,
          mcVersion: instanceMcVersion.value,
          loader: '',
        });
        data = await api<{ versions?: VersionOption[] }>(
          `/api/instances/${props.instance.id}/mods/modrinth/versions?${fallbackQ}`
        );
      }
      opts = (data.versions || []).map((v) => ({ ...v, id: String(v.id || '') }));
    }

    installedVersionMap.value[pid] = opts;
    if (!installedSelectedVersion.value[pid] || !opts.some((o) => o.id === installedSelectedVersion.value[pid])) {
      const current = opts.find((o) => isCurrentInstalledOption(mod, o));
      installedSelectedVersion.value[pid] = opts[0]?.id || current?.id || '';
    }

    // Keep open modal synced if inspecting this exact installed mod
    if (inspectedHit.value?.isInstalled && String(inspectedHit.value.projectId || inspectedHit.value.id) === pid) {
      inspectedHit.value.versionOptions = opts;
      inspectedHit.value.versionsLoading = false;
      if (!inspectedHit.value.selectedVersionId) {
        inspectedHit.value.selectedVersionId = installedSelectedVersion.value[pid];
      }
    }
  } catch {
    /* ignore per-mod version lookup errors */
  } finally {
    installedVersionsLoading.value[pid] = false;
  }
}

async function switchInstalledModVersion(mod: ModEntry, explicitVersionId?: string) {
  if (!props.instance) return;
  const pid = modProjectId(mod);
  const origin = modOrigin(mod);
  const targetId = explicitVersionId || installedSelectedVersion.value[pid];
  if (!pid || !targetId) return;

  const opts = installedVersionMap.value[pid] || [];
  const chosen = opts.find((v) => v.id === targetId);
  const targetLabel = chosen?.versionNumber || chosen?.displayName || chosen?.fileName || targetId;

  if (origin === 'curseforge') {
    const rawBase = (mod.projectUrl || '').replace(/\/$/, '');
    const targetUrl = rawBase
      ? `${rawBase}/files/${targetId}`
      : `https://www.curseforge.com/projects/${pid}`;
    cfModal.value = {
      open: true,
      title: modTitle(mod),
      projectUrl: targetUrl,
      targetFileName: chosen?.fileName || chosen?.displayName || '',
      iconUrl: mod.iconUrl || '',
      uploading: false,
      dragging: false,
    };
    window.open(targetUrl, '_blank', 'noopener,noreferrer');
    return;
  }

  installedUpdating.value[pid] = true;
  try {
    await api(`/api/instances/${props.instance.id}/mods/install`, {
      method: 'POST',
      body: JSON.stringify({
        origin: 'modrinth',
        projectId: pid,
        versionId: targetId,
      }),
    });
    modsRestartNeeded.value = true;
    await loadContent();
    if (inspectedHit.value?.isInstalled && String(inspectedHit.value.projectId || inspectedHit.value.id) === pid) {
      inspectedHit.value.installedVersion = targetLabel;
    }
    await showAlert(`Switched ${modTitle(mod)} to ${targetLabel}.`);
  } catch (e) {
    await showAlert(`Version switch failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    installedUpdating.value[pid] = false;
  }
}

async function openInstalledRichDetails(mod: ModEntry) {
  const pid = modProjectId(mod);
  const origin = modOrigin(mod);
  if (!pid || (origin !== 'modrinth' && origin !== 'curseforge')) {
    inspectedHit.value = {
      projectId: '',
      title: modTitle(mod),
      description: mod.description,
      author: mod.author,
      iconUrl: mod.iconUrl,
      origin: origin || 'local',
      isInstalled: true,
      installedVersion: mod.version,
      installedMod: mod,
      versionOptions: [],
      versionsLoading: false,
    };
    return;
  }

  const cachedVersions = installedVersionMap.value[pid] || [];
  const hit: EnrichedSearchHit = {
    projectId: pid,
    title: modTitle(mod),
    description: mod.description,
    author: mod.author,
    iconUrl: mod.iconUrl,
    origin,
    projectUrl: mod.projectUrl,
    isInstalled: true,
    installedVersion: mod.version,
    installedMod: mod,
    versionOptions: cachedVersions,
    selectedVersionId: installedSelectedVersion.value[pid] || cachedVersions[0]?.id || '',
    versionsLoading: !cachedVersions.length,
  };
  void openRichDetails(hit);
  if (!cachedVersions.length) {
    void loadInstalledModVersions(mod);
  }
}

// Snapshots Modal
const showSnapshotsModal = ref(false);
const snapshots = ref<Array<{ filename: string; timestamp?: string }>>([]);
const snapshotLoading = ref(false);

const instanceMcVersion = computed(
  () => props.instance?.mcVersion || props.instance?.minecraftVersion || ''
);

const instanceLoader = computed(() => {
  const raw = props.instance?.loaderType || props.instance?.modLoader?.type || '';
  return raw.toLowerCase() === 'vanilla' ? '' : raw.toLowerCase();
});

function exportMrpack() {
  if (!props.instance) return;
  const a = document.createElement('a');
  a.href = `/api/instances/${encodeURIComponent(props.instance.id)}/pack.mrpack`;
  const slug = (props.instance.slug || props.instance.name || props.instance.id)
    .toLowerCase()
    .replace(/[^a-z0-9-_]+/g, '-');
  a.download = `${slug}.mrpack`;
  document.body.appendChild(a);
  a.click();
  a.remove();
}

const filteredMods = computed(() => {
  const q = filterQuery.value.trim().toLowerCase();
  if (!q) return installedMods.value;
  return installedMods.value.filter(
    (m) =>
      m.filename.toLowerCase().includes(q) ||
      modTitle(m).toLowerCase().includes(q) ||
      (m.description && m.description.toLowerCase().includes(q))
  );
});

const activePacks = computed(() =>
  contentScope.value === 'shaderpack' ? shaderpacks.value : resourcepacks.value
);

const filteredPacks = computed(() => {
  const q = filterQuery.value.trim().toLowerCase();
  if (!q) return activePacks.value;
  return activePacks.value.filter(
    (p) => p.filename.toLowerCase().includes(q) || (p.name && p.name.toLowerCase().includes(q))
  );
});

const selectedFilenames = computed(() =>
  Object.entries(selectedMods.value)
    .filter(([, v]) => v)
    .map(([k]) => k)
);

function isModIncompatible(mod: ModEntry): boolean {
  if (mod.compatible === false) return true;
  if (mod.compatible === true) return false;
  if (!instanceLoader.value || !mod.loaders?.length) return false;
  return !mod.loaders.map((l) => l.toLowerCase()).includes(instanceLoader.value);
}

async function loadContent() {
  if (!props.instance) return;
  loadingList.value = true;
  try {
    const [modsRes, spRes, rpRes] = await Promise.all([
      api<{ mods?: ModEntry[] }>(`/api/instances/${props.instance.id}/mods`).catch(() => ({ mods: [] })),
      api<{ shaderpacks?: PackEntry[]; files?: PackEntry[] }>(
        `/api/instances/${props.instance.id}/shaderpacks`
      ).catch(() => ({ shaderpacks: [], files: [] })),
      api<{ resourcepacks?: PackEntry[]; files?: PackEntry[] }>(
        `/api/instances/${props.instance.id}/resourcepacks`
      ).catch(() => ({ resourcepacks: [], files: [] })),
    ]);
    installedMods.value = modsRes.mods || [];
    shaderpacks.value = spRes.shaderpacks || spRes.files || [];
    resourcepacks.value = rpRes.resourcepacks || rpRes.files || [];
    // Background version check for installed Modrinth mods so update badges & switchers populate immediately
    for (const mod of installedMods.value) {
      if (modOrigin(mod) === 'modrinth' && modProjectId(mod)) {
        void loadInstalledModVersions(mod);
      }
    }
  } finally {
    loadingList.value = false;
  }
}

async function runSearch() {
  if (!props.instance || !searchQuery.value.trim()) return;
  const mySeq = ++searchSeq;
  searching.value = true;

  const isPack = contentScope.value === 'shaderpack' || contentScope.value === 'resourcepack';
  let reqType: string = contentScope.value;
  if (contentScope.value === 'shaderpack') {
    reqType = searchProvider.value === 'curseforge' ? 'shaderpack' : 'shader';
  }

  const params = new URLSearchParams({
    query: searchQuery.value.trim(),
    mcVersion: searchAllVersions.value ? '' : instanceMcVersion.value,
    loader: isPack || searchAllLoaders.value ? '' : instanceLoader.value,
    type: reqType,
    origin: searchProvider.value,
  });

  try {
    const data = await api<{ hits?: EnrichedSearchHit[]; notice?: string }>(
      `/api/instances/${props.instance.id}/mods/search?${params}`
    );
    if (mySeq !== searchSeq) return;
    if (data.notice && (!data.hits || !data.hits.length)) {
      await showAlert(data.notice);
    }

    let hits = (data.hits || []).map((h) => ({
      ...h,
      versionOptions: [],
      selectedVersionId: '',
      versionsLoading: true,
    }));

    if (!isPack && !searchAllLoaders.value && instanceLoader.value) {
      hits = hits.filter((hit) => {
        const loaders = (hit.loaders || []).map((l) => (l || '').toLowerCase());
        if (loaders.length === 0) return true;
        if (instanceLoader.value === 'quilt') {
          return loaders.includes('quilt') || loaders.includes('fabric');
        }
        return loaders.includes(instanceLoader.value);
      });
    }

    searchResults.value = hits;
    void attachVersionOptions(mySeq);
  } catch (e) {
    if (mySeq === searchSeq) {
      await showAlert(`Search failed: ${e instanceof Error ? e.message : e}`);
    }
  } finally {
    if (mySeq === searchSeq) searching.value = false;
  }
}

async function attachVersionOptions(seq: number) {
  if (!props.instance) return;
  const instId = props.instance.id;
  const isPack = contentScope.value === 'shaderpack' || contentScope.value === 'resourcepack';
  const loader = isPack || searchAllLoaders.value ? '' : instanceLoader.value;
  const mcVersion = searchAllVersions.value ? '' : instanceMcVersion.value;

  // Iterate over reactive searchResults.value so Vue updates UI immediately per hit
  await Promise.all(
    searchResults.value.map(async (hit) => {
      const pid = String(hit.projectId || hit.id || '');
      if (!pid) {
        hit.versionsLoading = false;
        return;
      }
      try {
        if (searchProvider.value === 'curseforge' || hit.origin === 'curseforge') {
          const q = new URLSearchParams({ modId: pid });
          const data = await api<{ files?: VersionOption[] }>(
            `/api/instances/${instId}/mods/curseforge/files?${q}`
          );
          if (seq !== searchSeq) return;
          hit.versionOptions = (data.files || []).map((f) => ({
            ...f,
            id: String(f.id || f.fileId || ''),
          }));
        } else {
          const q = new URLSearchParams({
            projectId: pid,
            mcVersion,
            loader,
          });
          let data = await api<{ versions?: VersionOption[] }>(
            `/api/instances/${instId}/mods/modrinth/versions?${q}`
          );
          if (seq !== searchSeq) return;
          if (!data.versions?.length && loader) {
            const fallbackQ = new URLSearchParams({ projectId: pid, mcVersion, loader: '' });
            data = await api<{ versions?: VersionOption[] }>(
              `/api/instances/${instId}/mods/modrinth/versions?${fallbackQ}`
            );
            if (seq !== searchSeq) return;
          }
          hit.versionOptions = (data.versions || []).map((v) => ({
            ...v,
            id: String(v.id || ''),
          }));
        }
        hit.selectedVersionId = hit.versionOptions[0]?.id || '';
      } catch {
        /* ignore per-item version error */
      } finally {
        if (seq === searchSeq) {
          hit.versionsLoading = false;
        }
      }
    })
  );
}

function versionSelectOptions(hit: EnrichedSearchHit) {
  return (hit.versionOptions || []).map((v) => ({
    label: v.versionNumber || v.displayName || v.fileName || v.name || v.id,
    value: v.id,
  }));
}

async function installItem(hit: EnrichedSearchHit) {
  if (!props.instance) return;
  const pid = String(hit.projectId || hit.id || hit.slug || hit.title);
  const isCurseForge = searchProvider.value === 'curseforge' || hit.origin === 'curseforge';

  if (isCurseForge) {
    const fileOpt = (hit.versionOptions || []).find((v) => v.id === hit.selectedVersionId);
    const rawBase = (hit.websiteUrl || hit.projectUrl || '').replace(/\/$/, '');
    let targetUrl = rawBase;
    if (rawBase && hit.selectedVersionId) {
      targetUrl = `${rawBase}/files/${hit.selectedVersionId}`;
    } else if (!targetUrl) {
      const cat =
        contentScope.value === 'shaderpack'
          ? 'shaders'
          : contentScope.value === 'resourcepack'
            ? 'texture-packs'
            : 'mc-mods';
      if (hit.slug && hit.selectedVersionId) {
        targetUrl = `https://www.curseforge.com/minecraft/${cat}/${hit.slug}/files/${hit.selectedVersionId}`;
      } else if (hit.slug) {
        targetUrl = `https://www.curseforge.com/minecraft/${cat}/${hit.slug}`;
      } else {
        targetUrl = `https://www.curseforge.com/projects/${pid}`;
      }
    }

    cfModal.value = {
      open: true,
      title: hit.title,
      projectUrl: targetUrl,
      targetFileName: fileOpt?.fileName || fileOpt?.displayName || '',
      iconUrl: hit.iconUrl || '',
      uploading: false,
      dragging: false,
    };
    window.open(targetUrl, '_blank', 'noopener,noreferrer');
    return;
  }

  installingIds.value[pid] = true;
  try {
    let versionId = hit.selectedVersionId;
    if (!versionId) {
      const q = new URLSearchParams({
        projectId: pid,
        mcVersion: instanceMcVersion.value,
        loader: contentScope.value === 'mod' ? instanceLoader.value : '',
      });
      const vData = await api<{ versions?: VersionOption[] }>(
        `/api/instances/${props.instance.id}/mods/modrinth/versions?${q}`
      );
      versionId = vData.versions?.[0]?.id || '';
      if (!versionId) {
        await showAlert(`No compatible version found for ${instanceMcVersion.value || 'this instance'}.`);
        return;
      }
    }

    const endpoint =
      contentScope.value === 'shaderpack'
        ? 'shaderpacks/install'
        : contentScope.value === 'resourcepack'
          ? 'resourcepacks/install'
          : 'mods/install';

    await api(`/api/instances/${props.instance.id}/${endpoint}`, {
      method: 'POST',
      body: JSON.stringify({
        origin: 'modrinth',
        projectId: pid,
        versionId,
      }),
    });

    if (contentScope.value === 'mod') modsRestartNeeded.value = true;
    searchResults.value = searchResults.value.filter(
      (r) => String(r.projectId || r.id || r.slug || r.title) !== pid
    );
    await loadContent();
    await showAlert(`Installed ${hit.title}!`);
  } catch (e) {
    await showAlert(`Install failed: ${e instanceof Error ? e.message : e}`);
  } finally {
    installingIds.value[pid] = false;
  }
}

async function handleCurseForgeDrop(files: FileList | null) {
  if (!files?.length) return;
  cfModal.value.uploading = true;
  try {
    await handleUpload(files);
    cfModal.value.open = false;
  } finally {
    cfModal.value.uploading = false;
  }
}

async function toggleModEnabled(mod: ModEntry) {
  if (!props.instance) return;
  const action = mod.enabled === false ? 'enable' : 'disable';
  try {
    await api(`/api/instances/${props.instance.id}/mods/${action}`, {
      method: 'POST',
      body: JSON.stringify({ filenames: [mod.filename] }),
    });
    mod.enabled = mod.enabled === false;
    modsRestartNeeded.value = true;
  } catch (e) {
    await showAlert(`Toggle failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function setModSide(mod: ModEntry, side: string) {
  if (!props.instance) return;
  try {
    await api(`/api/instances/${props.instance.id}/mods/${encodeURIComponent(mod.filename)}/side`, {
      method: 'PATCH',
      body: JSON.stringify({ side }),
    });
    mod.side = side;
  } catch (e) {
    await showAlert(`Failed to update mod side: ${e instanceof Error ? e.message : e}`);
  }
}

async function removeMod(mod: ModEntry) {
  if (!props.instance) return;
  const ok = await showConfirm(`Delete ${mod.name || mod.filename}?`, 'Delete Mod', 'Delete');
  if (!ok) return;
  try {
    await api(`/api/instances/${props.instance.id}/mods/${encodeURIComponent(mod.filename)}`, {
      method: 'DELETE',
    });
    modsRestartNeeded.value = true;
    await loadContent();
  } catch (e) {
    await showAlert(`Delete failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function removePack(filename: string) {
  if (!props.instance) return;
  const endpoint = contentScope.value === 'shaderpack' ? 'shaderpacks' : 'resourcepacks';
  try {
    await api(`/api/instances/${props.instance.id}/${endpoint}/${encodeURIComponent(filename)}`, {
      method: 'DELETE',
    });
    await loadContent();
  } catch (e) {
    await showAlert(`Delete failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function bulkAction(action: 'enable' | 'disable' | 'bulk-delete') {
  if (!props.instance || !selectedFilenames.value.length) return;
  if (action === 'bulk-delete') {
    const ok = await showConfirm(
      `Delete ${selectedFilenames.value.length} selected mod(s)?`,
      'Bulk Delete Mods',
      'Delete'
    );
    if (!ok) return;
  }
  try {
    await api(`/api/instances/${props.instance.id}/mods/${action}`, {
      method: 'POST',
      body: JSON.stringify({ filenames: selectedFilenames.value }),
    });
    selectedMods.value = {};
    modsRestartNeeded.value = true;
    await loadContent();
  } catch (e) {
    await showAlert(`Bulk action failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function handleUpload(files: FileList | null) {
  if (!props.instance || !files?.length) return;
  const endpoint =
    contentScope.value === 'shaderpack'
      ? 'shaderpacks/upload'
      : contentScope.value === 'resourcepack'
        ? 'resourcepacks/upload'
        : 'mods/upload';
  for (const file of Array.from(files)) {
    const form = new FormData();
    form.append('file', file);
    try {
      const res = await fetch(`/api/instances/${props.instance.id}/${endpoint}`, {
        method: 'POST',
        headers: { Authorization: `Bearer ${getToken()}` },
        body: form,
      });
      if (!res.ok) throw new Error(await res.text());
    } catch (e) {
      await showAlert(`Upload failed for ${file.name}: ${e instanceof Error ? e.message : e}`);
    }
  }
  if (contentScope.value === 'mod') modsRestartNeeded.value = true;
  await loadContent();
}

async function openSnapshots() {
  showSnapshotsModal.value = true;
  if (!props.instance) return;
  snapshotLoading.value = true;
  try {
    const data = await api<{ snapshots?: Array<{ filename: string; timestamp?: string }> }>(
      `/api/instances/${props.instance.id}/mods/snapshots`
    );
    snapshots.value = data.snapshots || [];
  } catch {
    snapshots.value = [];
  } finally {
    snapshotLoading.value = false;
  }
}

async function createSnapshot() {
  if (!props.instance) return;
  const name = await showPrompt('Optional snapshot label:', '', 'Create Mod Snapshot', 'Create');
  if (name === null) return;
  try {
    await api(`/api/instances/${props.instance.id}/mods/snapshots`, {
      method: 'POST',
      body: JSON.stringify({ name: name.trim() || undefined }),
    });
    await openSnapshots();
  } catch (e) {
    await showAlert(`Snapshot failed: ${e instanceof Error ? e.message : e}`);
  }
}

async function restoreSnapshot(filename: string) {
  if (!props.instance) return;
  const ok = await showConfirm(`Restore snapshot ${filename}? Current mods will be replaced.`, 'Restore Snapshot', 'Restore');
  if (!ok) return;
  try {
    await api(`/api/instances/${props.instance.id}/mods/snapshots/${encodeURIComponent(filename)}/restore`, {
      method: 'POST',
    });
    modsRestartNeeded.value = true;
    showSnapshotsModal.value = false;
    await loadContent();
  } catch (e) {
    await showAlert(`Restore failed: ${e instanceof Error ? e.message : e}`);
  }
}

watch(
  () => props.instance?.id,
  () => {
    searchResults.value = [];
    void loadContent();
  },
  { immediate: true }
);
</script>

<template>
  <div v-if="!instance" class="z-card p-8 text-center text-slate-400">
    Select a server instance to manage mods, shaders, and resource packs.
  </div>

  <!-- Dynamic Layout: Side-by-side on fullscreen/wide (xl:grid-cols-12), stacked on squished/mobile -->
  <div v-else class="z-view-stage flex flex-col gap-4">
    <div
      v-if="modsRestartNeeded"
      class="z-piece-top rounded-xl border border-amber-500/35 bg-amber-500/10 px-4 py-2 text-xs text-amber-200 flex items-center justify-between"
    >
      <span>Mod changes require a server restart to take effect.</span>
      <button type="button" class="text-amber-300 underline" @click="modsRestartNeeded = false">Dismiss</button>
    </div>

    <div class="grid grid-cols-1 xl:grid-cols-12 gap-4 items-start">
      <!-- FIND & INSTALL CARD (Left 7 cols on wide screens) -->
      <ZCard class="z-piece-left xl:col-span-7 p-4 flex flex-col gap-3">
      <div class="flex flex-wrap items-center justify-between gap-2.5">
        <div class="flex items-center gap-2.5 flex-wrap">
          <span class="text-sm font-extrabold text-white">Find & Install</span>
          <div class="z-segmented-track inline-flex p-0.5 rounded-xl">
            <button
              type="button"
              class="px-2.5 py-1 rounded-lg text-xs font-bold flex items-center gap-1.5 transition-all"
              :class="searchProvider === 'modrinth' ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
              @click="searchProvider = 'modrinth'; if (searchQuery.trim()) runSearch();"
            >
              <img src="/modrinth.svg" alt="" class="w-3.5 h-3.5" />
              Modrinth
            </button>
            <button
              type="button"
              class="px-2.5 py-1 rounded-lg text-xs font-bold flex items-center gap-1.5 transition-all"
              :class="searchProvider === 'curseforge' ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
              @click="searchProvider = 'curseforge'; if (searchQuery.trim()) runSearch();"
            >
              <img src="/curseforge.svg" alt="" class="w-3.5 h-3.5" />
              CurseForge
            </button>
          </div>
        </div>

        <div class="z-segmented-track inline-flex p-0.5 rounded-xl">
          <button
            v-for="sc in [
              { id: 'mod', label: `Mods (${installedMods.length})` },
              { id: 'shaderpack', label: `Shaders (${shaderpacks.length})` },
              { id: 'resourcepack', label: `Resource Packs (${resourcepacks.length})` },
            ]"
            :key="sc.id"
            type="button"
            class="px-3 py-1 rounded-lg text-xs font-bold transition-all"
            :class="contentScope === sc.id ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
            @click="contentScope = sc.id as typeof contentScope; searchResults = []"
          >
            {{ sc.label }}
          </button>
        </div>
      </div>

      <form class="flex flex-col sm:flex-row gap-2" @submit.prevent="runSearch">
        <ZInput
          v-model="searchQuery"
          :placeholder="`Search ${searchProvider === 'modrinth' ? 'Modrinth' : 'CurseForge'} ${contentScope}s…`"
          class="flex-1"
        />
        <ZButton type="submit" variant="primary" :loading="searching" class="z-btn-accent">Search</ZButton>
      </form>

      <div class="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-400">
        <div class="flex items-center gap-4">
          <label class="inline-flex items-center gap-2 cursor-pointer">
            <input v-model="searchAllVersions" type="checkbox" class="z-checkbox" />
            All Versions
          </label>
          <label v-if="contentScope === 'mod'" class="inline-flex items-center gap-2 cursor-pointer">
            <input v-model="searchAllLoaders" type="checkbox" class="z-checkbox" />
            All Loaders
          </label>
        </div>

        <div class="flex items-center gap-2">
          <ZButton variant="ghost" size="sm" @click="openSnapshots">Snapshots</ZButton>
          <label class="cursor-pointer">
            <input type="file" multiple class="hidden" @change="handleUpload(($event.target as HTMLInputElement).files)" />
            <span class="inline-flex items-center px-3 py-1.5 rounded-lg text-xs font-bold bg-[var(--color-accent-focus)] text-[var(--color-accent-bright)] border border-[var(--color-accent-border)] hover:brightness-110">
              Upload File
            </span>
          </label>
        </div>
      </div>

      <!-- Search Results with Version/File Picker -->
      <div v-if="searchResults.length" class="grid grid-cols-1 md:grid-cols-2 gap-2.5 pt-2 border-t border-white/10 max-h-[64vh] overflow-y-auto pr-1">
        <ZWell
          v-for="item in searchResults"
          :key="item.projectId || item.id || item.title"
          class="p-3 flex flex-col justify-between gap-2.5"
        >
          <div class="flex items-start justify-between gap-2.5">
            <div class="flex items-start gap-2.5 min-w-0">
              <img v-if="item.iconUrl" :src="item.iconUrl" alt="" class="z-crisp-img w-10 h-10 rounded-lg object-cover shrink-0 bg-black/40" />
              <div class="min-w-0">
                <div class="text-xs font-bold text-white truncate">{{ item.title }}</div>
                <div v-if="item.author" class="text-[10px] text-slate-400 truncate">by {{ item.author }}</div>
                <p class="text-[11px] text-slate-300/90 line-clamp-2 mt-0.5">{{ item.description }}</p>
              </div>
            </div>
            <ZButton
              variant="primary"
              size="sm"
              class="shrink-0 z-btn-accent"
              :loading="Boolean(installingIds[String(item.projectId || item.id || item.slug || item.title)])"
              @click="installItem(item)"
            >
              {{ searchProvider === 'curseforge' || item.origin === 'curseforge' ? 'Get File' : 'Install' }}
            </ZButton>
          </div>

          <div class="flex items-center gap-2 pt-1.5 border-t border-white/5">
            <ZSelect
              v-if="item.versionOptions?.length"
              :model-value="item.selectedVersionId || ''"
              :options="versionSelectOptions(item)"
              class="flex-1 text-xs"
              @update:model-value="item.selectedVersionId = String($event)"
            />
            <span v-else-if="item.versionsLoading" class="flex-1 text-[11px] text-slate-500">
              Resolving compatible versions…
            </span>
            <span v-else class="flex-1 text-[11px] text-amber-300/80">
              No exact match for {{ instanceMcVersion || 'current MC' }}
            </span>
            <ZButton variant="ghost" size="sm" @click="openRichDetails(item)">
              Details
            </ZButton>
          </div>
        </ZWell>
      </div>
    </ZCard>

    <!-- INSTALLED LIST CARD (Right 5 cols on wide screens) -->
    <ZCard
      class="z-piece-right xl:col-span-5 p-4 flex flex-col gap-3 max-h-[78vh] overflow-hidden"
      :class="{ 'ring-2 ring-[var(--color-accent)]': isDraggingUpload }"
      @dragover.prevent="isDraggingUpload = true"
      @dragleave.prevent="isDraggingUpload = false"
      @drop.prevent="isDraggingUpload = false; handleUpload($event.dataTransfer?.files || null)"
    >
      <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2.5">
        <ZInput
          v-model="filterQuery"
          :placeholder="`Filter installed ${contentScope}s…`"
          class="sm:max-w-sm flex-1"
        />
        <div class="flex items-center gap-2 flex-wrap shrink-0">
          <template v-if="contentScope === 'mod' && selectedFilenames.length">
            <span class="text-xs text-slate-300 font-semibold">{{ selectedFilenames.length }} selected</span>
            <ZButton variant="ghost" size="sm" @click="bulkAction('enable')">Enable</ZButton>
            <ZButton variant="ghost" size="sm" @click="bulkAction('disable')">Disable</ZButton>
            <ZButton variant="danger" size="sm" @click="bulkAction('bulk-delete')">Delete</ZButton>
          </template>
          <ZButton
            v-if="contentScope === 'mod'"
            variant="ghost"
            size="sm"
            title="Export installed mods as a Modrinth .mrpack"
            @click="exportMrpack"
          >
            Export .mrpack
          </ZButton>
        </div>
      </div>

      <div v-if="loadingList" class="py-8 text-center text-xs text-slate-400">Loading installed items…</div>

      <!-- INSTALLED MODS (Scrollable) -->
      <div v-else-if="contentScope === 'mod'" class="flex-1 min-h-0 overflow-y-auto pr-1">
        <div v-if="!filteredMods.length" class="py-8 text-center text-xs text-slate-400">
          No mods installed. Drag & drop `.jar` files here or search to install.
        </div>
        <div v-else class="flex flex-col gap-2">
          <ZWell
            v-for="mod in filteredMods"
            :key="mod.filename"
            class="px-3.5 py-2.5 flex flex-col gap-2.5"
          >
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
              <div class="flex items-start gap-3 min-w-0">
                <input v-model="selectedMods[mod.filename]" type="checkbox" class="z-checkbox mt-1 shrink-0" />
                <img
                  v-if="mod.iconUrl"
                  :src="mod.iconUrl"
                  alt=""
                  class="z-crisp-img w-10 h-10 rounded-lg object-cover shrink-0 bg-black/40 border border-white/10"
                />
                <div
                  v-else
                  class="w-10 h-10 rounded-lg shrink-0 bg-white/5 border border-white/10 flex items-center justify-center text-[10px] font-mono font-bold text-slate-400"
                >
                  JAR
                </div>
                <div class="min-w-0">
                  <div class="flex items-center gap-1.5 flex-wrap">
                    <span class="text-xs font-bold text-white truncate">{{ modTitle(mod) }}</span>
                    <ZBadge v-if="mod.version" tone="neutral">{{ mod.version }}</ZBadge>
                    <ZBadge v-if="hasUpdateFor(mod)" tone="warning">Update</ZBadge>
                    <ZBadge v-if="modOrigin(mod)" tone="accent">{{ modOrigin(mod) }}</ZBadge>
                    <ZBadge v-if="isModIncompatible(mod)" tone="danger">Incompatible</ZBadge>
                    <ZBadge v-else-if="mod.enabled === false" tone="warning">Disabled</ZBadge>
                    <ZBadge v-else tone="success">OK</ZBadge>
                  </div>
                  <p v-if="mod.description" class="text-[11px] text-slate-300/90 line-clamp-1 mt-0.5">
                    {{ mod.description }}
                  </p>
                  <div class="text-[10px] text-slate-400 truncate font-mono mt-0.5">
                    {{ mod.filename }} • {{ formatBytes(modSize(mod)) }}
                  </div>
                </div>
              </div>

              <div class="flex items-center gap-2 shrink-0 self-end sm:self-auto flex-wrap">
                <ZButton variant="ghost" size="sm" @click="openInstalledRichDetails(mod)">
                  Details
                </ZButton>
                <div class="z-segmented-track inline-flex p-0.5 rounded-lg text-[11px]">
                  <button
                    v-for="s in ['both', 'client', 'server']"
                    :key="s"
                    type="button"
                    class="px-2 py-1 rounded-md capitalize font-semibold transition-all"
                    :class="(mod.side || 'both') === s ? 'z-segmented-pill active' : 'text-slate-400 hover:text-white'"
                    @click="setModSide(mod, s)"
                  >
                    {{ s }}
                  </button>
                </div>
                <button
                  type="button"
                  class="px-2 py-1 rounded-lg text-[11px] font-bold border transition-colors"
                  :class="
                    mod.enabled === false
                      ? 'border-white/10 text-slate-400 hover:text-white'
                      : 'border-[var(--color-accent-border)] bg-[var(--color-accent-focus)] text-[var(--color-accent-bright)]'
                  "
                  @click="toggleModEnabled(mod)"
                >
                  {{ mod.enabled === false ? 'Off' : 'On' }}
                </button>
                <button type="button" class="text-xs text-rose-400 hover:underline px-1" @click="removeMod(mod)">
                  Delete
                </button>
              </div>
            </div>

            <!-- On-the-fly Version Switcher / Updater -->
            <div
              v-if="modProjectId(mod) && (modOrigin(mod) === 'modrinth' || modOrigin(mod) === 'curseforge')"
              class="flex items-center gap-2 pt-2 border-t border-white/5"
            >
              <ZSelect
                v-if="installedVersionMap[modProjectId(mod)]?.length"
                :model-value="installedSelectedVersion[modProjectId(mod)] || ''"
                :options="installedVersionSelectOptions(mod)"
                class="flex-1 text-xs"
                @update:model-value="installedSelectedVersion[modProjectId(mod)] = String($event)"
              />
              <span
                v-else-if="installedVersionsLoading[modProjectId(mod)]"
                class="flex-1 text-[11px] text-slate-500"
              >
                Checking compatible versions…
              </span>
              <button
                v-else
                type="button"
                class="flex-1 text-left text-[11px] text-slate-400 hover:text-white cursor-pointer"
                @click="loadInstalledModVersions(mod, true)"
              >
                Load versions…
              </button>
              <ZButton
                v-if="installedVersionMap[modProjectId(mod)]?.length"
                :variant="hasUpdateFor(mod) && canSwitchVersion(mod) ? 'primary' : 'ghost'"
                size="sm"
                :class="{ 'z-btn-accent': hasUpdateFor(mod) && canSwitchVersion(mod) }"
                :disabled="!canSwitchVersion(mod) && modOrigin(mod) === 'modrinth'"
                :loading="Boolean(installedUpdating[modProjectId(mod)])"
                @click="switchInstalledModVersion(mod)"
              >
                {{
                  modOrigin(mod) === 'curseforge'
                    ? 'Get File'
                    : hasUpdateFor(mod) && installedSelectedVersion[modProjectId(mod)] === installedVersionMap[modProjectId(mod)][0]?.id
                      ? 'Update'
                      : canSwitchVersion(mod)
                        ? 'Switch'
                        : 'Current'
                }}
              </ZButton>
            </div>
          </ZWell>
        </div>
      </div>

      <!-- INSTALLED SHADERS / RESOURCE PACKS (Scrollable) -->
      <div v-else class="flex-1 min-h-0 overflow-y-auto pr-1">
        <div v-if="!filteredPacks.length" class="py-8 text-center text-xs text-slate-400">
          No {{ contentScope === 'shaderpack' ? 'shader packs' : 'resource packs' }} installed.
        </div>
        <div v-else class="flex flex-col gap-2">
          <ZWell
            v-for="pack in filteredPacks"
            :key="pack.filename"
            class="px-3.5 py-2.5 flex items-center justify-between gap-3"
          >
            <div class="min-w-0">
              <div class="text-xs font-bold text-white truncate">{{ pack.name || pack.filename }}</div>
              <div class="text-[11px] text-slate-400 tabular-nums">{{ formatBytes(pack.sizeBytes ?? pack.size) }}</div>
            </div>
            <ZButton variant="danger" size="sm" @click="removePack(pack.filename)">Delete</ZButton>
          </ZWell>
        </div>
      </div>
    </ZCard>
    </div>

    <!-- RICH MOD INSPECTOR MODAL (Near-Fullscreen Website View) -->
    <ZModal
      :open="Boolean(inspectedHit)"
      :title="inspectedHit?.title || 'Mod Details'"
      max-width="max-w-6xl"
      @close="inspectedHit = null"
    >
      <div v-if="inspectedHit" class="flex flex-col gap-5">
        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 pb-4 border-b border-white/10">
          <div class="flex items-center gap-3.5 min-w-0">
            <img
              v-if="inspectedHit.iconUrl"
              :src="inspectedHit.iconUrl"
              alt=""
              class="z-crisp-img w-16 h-16 rounded-2xl object-cover shrink-0 bg-black/40 border border-white/10"
            />
            <div class="min-w-0">
              <div class="text-xl sm:text-2xl font-extrabold text-white truncate">{{ inspectedHit.title }}</div>
              <div class="text-xs sm:text-sm text-slate-400 mt-0.5">
                <span v-if="inspectedHit.author">by <strong class="text-slate-200">{{ inspectedHit.author }}</strong> • </span>
                <span class="uppercase font-semibold">{{ inspectedHit.origin || searchProvider }}</span>
              </div>
              <p v-if="inspectedHit.description" class="text-xs sm:text-sm text-slate-300 mt-1 line-clamp-2">
                {{ inspectedHit.description }}
              </p>
            </div>
          </div>

          <div class="flex items-center gap-2.5 shrink-0">
            <ZSelect
              v-if="inspectedHit.versionOptions?.length"
              :model-value="inspectedHit.selectedVersionId || ''"
              :options="
                inspectedHit.isInstalled && inspectedHit.installedMod
                  ? installedVersionSelectOptions(inspectedHit.installedMod)
                  : versionSelectOptions(inspectedHit)
              "
              class="w-48 text-xs"
              @update:model-value="inspectedHit.selectedVersionId = String($event)"
            />
            <ZButton
              v-if="inspectedHit.isInstalled && inspectedHit.installedMod && modProjectId(inspectedHit.installedMod)"
              variant="primary"
              size="md"
              class="z-btn-accent shrink-0"
              :disabled="
                modOrigin(inspectedHit.installedMod) === 'modrinth' &&
                !inspectedHit.selectedVersionId
              "
              :loading="Boolean(installedUpdating[modProjectId(inspectedHit.installedMod)])"
              @click="switchInstalledModVersion(inspectedHit.installedMod, inspectedHit.selectedVersionId)"
            >
              {{ modOrigin(inspectedHit.installedMod) === 'curseforge' ? 'Get File' : 'Switch Version' }}
            </ZButton>
            <ZButton
              v-else-if="!inspectedHit.isInstalled"
              variant="primary"
              size="md"
              class="z-btn-accent shrink-0"
              :loading="Boolean(installingIds[String(inspectedHit.projectId || inspectedHit.id || inspectedHit.slug || inspectedHit.title)])"
              @click="installItem(inspectedHit)"
            >
              {{ searchProvider === 'curseforge' || inspectedHit.origin === 'curseforge' ? 'Get File' : 'Install' }}
            </ZButton>
          </div>
        </div>

        <div
          v-if="inspectedHit.isInstalled && !String(inspectedHit.projectId || inspectedHit.id || '')"
          class="rounded-xl border border-white/10 bg-black/25 p-4 text-xs text-slate-300 space-y-2"
        >
          <p class="font-semibold text-white">Local / Custom Mod JAR</p>
          <p>
            This file was uploaded manually or has no linked Modrinth / CurseForge project ID.
            Upload a newer `.jar` to update it.
          </p>
          <div class="font-mono text-[11px] text-slate-400">
            {{ inspectedHit.installedMod?.filename }} • {{ inspectedHit.installedMod ? formatBytes(modSize(inspectedHit.installedMod)) : '' }}
          </div>
        </div>

        <ZRichModDetails
          v-else
          :details="richDetailsCache[String(inspectedHit.projectId || inspectedHit.id || '')] || null"
          :loading="Boolean(richDetailsLoading[String(inspectedHit.projectId || inspectedHit.id || '')])"
          :error="richDetailsError[String(inspectedHit.projectId || inspectedHit.id || '')] || ''"
        />
      </div>
    </ZModal>

    <!-- CURSEFORGE COMPLIANT DROP MODAL -->
    <ZModal :open="cfModal.open" :title="cfModal.title" @close="cfModal.open = false">
      <div class="flex flex-col gap-4">
        <p class="text-xs text-slate-300 leading-relaxed">
          CurseForge opened in a new tab. Download
          <span class="font-mono text-white font-semibold">{{ cfModal.targetFileName || 'the mod file' }}</span>
          and drop it below to install it directly onto {{ instance.name }}.
        </p>

        <label
          class="zircon-drop-zone p-6 text-center cursor-pointer flex flex-col items-center gap-2"
          :class="{ dragging: cfModal.dragging }"
          @dragover.prevent="cfModal.dragging = true"
          @dragleave.prevent="cfModal.dragging = false"
          @drop.prevent="cfModal.dragging = false; handleCurseForgeDrop($event.dataTransfer?.files || null)"
        >
          <input
            type="file"
            multiple
            class="hidden"
            @change="handleCurseForgeDrop(($event.target as HTMLInputElement).files)"
          />
          <span class="text-sm font-bold text-white">
            {{ cfModal.uploading ? 'Uploading…' : 'Drop downloaded .jar / .zip here' }}
          </span>
          <span class="text-xs text-slate-400">or click to select from your Downloads folder</span>
        </label>

        <div class="flex justify-between items-center">
          <a
            :href="cfModal.projectUrl"
            target="_blank"
            rel="noopener noreferrer"
            class="text-xs text-[var(--color-accent)] hover:underline"
          >
            Re-open CurseForge Page ↗
          </a>
          <ZButton variant="ghost" size="sm" @click="cfModal.open = false">Close</ZButton>
        </div>
      </div>
    </ZModal>

    <!-- SNAPSHOTS MODAL -->
    <ZModal :open="showSnapshotsModal" title="Modpack Snapshots" @close="showSnapshotsModal = false">
      <div class="flex flex-col gap-3">
        <div class="flex items-center justify-between">
          <p class="text-xs text-slate-400">Save and restore mod configuration snapshots.</p>
          <ZButton variant="primary" size="sm" class="z-btn-accent" @click="createSnapshot">Create Snapshot</ZButton>
        </div>
        <div v-if="snapshotLoading" class="py-6 text-center text-xs text-slate-400">Loading snapshots…</div>
        <div v-else-if="!snapshots.length" class="py-6 text-center text-xs text-slate-400">No snapshots yet.</div>
        <div v-else class="flex flex-col gap-2 max-h-72 overflow-y-auto">
          <ZWell v-for="snap in snapshots" :key="snap.filename" class="p-3 flex items-center justify-between gap-2">
            <div>
              <div class="text-xs font-bold text-white">{{ snap.filename }}</div>
              <div class="text-[11px] text-slate-400">{{ snap.timestamp || 'Saved snapshot' }}</div>
            </div>
            <ZButton variant="ghost" size="sm" @click="restoreSnapshot(snap.filename)">Restore</ZButton>
          </ZWell>
        </div>
      </div>
    </ZModal>
  </div>
</template>

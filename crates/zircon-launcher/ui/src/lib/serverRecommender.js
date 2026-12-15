/**
 * Local Privacy-First Server Discovery & Recommendation Engine.
 * Ranks featured/directory servers strictly on-device using local loader
 * affinity, saved server tags, live latency, and active player signals.
 */

const HIDDEN_STORAGE_KEY = 'zircon_hidden_discovery_servers';

export const WELCOME_PHRASES = [
  'Your mods are synced and ready to drop in.',
  'Pick a world below or spin up Co-Op with friends.',
  'No IPs to memorize. Just click Play.',
  'Fresh builds, fast joins, zero mod headaches.',
  'Ready for another night in the blocks?',
  'Your worlds, shaders, and keybinds travel with you.',
];

export const SERVER_CATEGORIES = [
  { id: 'for_you', label: 'For You' },
  { id: 'all', label: 'All Worlds' },
  { id: 'official', label: 'Official' },
  { id: 'survival', label: 'Survival' },
  { id: 'modded', label: 'Modded' },
  { id: 'cozy', label: 'Cozy & Building' },
  { id: 'minigames', label: 'Mini-Games' },
];

export const DEFAULT_RECOMMENDED_SERVERS = [
  {
    name: 'ZirconSMP',
    desc: 'Official ZirconSMP Server • Community Adventure & Auto-Synced Modpack',
    address: 'play.zirconmc.net',
    useHttps: true,
    category: 'survival',
    official: true,
    tags: ['survival', 'community', 'synced'],
    loaderType: 'fabric',
    mcVersion: '1.21.1',
    featuredWeight: 25,
  },
];

export function loadHiddenDiscoveryAddresses() {
  if (typeof localStorage === 'undefined') return new Set();
  try {
    const raw = localStorage.getItem(HIDDEN_STORAGE_KEY);
    const parsed = raw ? JSON.parse(raw) : [];
    return new Set(Array.isArray(parsed) ? parsed.map((a) => String(a).toLowerCase()) : []);
  } catch {
    return new Set();
  }
}

export function saveHiddenDiscoveryAddresses(hiddenSet) {
  if (typeof localStorage === 'undefined') return;
  try {
    localStorage.setItem(HIDDEN_STORAGE_KEY, JSON.stringify([...hiddenSet]));
  } catch {
    // Ignore storage quota errors
  }
}

/**
 * Extracts lightweight local preferences from existing offline instances and saved servers
 * without uploading any user history off-device.
 */
export function buildLocalPreferenceProfile(offlineInstances = [], savedServers = []) {
  const loaderWeights = {};
  const tagWeights = {};
  let totalSignals = 0;

  for (const inst of offlineInstances || []) {
    const loader = String(inst?.modLoader?.type || inst?.loaderType || '').toLowerCase();
    if (loader) {
      const recencyBoost = inst?.lastPlayed ? 1.5 : 1;
      loaderWeights[loader] = (loaderWeights[loader] || 0) + recencyBoost;
      totalSignals += recencyBoost;
    }
    const nameTokens = String(inst?.name || '')
      .toLowerCase()
      .split(/[^a-z0-9+]+/)
      .filter((t) => t.length >= 3);
    for (const tok of nameTokens) {
      tagWeights[tok] = (tagWeights[tok] || 0) + 0.5;
    }
  }

  for (const srv of savedServers || []) {
    const loader = String(srv?.loaderType || '').toLowerCase();
    if (loader) {
      loaderWeights[loader] = (loaderWeights[loader] || 0) + 1.5;
      totalSignals += 1.5;
    }
    for (const tag of srv?.tags || []) {
      const key = String(tag).toLowerCase();
      tagWeights[key] = (tagWeights[key] || 0) + 1.2;
      totalSignals += 1.2;
    }
    if (srv?.category) {
      const cat = String(srv.category).toLowerCase();
      tagWeights[cat] = (tagWeights[cat] || 0) + 1.5;
    }
  }

  return { loaderWeights, tagWeights, totalSignals };
}

function normalizeCandidate(item) {
  const category = String(item.category || (item.tags?.[0]) || 'survival').toLowerCase();
  const tags = Array.isArray(item.tags) && item.tags.length > 0
    ? item.tags.map((t) => String(t).toLowerCase()).slice(0, 4)
    : [category];

  return {
    ...item,
    category,
    tags,
    official: Boolean(item.official || item.verified || item.address === 'play.zirconmc.net'),
    useHttps: item.useHttps ?? true,
    loaderType: item.loaderType ? String(item.loaderType).toLowerCase() : null,
  };
}

/**
 * Scores and ranks candidate community/featured servers on-device, returning
 * each candidate enriched with `.localScore` and `.reasonChip`.
 */
export function rankDiscoveryServers({
  candidates = [],
  savedServers = [],
  statusCache = {},
  profile = { loaderWeights: {}, tagWeights: {}, totalSignals: 0 },
  category = 'for_you',
  query = '',
  hiddenAddresses = new Set(),
}) {
  const savedMap = new Map(
    (savedServers || []).map((s) => [String(s.address || '').toLowerCase(), s])
  );
  const cleanQuery = String(query || '').trim().toLowerCase();

  const seen = new Set();
  const results = [];

  for (const raw of candidates || []) {
    const addr = String(raw?.address || '').trim();
    const addrLower = addr.toLowerCase();
    if (!addr || seen.has(addrLower) || hiddenAddresses.has(addrLower)) continue;
    seen.add(addrLower);

    const item = normalizeCandidate(raw);
    const live = statusCache[addr] || statusCache[addrLower] || {};
    const saved = savedMap.get(addrLower);

    if (category === 'official' && !item.official) continue;
    if (
      category !== 'for_you' &&
      category !== 'all' &&
      category !== 'official' &&
      item.category !== category &&
      !item.tags.includes(category)
    ) {
      continue;
    }

    if (cleanQuery) {
      const haystack = [
        item.name,
        item.desc,
        item.summary,
        item.address,
        item.category,
        item.loaderType,
        ...(item.tags || []),
      ]
        .filter(Boolean)
        .join(' ')
        .toLowerCase();
      if (!haystack.includes(cleanQuery)) continue;
    }

    let score = Number(item.featuredWeight || 0);
    let topReason = item.official ? 'Official Pick' : 'Community World';

    // 1. Live server status & latency
    if (live.state === 'online') {
      score += 24;
      if (typeof live.online === 'number' && live.online > 0) {
        score += Math.min(16, live.online * 1.2);
        topReason = `${live.online} Playing Now`;
      }
      if (typeof live.pingMs === 'number' && live.pingMs > 0) {
        if (live.pingMs < 55) {
          score += 14;
          topReason = `Low ${live.pingMs}ms Ping`;
        } else if (live.pingMs < 110) {
          score += 7;
        }
      }
    } else if (live.state === 'asleep' || live.state === 'waking') {
      score += 10;
    } else if (live.state === 'offline') {
      score -= 8;
    }

    // 2. Local loader affinity
    if (item.loaderType && profile.loaderWeights?.[item.loaderType]) {
      const matchScore = Math.min(18, profile.loaderWeights[item.loaderType] * 5);
      score += matchScore;
      topReason = `Matches ${item.loaderType.charAt(0).toUpperCase() + item.loaderType.slice(1)}`;
    }

    // 3. Tag / category affinity
    let bestTag = null;
    let bestTagWeight = 0;
    for (const tag of item.tags) {
      const w = profile.tagWeights?.[tag] || 0;
      if (w > bestTagWeight) {
        bestTagWeight = w;
        bestTag = tag;
      }
    }
    if (bestTag && bestTagWeight > 0) {
      score += Math.min(15, bestTagWeight * 4);
      if (bestTagWeight >= 1.5) {
        topReason = `Matches ${bestTag.charAt(0).toUpperCase() + bestTag.slice(1)}`;
      }
    }

    // 4. Verified / Auto-Synced convenience bonus
    if (item.official) score += 12;
    if (item.useHttps) score += 4;
    if (item.tags.includes('synced') || item.modCount > 0) {
      score += 6;
      if (!saved && topReason === 'Community World') {
        topReason = 'Auto-Synced Pack';
      }
    }

    results.push({
      ...item,
      isSaved: Boolean(saved),
      localScore: Math.round(score),
      reasonChip: topReason,
    });
  }

  results.sort((a, b) => b.localScore - a.localScore || a.name.localeCompare(b.name));
  return results;
}

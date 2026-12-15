export type TabId =
  | 'stats'
  | 'console'
  | 'mods'
  | 'files'
  | 'players'
  | 'backups'
  | 'world'
  | 'settings';

export interface ServerInstance {
  id: string;
  name: string;
  slug?: string;
  subdomain?: string;
  mcVersion: string;
  minecraftVersion?: string;
  loaderType: string;
  loaderVersion?: string;
  modLoader?: { type?: string; version?: string };
  running: boolean;
  booting?: boolean;
  booted?: boolean;
  stopping?: boolean;
  stoppingReason?: string;
  playerCount?: number;
  maxPlayers?: number;
  onlinePlayers?: string[];
  idleRemainingSeconds?: number;
  idleShutdownEnabled?: boolean;
  idleShutdownMinutes?: number;
  autoStart?: boolean;
  ramAuto?: boolean;
  ramGB?: number;
  extraJvmArgs?: string;
  javaArgs?: string;
  externalPort?: number | null;
  joinGateMode?: string;
  publicAddress?: string;
  backupFrequency?: string;
  backupTime?: string;
  backupRetention?: number;
  eulaAccepted?: boolean;
  crashed?: boolean;
}

export interface StatsHistoryPoint {
  timestamp?: number;
  systemCpuLoad?: number;
  processCpuLoad?: number;
  usedMemoryBytes?: number;
  maxMemoryBytes?: number;
  tps?: number | null;
  mspt?: number | null;
  pingLatencyMs?: number | null;
}

export interface SystemStats {
  activeInstanceId?: string;
  systemCpuLoad?: number;
  processCpuLoad?: number;
  hostTotalMemoryBytes?: number;
  hostUsedMemoryBytes?: number;
  usedMemoryBytes?: number;
  maxMemoryBytes?: number;
  diskTotalBytes?: number;
  diskUsedBytes?: number;
  diskFreeBytes?: number;
  uptimeSeconds?: number;
  tps?: number | null;
  mspt?: number | null;
  pingLatencyMs?: number | null;
  tpsHistory?: number[];
  msptHistory?: number[];
  history?: StatsHistoryPoint[];
}

export interface ModEntry {
  filename: string;
  name?: string;
  version?: string;
  loader?: string;
  loaders?: string[];
  mcVersions?: string[];
  side?: 'both' | 'client' | 'server' | string;
  enabled?: boolean;
  size?: number;
  sizeBytes?: number;
  iconUrl?: string;
  description?: string;
  source?: string;
  projectId?: string;
  compatible?: boolean;
}

export interface SearchModResult {
  projectId?: string;
  id?: string;
  slug?: string;
  title: string;
  description?: string;
  author?: string;
  iconUrl?: string;
  downloads?: number;
  loaders?: string[];
  categories?: string[];
  provider?: 'modrinth' | 'curseforge';
  versions?: Array<{ id: string; name?: string; versionNumber?: string; gameVersions?: string[]; loaders?: string[] }>;
}

export interface PackEntry {
  filename: string;
  name?: string;
  size?: number;
  sizeBytes?: number;
  enabled?: boolean;
  iconUrl?: string;
}

export interface FileEntry {
  name: string;
  path: string;
  isDir: boolean;
  size?: number;
  modified?: number | string | null;
  synced?: boolean;
  isSyncedConfig?: boolean;
  is_synced_config?: boolean;
}

export interface PlayerEntry {
  name: string;
  uuid?: string;
  reason?: string;
  created?: string;
  lastSeen?: string | number;
  online?: boolean;
}

export interface BackupEntry {
  id: string;
  filename?: string;
  timestamp: number | string;
  sizeBytes?: number;
  size?: number;
  type?: string;
  logs?: string[];
}

export interface ServerBranding {
  hasIcon: boolean;
  hasBanner: boolean;
  bannerIsAnimated: boolean;
  iconSha1?: string;
  bannerSha1?: string;
  iconUrl: string | null;
  bannerUrl: string | null;
  loading: boolean;
}

export interface CrashAnalysis {
  summary?: string;
  cause?: string;
  recommendation?: string;
  fixAction?: string;
  fixLabel?: string;
  offendingMod?: string;
  sanitizedLog?: string;
  timestamp?: string | number;
}

export interface UserProfile {
  username: string;
  icon?: string;
  totpEnabled?: boolean;
}

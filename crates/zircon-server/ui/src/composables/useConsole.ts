import { ref } from 'vue';
import { getToken } from './useApi';

const consoleLines = ref<string[]>([]);
const currentConsoleInstanceId = ref<string | null>(null);
const connected = ref<boolean>(false);
let consoleWs: WebSocket | null = null;
let onCrashDetectedCallback: (() => void) | null = null;

export function setOnCrashDetected(cb: () => void) {
  onCrashDetectedCallback = cb;
}

export function connectConsole(instanceId: string | null) {
  if (
    consoleWs &&
    currentConsoleInstanceId.value === instanceId &&
    (consoleWs.readyState === WebSocket.OPEN || consoleWs.readyState === WebSocket.CONNECTING)
  ) {
    return;
  }

  disconnectConsole();
  currentConsoleInstanceId.value = instanceId;
  consoleLines.value = [];

  const proto = location.protocol === 'https:' ? 'wss' : 'ws';
  const url = instanceId
    ? `${proto}://${location.host}/api/instances/${encodeURIComponent(instanceId)}/console`
    : `${proto}://${location.host}/api/console`;

  const ws = new WebSocket(url);
  consoleWs = ws;

  ws.onopen = () => {
    connected.value = true;
    const token = getToken();
    if (token) ws.send(`AUTH ${token}`);
  };

  ws.onmessage = (ev) => {
    if (ev.data === '__CLEAR__') {
      consoleLines.value = [];
      return;
    }
    const line = String(ev.data ?? '');
    consoleLines.value.push(line);
    if (consoleLines.value.length > 1000) {
      consoleLines.value.shift();
    }
    if (
      line.includes('server:crashed') ||
      line.includes('exited unexpectedly') ||
      line.includes('---- Minecraft Crash Report ----') ||
      line.includes('ModResolutionException') ||
      line.includes('ModLoadingIssue') ||
      line.includes('MissingMandatoryDependenciesException')
    ) {
      onCrashDetectedCallback?.();
    }
  };

  ws.onclose = () => {
    if (currentConsoleInstanceId.value === instanceId) {
      connected.value = false;
      consoleWs = null;
    }
  };
}

export function disconnectConsole() {
  if (consoleWs) {
    consoleWs.onclose = null;
    consoleWs.close();
    consoleWs = null;
  }
  connected.value = false;
}

export function sendConsoleCommand(cmd: string): boolean {
  const trimmed = cmd.trim();
  if (!trimmed || !consoleWs || consoleWs.readyState !== WebSocket.OPEN) return false;
  consoleWs.send(trimmed);
  return true;
}

export function clearConsole() {
  if (consoleWs && consoleWs.readyState === WebSocket.OPEN) {
    consoleWs.send('__CLEAR__');
  } else {
    consoleLines.value = [];
  }
}

export function consoleColor(line: string): string {
  if (!line) return 'text-slate-400';
  if (
    line.includes('[ERROR]') ||
    line.includes('ERROR') ||
    line.includes('Exception') ||
    line.includes('Error:')
  ) {
    return 'log-error';
  }
  if (line.includes('[WARN]') || line.includes('WARN')) return 'log-warn';
  if (line.includes('[INFO]') || line.includes('INFO')) return 'log-info';
  if (line.includes('[wrapper]') || line.startsWith('/') || line.includes('issued server command:')) {
    return 'log-cmd';
  }
  if (line.includes('<') && line.includes('>')) return 'log-chat';
  return 'text-slate-300';
}

export function useConsole() {
  return {
    consoleLines,
    currentConsoleInstanceId,
    connected,
    connectConsole,
    disconnectConsole,
    sendConsoleCommand,
    clearConsole,
    consoleColor,
    setOnCrashDetected,
  };
}

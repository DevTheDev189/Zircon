import { ref } from 'vue';

export interface AlertItem {
  id: number;
  kind: 'alert' | 'confirm' | 'prompt';
  type: 'info' | 'success' | 'error';
  title: string;
  subtitle: string;
  message: string;
  buttonText: string;
  cancelText: string;
  defaultValue?: string;
  resolve: (value: unknown) => void;
}

const currentDialog = ref<AlertItem | null>(null);
const queue: AlertItem[] = [];
let nextId = 1;

function detectCategory(msg: string): { type: 'info' | 'success' | 'error'; title: string; subtitle: string } {
  if (/failed|error|cannot|could not|rejected|invalid|denied|exception/i.test(msg)) {
    return { type: 'error', title: 'Action Failed', subtitle: 'Zircon Error Alert' };
  }
  if (/please enter|required|missing|must be/i.test(msg)) {
    return { type: 'error', title: 'Action Required', subtitle: 'Validation Notice' };
  }
  if (/success|saved|deployed|restored|updated|completed|enabled|applied|created/i.test(msg)) {
    return { type: 'success', title: 'Action Completed', subtitle: 'Zircon Success' };
  }
  return { type: 'info', title: 'System Notice', subtitle: 'Zircon System Alert' };
}

function pumpQueue() {
  if (currentDialog.value || queue.length === 0) return;
  currentDialog.value = queue.shift() || null;
}

export function showAlert(
  message: string,
  options?: { type?: 'info' | 'success' | 'error'; title?: string; subtitle?: string; buttonText?: string }
): Promise<boolean> {
  return new Promise((resolve) => {
    const detected = detectCategory(message);
    queue.push({
      id: nextId++,
      kind: 'alert',
      type: options?.type ?? detected.type,
      title: options?.title ?? detected.title,
      subtitle: options?.subtitle ?? detected.subtitle,
      message,
      buttonText: options?.buttonText ?? 'Understood',
      cancelText: 'Cancel',
      resolve: (v) => resolve(Boolean(v)),
    });
    pumpQueue();
  });
}

export function showConfirm(
  message: string,
  title = 'Confirm Action',
  buttonText = 'Confirm'
): Promise<boolean> {
  return new Promise((resolve) => {
    queue.push({
      id: nextId++,
      kind: 'confirm',
      type: 'info',
      title,
      subtitle: 'Confirmation Required',
      message,
      buttonText,
      cancelText: 'Cancel',
      resolve: (v) => resolve(Boolean(v)),
    });
    pumpQueue();
  });
}

export function showPrompt(
  message: string,
  defaultValue = '',
  title = 'Input Required',
  buttonText = 'Submit'
): Promise<string | null> {
  return new Promise((resolve) => {
    queue.push({
      id: nextId++,
      kind: 'prompt',
      type: 'info',
      title,
      subtitle: 'Input Required',
      message,
      buttonText,
      cancelText: 'Cancel',
      defaultValue,
      resolve: (v) => resolve(typeof v === 'string' ? v : null),
    });
    pumpQueue();
  });
}

export function resolveDialog(result: unknown) {
  const active = currentDialog.value;
  if (!active) return;
  currentDialog.value = null;
  active.resolve(result);
  pumpQueue();
}

export function useAlerts() {
  return {
    currentDialog,
    showAlert,
    showConfirm,
    showPrompt,
    resolveDialog,
  };
}

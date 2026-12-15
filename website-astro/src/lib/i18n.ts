import fs from 'node:fs';
import path from 'node:path';

export interface LocaleInfo {
  code: string;
  hreflang: string;
  label: string;
  dir: 'ltr' | 'rtl';
}

export const LOCALES: LocaleInfo[] = [
  { code: 'en', hreflang: 'en', label: 'English', dir: 'ltr' },
  { code: 'es', hreflang: 'es', label: 'Español', dir: 'ltr' },
  { code: 'pt-br', hreflang: 'pt-BR', label: 'Português (BR)', dir: 'ltr' },
  { code: 'pt-pt', hreflang: 'pt-PT', label: 'Português (PT)', dir: 'ltr' },
  { code: 'de', hreflang: 'de', label: 'Deutsch', dir: 'ltr' },
  { code: 'fr', hreflang: 'fr', label: 'Français', dir: 'ltr' },
  { code: 'it', hreflang: 'it', label: 'Italiano', dir: 'ltr' },
  { code: 'ru', hreflang: 'ru', label: 'Русский', dir: 'ltr' },
  { code: 'pl', hreflang: 'pl', label: 'Polski', dir: 'ltr' },
  { code: 'nl', hreflang: 'nl', label: 'Nederlands', dir: 'ltr' },
  { code: 'tr', hreflang: 'tr', label: 'Türkçe', dir: 'ltr' },
  { code: 'sv', hreflang: 'sv', label: 'Svenska', dir: 'ltr' },
  { code: 'uk', hreflang: 'uk', label: 'Українська', dir: 'ltr' },
  { code: 'cs', hreflang: 'cs', label: 'Čeština', dir: 'ltr' },
  { code: 'fi', hreflang: 'fi', label: 'Suomi', dir: 'ltr' },
  { code: 'da', hreflang: 'da', label: 'Dansk', dir: 'ltr' },
  { code: 'no', hreflang: 'no', label: 'Norsk', dir: 'ltr' },
  { code: 'hu', hreflang: 'hu', label: 'Magyar', dir: 'ltr' },
  { code: 'ro', hreflang: 'ro', label: 'Română', dir: 'ltr' },
  { code: 'el', hreflang: 'el', label: 'Ελληνικά', dir: 'ltr' },
  { code: 'bg', hreflang: 'bg', label: 'Български', dir: 'ltr' },
  { code: 'sk', hreflang: 'sk', label: 'Slovenčina', dir: 'ltr' },
  { code: 'hr', hreflang: 'hr', label: 'Hrvatski', dir: 'ltr' },
  { code: 'sr', hreflang: 'sr', label: 'Српски', dir: 'ltr' },
  { code: 'sl', hreflang: 'sl', label: 'Slovenščina', dir: 'ltr' },
  { code: 'lt', hreflang: 'lt', label: 'Lietuvių', dir: 'ltr' },
  { code: 'lv', hreflang: 'lv', label: 'Latviešu', dir: 'ltr' },
  { code: 'et', hreflang: 'et', label: 'Eesti', dir: 'ltr' },
  { code: 'zh-cn', hreflang: 'zh-CN', label: '简体中文', dir: 'ltr' },
  { code: 'zh-tw', hreflang: 'zh-TW', label: '繁體中文', dir: 'ltr' },
  { code: 'ja', hreflang: 'ja', label: '日本語', dir: 'ltr' },
  { code: 'ko', hreflang: 'ko', label: '한국어', dir: 'ltr' },
  { code: 'id', hreflang: 'id', label: 'Bahasa Indonesia', dir: 'ltr' },
  { code: 'vi', hreflang: 'vi', label: 'Tiếng Việt', dir: 'ltr' },
  { code: 'th', hreflang: 'th', label: 'ไทย', dir: 'ltr' },
  { code: 'ms', hreflang: 'ms', label: 'Bahasa Melayu', dir: 'ltr' },
  { code: 'fil', hreflang: 'fil', label: 'Filipino', dir: 'ltr' },
  { code: 'hi', hreflang: 'hi', label: 'हिन्दी', dir: 'ltr' },
  { code: 'ar', hreflang: 'ar', label: 'العربية', dir: 'rtl' },
  { code: 'he', hreflang: 'he', label: 'עברית', dir: 'rtl' },
  { code: 'fa', hreflang: 'fa', label: 'فارسی', dir: 'rtl' },
];

export const ZIRCON_VERSION = '0.9.8';

export function getLocaleStaticPaths() {
  return [
    { params: { locale: undefined } },
    ...LOCALES.filter((l) => l.code !== 'en').map((l) => ({ params: { locale: l.code } })),
  ];
}

export function resolveLocale(param?: string): LocaleInfo {
  const code = (param || 'en').toLowerCase();
  return LOCALES.find((l) => l.code === code) ?? LOCALES[0];
}

const dictCache = new Map<string, Record<string, Record<string, string>>>();

export function loadLocaleDict(code: string): Record<string, Record<string, string>> {
  if (dictCache.has(code)) return dictCache.get(code)!;
  const localesDir = path.resolve(process.cwd(), '../website/locales');
  const filePath = path.join(localesDir, `${code}.json`);
  const fallbackPath = path.join(localesDir, 'en.json');
  let parsed: Record<string, Record<string, string>> = {};
  try {
    const target = fs.existsSync(filePath) ? filePath : fallbackPath;
    parsed = JSON.parse(fs.readFileSync(target, 'utf-8')) as Record<string, Record<string, string>>;
  } catch {
    parsed = {};
  }
  dictCache.set(code, parsed);
  return parsed;
}

export function t(
  dict: Record<string, Record<string, string>>,
  page: string,
  key: string,
  fallback = ''
): string {
  return dict[page]?.[key] ?? dict['index']?.[key] ?? fallback;
}

export function pageHref(localeCode: string, page: string): string {
  const prefix = localeCode === 'en' ? '' : `/${localeCode}`;
  if (page === 'index' || page === '') return `${prefix}/`;
  return `${prefix}/${page}.html`;
}

export function imgHref(localeCode: string, filename: string): string {
  if (localeCode !== 'en') {
    const localized = path.resolve(process.cwd(), 'public/assets/img/locales', localeCode, filename);
    if (fs.existsSync(localized)) {
      return `/assets/img/locales/${localeCode}/${filename}`;
    }
  }
  return `/assets/img/${filename}`;
}

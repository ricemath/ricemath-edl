// Helper for Node: settings from a file. Excel has no files; this file is not part of the Excel bundle.
import { readFileSync } from 'node:fs';
import { settingsFromEnvText, settingsFromYaml } from './runtime.ts';

/** Applies a `.yml` file, or a `.env` file (name ends with `.env`), to the default settings. */
export function settingsFromFile(path: string): number {
  const text = readFileSync(path, 'utf8');
  return path.endsWith('.env') ? settingsFromEnvText(text, path) : settingsFromYaml(text, path);
}

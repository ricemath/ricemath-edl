// Flat config. Needs eslint 9 and typescript-eslint, which the gate requires (see tools/gate.sh).
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { homedir } from 'node:os';

const prefix = process.env.RICEMATH_JS_TOOLS || resolve(homedir(), '.local/share/ricemath-js-tools');
const tseslint = createRequire(resolve(prefix, 'package.json'))('typescript-eslint');

export default tseslint.config(
  { ignores: ['generated/**'] },
  ...tseslint.configs.strict,
  { rules: { '@typescript-eslint/no-explicit-any': 'error', '@typescript-eslint/no-non-null-assertion': 'off', 'no-var': 'error', 'prefer-const': 'error' } },
);

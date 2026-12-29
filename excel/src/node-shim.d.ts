// The small part of Node that the package and its tests use, so that no @types package is needed.
declare module 'node:fs' {
  export function readFileSync(path: string): Uint8Array;
  export function readFileSync(path: string, encoding: 'utf8'): string;
  export function writeFileSync(path: string, data: string): void;
}
declare module 'node:os' {
  export function tmpdir(): string;
}
declare module 'node:assert/strict' {
  const assert: {
    (value: unknown, message?: string): asserts value;
    ok(value: unknown, message?: string): asserts value;
    equal(a: unknown, b: unknown, message?: string): void;
    deepEqual(a: unknown, b: unknown, message?: string): void;
    throws(fn: () => unknown, check?: (e: unknown) => boolean, message?: string): void;
  };
  export default assert;
}
declare const process: { argv: string[]; env: Record<string, string | undefined> };

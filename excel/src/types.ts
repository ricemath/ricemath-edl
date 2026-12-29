/** One Excel function family, written by tools/gen_excel.py from the C header. */
export interface Spec {
  id: string;
  module: 'entry' | 'heating' | 'plasma' | 'parachute';
  fn: string;
  args: string[];
  out: 'number' | 'boolean';
  u: boolean;
  propagate: string | null;
  plead: string | null;
  settings: boolean;
  describe: string;
}

/** A value of a cell. */
export type Cell = number | string | boolean | null | undefined;
/** An argument of a custom function: a cell or a range. */
export type Arg = Cell | Cell[][];
/** A result of a custom function. */
export type Result = number | string | boolean | (number | string | boolean)[][];

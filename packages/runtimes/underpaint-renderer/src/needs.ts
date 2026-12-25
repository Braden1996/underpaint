// Written by `sgt sync` from "needs" in this unit's sergeant.jsonc. Do not edit.

declare const process: { env: { readonly SGT_URL_UNDERPAINT_CLI?: string | undefined } };

const address = (unit: string, value: string | undefined): string => {
  if (value === undefined || value === "") {
    throw new Error(`the address of \`${unit}\` is not set: start this unit with \`sgt run\``);
  }
  return value;
};

/** Where `underpaint_cli` answers. */
export const underpaintCli = (): string => address("underpaint_cli", process.env.SGT_URL_UNDERPAINT_CLI);

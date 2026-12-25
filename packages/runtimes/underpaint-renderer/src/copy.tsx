import { Button } from "@underpaint/design";
import { type ReactElement, useState } from "react";
import { begin } from "./begin.ts";

/** Puts words where they can be pasted. A page inside another page may not have the right to, and says so. */
export const copy = async (words: string | Promise<string>): Promise<boolean> => {
  try {
    await navigator.clipboard.writeText(await words);
    return true;
  } catch {
    return false;
  }
};

interface Props {
  /** The words, or how to get them. */
  text: string | (() => Promise<string>);
  label?: string;
}

export const Copy = ({ text, label = "Copy" }: Props): ReactElement => {
  const [done, finish] = useState<boolean>();
  const press = async (): Promise<void> => {
    finish(await copy(typeof text === "string" ? text : text()));
    setTimeout(finish, 1500);
  };
  return (
    <Button
      small
      icon={done === true ? "check" : "copy"}
      onClick={() => {
        begin(press());
      }}
    >
      {done === undefined ? label : done ? "Copied" : "This page may not copy"}
    </Button>
  );
};

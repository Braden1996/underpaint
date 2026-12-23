import { Dialog } from "@base-ui/react/dialog";
import * as stylex from "@stylexjs/stylex";
import { type KeyboardEvent, type ReactElement, type ReactNode, useEffect, useRef, useState } from "react";

import { Icon } from "../icons/icon.tsx";
import { color, control, corner, leading, media, size, space } from "../tokens.stylex.ts";
import { Adornment } from "./adornment.tsx";
import { surface } from "./surface.ts";

const styles = stylex.create({
  back: { position: "fixed", inset: 0, zIndex: 40, backgroundColor: "rgb(0 0 0 / 0.3)" },
  box: {
    position: "fixed",
    zIndex: 41,
    top: "14vh",
    left: "50%",
    translate: "-50% 0",
    width: "min(640px, calc(100vw - 24px))",
    padding: 0,
    overflow: "hidden",
  },
  field: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    height: "52px",
    paddingInline: space.s16,
    color: color.quiet,
    borderBottomWidth: "0.5px",
    borderBottomStyle: "solid",
    borderBottomColor: color.edge,
  },
  input: {
    flex: "1",
    padding: 0,
    borderWidth: 0,
    outline: "none",
    backgroundColor: "transparent",
    color: color.ink,
    fontFamily: "inherit",
    fontSize: { default: size.read, [media.finger]: "16px" },
    lineHeight: leading.read,
    "::placeholder": { color: color.quiet },
  },
  list: { maxHeight: "min(380px, 56vh)", overflowY: "auto", padding: space.s6 },
  group: {
    paddingInline: space.s8,
    paddingTop: space.s8,
    paddingBottom: space.s4,
    fontSize: size.small,
    lineHeight: leading.small,
    fontWeight: 500,
    color: color.quiet,
  },
  item: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    minHeight: { default: "36px", [media.finger]: control.finger },
    paddingInline: space.s8,
    borderRadius: corner.row,
    fontSize: size.text,
    lineHeight: leading.text,
    color: color.body,
    cursor: "default",
  },
  on: { backgroundColor: color.chosen, color: color.ink },
  lead: { display: "grid", color: color.quiet },
  words: { flex: "1", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" },
  trail: { flex: "none", color: color.quiet },
  none: { padding: space.s16, color: color.quiet, fontSize: size.text, lineHeight: leading.text },
});

export interface Found {
  id: string;
  group: string;
  label: string;
  lead?: ReactNode;
  trail?: ReactNode;
  run: () => void;
}

interface Props {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  hint: string;
  items: readonly Found[];
}

/** Every word that was typed is somewhere in the name. */
const fits = (item: Found, words: readonly string[]): boolean => {
  const text = `${item.group} ${item.label}`.toLowerCase();
  return words.every((word) => text.includes(word));
};

/** Goes to anything by typing a part of its name. */
export const Finder = ({ open, onOpenChange, hint, items }: Props): ReactElement => (
  <Dialog.Root open={open} onOpenChange={onOpenChange}>
    <Dialog.Portal>
      <Dialog.Backdrop {...stylex.props(styles.back)} />
      <Dialog.Popup aria-label={hint} {...stylex.props(surface.popup, styles.box)}>
        <Search
          hint={hint}
          items={items}
          done={() => {
            onOpenChange(false);
          }}
        />
      </Dialog.Popup>
    </Dialog.Portal>
  </Dialog.Root>
);

const Search = ({ hint, items, done }: Pick<Props, "hint" | "items"> & { done: () => void }): ReactElement => {
  const [typed, type] = useState("");
  const [at, go] = useState(0);
  const list = useRef<HTMLDivElement>(null);
  const words = typed.toLowerCase().split(/\s+/u).filter(Boolean);
  const found = items.filter((item) => fits(item, words));
  useEffect(() => {
    list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  }, [at]);
  const run = (item: Found | undefined): void => {
    if (!item) return;
    done();
    item.run();
  };
  const press = (event: KeyboardEvent): void => {
    if (event.key === "ArrowDown") go(Math.min(found.length - 1, at + 1));
    else if (event.key === "ArrowUp") go(Math.max(0, at - 1));
    else if (event.key === "Enter") run(found[at]);
    else return;
    event.preventDefault();
  };
  return (
    <>
      <div {...stylex.props(styles.field)}>
        <Icon name="search" />
        <input
          role="combobox"
          aria-expanded="true"
          aria-controls="found"
          aria-activedescendant={found[at] ? `found-${found[at].id}` : undefined}
          aria-label={hint}
          placeholder={hint}
          value={typed}
          onChange={(event) => {
            type(event.target.value);
            go(0);
          }}
          onKeyDown={press}
          {...stylex.props(styles.input)}
        />
      </div>
      <div ref={list} id="found" role="listbox" aria-label="Found" {...stylex.props(styles.list)}>
        {found.map((item, index) => (
          <div key={item.id} role="presentation">
            {item.group === found[index - 1]?.group ? undefined : (
              <div role="presentation" {...stylex.props(styles.group)}>
                {item.group}
              </div>
            )}
            <div
              id={`found-${item.id}`}
              role="option"
              tabIndex={-1}
              aria-selected={index === at}
              onPointerMove={() => {
                go(index);
              }}
              onClick={() => {
                run(item);
              }}
              onKeyDown={press}
              {...stylex.props(styles.item, index === at && styles.on)}
            >
              <span {...stylex.props(styles.lead)}>
                <Adornment room={20}>{item.lead}</Adornment>
              </span>
              <span {...stylex.props(styles.words)}>{item.label}</span>
              <span {...stylex.props(styles.trail)}>{item.trail}</span>
            </div>
          </div>
        ))}
        {found.length === 0 ? <div {...stylex.props(styles.none)}>Nothing has that name</div> : undefined}
      </div>
    </>
  );
};

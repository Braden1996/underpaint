import { Popover } from "@base-ui/react/popover";
import * as stylex from "@stylexjs/stylex";
import {
  createContext,
  type ReactElement,
  type ReactNode,
  use,
  useCallback,
  useId,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";

import { color, control, corner, media, motion, size, space } from "../tokens.stylex.ts";
import { type Adorned, Adornment } from "./adornment.tsx";
import { IconButton } from "./button.tsx";
import { type Found, Search } from "./search.tsx";
import { type Asks, share } from "../share.ts";
import { surface } from "./surface.ts";
import { Arrow } from "./tree.tsx";

/** Pixels between two rows. */
const GAP = 1;
/** Pixels over and under the rows of an open group. */
const AROUND = 14;

const styles = stylex.create({
  root: { display: "flex", flexDirection: "column", height: "100%" },
  head: {
    display: "flex",
    alignItems: "center",
    gap: space.s2,
    flex: "none",
    height: control.bar,
    paddingInline: space.s12,
    /** A Mac puts the buttons of the window here, until it fills the whole screen. */
    paddingLeft: { default: space.s12, ":is([data-system=macos]:not([data-full]) *)": "84px" },
  },
  lists: {
    display: "flex",
    flexDirection: "column",
    flex: "1",
    minHeight: 0,
    paddingInline: space.s12,
    paddingBottom: space.s8,
    /** Only a very low window needs it: every open group keeps three rows. */
    overflowY: "auto",
    scrollbarWidth: "none",
  },
  foot: {
    display: "flex",
    alignItems: "center",
    gap: space.s6,
    flex: "none",
    minHeight: "36px",
    paddingInline: space.s12,
  },
  links: { display: "flex", flexDirection: "column", flex: "none", gap: "1px" },
  apart: { paddingBottom: space.s12 },
  rest: { flex: "1 1 0" },
  /** Folded groups stand close together, like the rows of one list. */
  group: { flex: "none" },
  title: { position: "relative", display: "flex", alignItems: "center", marginTop: "1px" },
  name: {
    display: "inline-flex",
    alignItems: "center",
    gap: space.s6,
    flex: "1",
    height: { default: control.row, [media.finger]: control.finger },
    paddingInline: space.s8,
    borderRadius: corner.row,
    fontSize: size.small,
    fontWeight: 500,
    color: { default: color.quiet, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
    outlineColor: color.accent,
    outlineOffset: "-2px",
  },
  arrow: { color: color.faint },
  count: { fontWeight: 450, color: color.faint, fontVariantNumeric: "tabular-nums" },
  /** It comes with the pointer, and stays while its window is open. */
  all: {
    position: "absolute",
    right: space.s4,
    opacity: { default: 0, ":is(h2:hover > *, :focus-within)": 1, [media.finger]: 1 },
    transitionProperty: "opacity",
    transitionDuration: motion.leave,
  },
  seen: { opacity: 1 },
  panel: { paddingTop: space.s2, paddingBottom: space.s12 },
  box: {
    overflowY: "auto",
    overscrollBehavior: "contain",
    scrollbarWidth: "none",
    transitionProperty: "height",
    transitionDuration: { default: motion.leave, [media.still]: "0ms" },
    transitionTimingFunction: motion.out,
  },
  high: (height: number) => ({ height: `${height}px` }),
  more: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    width: "100%",
    height: { default: control.row, [media.finger]: control.finger },
    marginTop: "1px",
    paddingLeft: space.s6,
    borderRadius: corner.row,
    fontSize: size.text,
    fontWeight: 450,
    color: { default: color.faint, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
    outlineColor: color.accent,
    outlineOffset: "-2px",
  },
  window: { width: "300px", overflow: "hidden" },
});

/** What is at the left of every page: a head, lists that scroll, and a foot. */
export const Root = ({ label, children }: { label: string; children: ReactNode }): ReactElement => (
  <nav aria-label={label} {...stylex.props(styles.root)}>
    {children}
  </nav>
);

export const Head = ({ children }: { children: ReactNode }): ReactElement => (
  <div data-tauri-drag-region="deep" {...stylex.props(styles.head)}>
    {children}
  </div>
);

interface Shared {
  /** How high a row is, in pixels. */
  row: number;
  /** How many rows each group has, by its id. */
  given: ReadonlyMap<string, number>;
  ask: (id: string, asks: Asks) => void;
}

const Sharing = createContext<Shared>({ row: 28, given: new Map<string, number>(), ask: () => undefined });

/** The lists, which share the height that there is. */
export const Lists = ({ children }: { children: ReactNode }): ReactElement => {
  const box = useRef<HTMLDivElement>(null);
  const rest = useRef<HTMLSpanElement>(null);
  const [row] = useState(() => (matchMedia("(pointer: coarse)").matches ? 44 : 28));
  const [asked, put] = useState<ReadonlyMap<string, Asks>>(new Map<string, Asks>());
  const [room, find] = useState(0);
  const ask = useCallback((id: string, asks: Asks) => {
    put((now) => {
      const old = now.get(id);
      return old?.rows === asks.rows && old.weight === asks.weight ? now : new Map(now).set(id, asks);
    });
  }, []);
  const shared = useMemo(() => {
    const open = [...asked.values()].filter(({ rows }) => rows > 0).length;
    const all = share(Math.floor((room + open * GAP) / (row + GAP)), [...asked.values()]);
    return { row, ask, given: new Map([...asked.keys()].map((id, index) => [id, all.at(index) ?? 0])) };
  }, [asked, room, row, ask]);
  useLayoutEffect(() => {
    const { current: place } = box;
    if (!place) return undefined;
    // What the rows have now, and what is free, or what is too much.
    const measure = (): void => {
      const panels = [...place.querySelectorAll<HTMLElement>("[data-panel]")];
      const used = panels.reduce((sum, panel) => sum + Math.max(0, panel.offsetHeight - AROUND), 0);
      find(used + (rest.current?.offsetHeight ?? 0) - (place.scrollHeight - place.clientHeight));
    };
    measure();
    const sizes = new ResizeObserver(measure);
    sizes.observe(place);
    return () => {
      sizes.disconnect();
    };
  }, [shared]);
  return (
    <Sharing value={shared}>
      <div ref={box} {...stylex.props(styles.lists)}>
        {children}
        <span ref={rest} {...stylex.props(styles.rest)} />
      </div>
    </Sharing>
  );
};

export const Foot = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.foot)}>{children}</div>
);

/** Rows without a name above them. */
export const Links = ({ apart = false, children }: { apart?: boolean; children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.links, apart && styles.apart)}>{children}</div>
);

interface GroupProps {
  title: string;
  /** What is in it. */
  icon?: Adorned;
  count?: number;
  /** Whether its rows are in sight at first. */
  open?: boolean;
  /** How much more of the height it gets than another group, when there is not enough for all. */
  weight?: number;
  /** Everything in it, for the window that shows all of it at once. It is asked only when that opens. */
  all: () => readonly Found[];
  children: ReactNode;
}

/**
 * Rows under a name that folds them away. The open groups share the height of the sidebar. A group that does not get enough
 * shows as many whole rows as it can, says how many more there are, and opens all of them beside the sidebar, with a search.
 */
export const Group = (props: GroupProps): ReactElement => {
  const { title, icon, count, open: first = true, weight = 1, all, children } = props;
  const [open, fold] = useState(first);
  const [looking, look] = useState(false);
  const id = useId();
  const head = useRef<HTMLHeadingElement>(null);
  const { row, given, ask } = use(Sharing);
  const inside = useRef<HTMLDivElement>(null);
  const [rows, tally] = useState(0);
  useLayoutEffect(() => {
    const { current: place } = inside;
    if (!place) return undefined;
    const sizes = new ResizeObserver(() => {
      tally(Math.round((place.offsetHeight + GAP) / (row + GAP)));
    });
    sizes.observe(place);
    return () => {
      sizes.disconnect();
    };
  }, [row]);
  useLayoutEffect(() => {
    ask(id, { rows: open ? rows : 0, weight });
  }, [ask, id, open, rows, weight]);
  const has = open ? (given.get(id) ?? 0) : 0;
  const isCut = has < rows;
  const shown = Math.max(0, isCut ? has - 1 : has);
  return (
    <section aria-label={title} {...stylex.props(styles.group)}>
      <h2 ref={head} {...stylex.props(styles.title)}>
        <button
          type="button"
          aria-expanded={open}
          aria-controls={id}
          onClick={() => {
            fold(!open);
          }}
          {...stylex.props(styles.name)}
        >
          {icon === undefined ? undefined : <Adornment room={16} of={icon} />}
          {title}
          {count === undefined ? undefined : <span {...stylex.props(styles.count)}>{count}</span>}
          <span {...stylex.props(styles.arrow)}>
            <Arrow open={open} />
          </span>
        </button>
        <span {...stylex.props(styles.all, looking && styles.seen)}>
          <IconButton
            icon="rows"
            label={`Find in ${title.toLowerCase()}`}
            small
            onClick={() => {
              look(true);
            }}
          />
        </span>
      </h2>
      <div id={id} data-panel inert={!open} {...stylex.props(open && styles.panel)}>
        <div
          onScrollEnd={({ currentTarget: box }) => {
            // It comes to rest on whole rows.
            const whole = Math.round(box.scrollTop / (row + GAP)) * (row + GAP);
            if (Math.abs(whole - box.scrollTop) > 1) box.scrollTo({ top: whole, behavior: "smooth" });
          }}
          {...stylex.props(styles.box, styles.high(Math.max(0, shown * (row + GAP) - GAP)))}
        >
          <div ref={inside}>{children}</div>
        </div>
        {open && isCut && has > 0 ? (
          <button
            type="button"
            onClick={() => {
              look(true);
            }}
            {...stylex.props(styles.more)}
          >
            <Adornment room={20} of="rows" />
            {`${rows - shown} more`}
          </button>
        ) : undefined}
      </div>
      <Popover.Root open={looking} onOpenChange={look}>
        <Popover.Portal>
          <Popover.Positioner
            anchor={head}
            side="right"
            align="start"
            sideOffset={12}
            collisionPadding={8}
            {...stylex.props(surface.above)}
          >
            <Popover.Popup aria-label={title} {...stylex.props(surface.popup, styles.window)}>
              <Search
                small
                hint={`Find in ${title.toLowerCase()}`}
                items={looking ? all() : []}
                done={() => {
                  look(false);
                }}
              />
            </Popover.Popup>
          </Popover.Positioner>
        </Popover.Portal>
      </Popover.Root>
    </section>
  );
};

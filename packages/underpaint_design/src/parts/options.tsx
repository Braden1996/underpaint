import { Checkbox } from "@base-ui/react/checkbox";
import { Popover } from "@base-ui/react/popover";
import { Switch as BaseSwitch } from "@base-ui/react/switch";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { color, control, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";
import { type Adorned, Adornment } from "./adornment.tsx";
import { Scroll } from "./scroll.tsx";
import { surface } from "./surface.ts";

const styles = stylex.create({
  sheet: {
    display: "flex",
    flexDirection: "column",
    width: "300px",
    maxHeight: "min(460px, var(--available-height))",
    overflow: "hidden",
  },
  inside: { padding: space.s6 },
  /** Words at the left and a few choices at the right. */
  line: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: space.s8,
    minHeight: control.item,
    paddingInline: space.s8,
    fontSize: size.small,
    color: color.quiet,
  },
  end: { fontSize: size.note, fontWeight: 450, fontVariantNumeric: "tabular-nums", color: color.quiet },
  row: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    flex: "1",
    minHeight: { default: control.item, [media.finger]: control.finger },
    paddingInline: space.s8,
    borderRadius: corner.row,
    fontSize: size.text,
    lineHeight: leading.text,
    fontWeight: 450,
    color: { default: color.body, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
    userSelect: "none",
  },
  lead: { display: "grid", marginLeft: "-2px", color: color.quiet },
  words: { display: "flex", alignItems: "center", gap: space.s8, flex: "1" },
  off: { color: { default: color.quiet, ":hover": color.ink } },
  switch: {
    position: "relative",
    flex: "none",
    width: "22px",
    height: "14px",
    borderRadius: corner.round,
    backgroundColor: { default: color.faint, ":is([data-checked])": color.accent },
    transitionProperty: "background-color",
    transitionDuration: motion.leave,
    outlineOffset: "2px",
    outlineColor: color.accent,
  },
  thumb: {
    position: "absolute",
    top: "2px",
    left: "2px",
    width: "10px",
    height: "10px",
    borderRadius: corner.round,
    backgroundColor: "#fff",
    boxShadow: "0 0.5px 1px rgb(0 0 0 / 0.3)",
    translate: { default: "0 0", ":is([data-checked])": "8px 0" },
    transitionProperty: "translate",
    transitionDuration: { default: motion.leave, [media.still]: "0ms" },
  },
  box: {
    display: "grid",
    placeItems: "center",
    flex: "none",
    width: "14px",
    height: "14px",
    borderRadius: corner.small,
    color: color.onAccent,
    backgroundColor: { default: "transparent", ":is([data-checked])": color.accent },
    boxShadow: {
      default: `inset 0 0 0 1px ${color.faint}`,
      ":is([data-checked])": `inset 0 0 0 1px ${color.accent}`,
    },
    transitionProperty: "background-color, box-shadow",
    transitionDuration: motion.leave,
    outlineOffset: "2px",
    outlineColor: color.accent,
  },
  rule: { height: "0.5px", marginBlock: space.s6, marginInline: "-6px", backgroundColor: color.edge },
});

export const Root = Popover.Root;

export const Trigger = ({ render }: { render: ReactElement }): ReactElement => <Popover.Trigger render={render} />;

/** A sheet of settings that stays while they are changed. */
export const Content = ({ children }: { children: ReactNode }): ReactElement => (
  <Popover.Portal>
    <Popover.Positioner sideOffset={6} collisionPadding={8} align="end" {...stylex.props(surface.above)}>
      <Popover.Popup {...stylex.props(surface.popup, styles.sheet)}>
        <Scroll over="float">
          <div {...stylex.props(styles.inside)}>{children}</div>
        </Scroll>
      </Popover.Popup>
    </Popover.Positioner>
  </Popover.Portal>
);

interface SettingProps {
  on: boolean;
  onChange: (on: boolean) => void;
  children: ReactNode;
}

/** A setting that counts at once. */
export const Switch = ({
  icon,
  end,
  on,
  onChange,
  children,
}: SettingProps & { icon: Adorned; end?: ReactNode }): ReactElement => (
  <label {...stylex.props(styles.row)}>
    <span {...stylex.props(styles.lead)}>
      <Adornment room={20} of={icon} />
    </span>
    <span {...stylex.props(styles.words)}>
      {children}
      {end}
    </span>
    <BaseSwitch.Root checked={on} onCheckedChange={onChange} {...stylex.props(styles.switch)}>
      <BaseSwitch.Thumb {...stylex.props(styles.thumb)} />
    </BaseSwitch.Root>
  </label>
);

/** One of several that may be on together. */
export const Check = ({
  on,
  onChange,
  lead,
  end,
  children,
}: SettingProps & { lead?: ReactNode; end?: ReactNode }): ReactElement => (
  <label {...stylex.props(styles.row, !on && styles.off)}>
    <Checkbox.Root checked={on} onCheckedChange={onChange} {...stylex.props(styles.box)}>
      <Checkbox.Indicator>
        <svg width={10} height={10} viewBox="0 0 10 10" fill="none" aria-hidden="true">
          <path
            d="M2 5.3 4.1 7.4 8 2.9"
            stroke="currentColor"
            strokeWidth={1.6}
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
      </Checkbox.Indicator>
    </Checkbox.Root>
    {lead === undefined ? undefined : <Adornment room={20}>{lead}</Adornment>}
    <span {...stylex.props(styles.words)}>{children}</span>
    <span {...stylex.props(styles.end)}>{end}</span>
  </label>
);

/** What one of a few choices is about, with the choices beside it. */
export const Line = ({ name, children }: { name: string; children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.line)}>
    {name}
    {children}
  </div>
);

export const Separator = (): ReactElement => <div {...stylex.props(styles.rule)} />;

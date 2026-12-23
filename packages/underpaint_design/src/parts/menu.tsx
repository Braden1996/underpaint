import { ContextMenu } from "@base-ui/react/context-menu";
import { Menu as Base } from "@base-ui/react/menu";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { color, control, corner, leading, media, size, space } from "../tokens.stylex.ts";
import { Hotkey } from "./hotkey.tsx";
import { surface } from "./surface.ts";

const styles = stylex.create({
  list: { minWidth: "184px", maxHeight: "var(--available-height)", overflowY: "auto", paddingBlock: space.s6 },
  /** The row is as wide as the menu, and its fill stands 6 pixels in from the edge. */
  item: {
    position: "relative",
    zIndex: 0,
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    minHeight: { default: control.item, [media.finger]: control.finger },
    paddingInline: "14px",
    fontSize: size.text,
    lineHeight: leading.text,
    fontWeight: 450,
    color: { default: color.body, ":is([data-highlighted])": color.ink },
    outline: "none",
    cursor: "default",
    userSelect: "none",
    "::before": {
      content: "''",
      position: "absolute",
      insetBlock: 0,
      insetInline: space.s6,
      zIndex: -1,
      borderRadius: corner.row,
    },
  },
  lit: {
    "::before": {
      backgroundColor: { default: "transparent", ":is([data-highlighted], [data-popup-open])": color.chosen },
    },
  },
  lead: { display: "grid", placeItems: "center", flex: "none", width: "16px", color: color.quiet },
  words: { flex: "1", whiteSpace: "nowrap", paddingRight: space.s16 },
  end: { display: "flex", alignItems: "center", gap: space.s4, color: color.quiet },
  line: { height: "0.5px", marginBlock: space.s6, backgroundColor: color.edge },
  title: {
    paddingInline: "14px",
    paddingBlock: space.s6,
    fontSize: size.small,
    lineHeight: leading.small,
    fontWeight: 500,
    color: color.quiet,
  },
});

export const Root = Base.Root;

/** The button that opens the menu: `<Menu.Trigger render={<Button opens>…</Button>} />`. */
export const Trigger = ({ render }: { render: ReactElement }): ReactElement => <Base.Trigger render={render} />;

interface ContentProps {
  align?: "start" | "end";
  children: ReactNode;
}

const Sheet = ({ children }: { children: ReactNode }): ReactElement => (
  <Base.Popup {...stylex.props(surface.popup, styles.list)}>{children}</Base.Popup>
);

export const Content = ({ align = "start", children }: ContentProps): ReactElement => (
  <Base.Portal>
    <Base.Positioner sideOffset={6} collisionPadding={8} align={align} {...stylex.props(surface.above)}>
      <Sheet>{children}</Sheet>
    </Base.Positioner>
  </Base.Portal>
);

interface LineProps {
  icon?: IconName | ReactElement | undefined;
  hotkey?: string | undefined;
  children: ReactNode;
}

const Line = ({ icon, end, children }: Omit<LineProps, "hotkey"> & { end?: ReactNode }): ReactElement => (
  <>
    {icon === undefined ? undefined : (
      <span {...stylex.props(styles.lead)}>{typeof icon === "string" ? <Icon name={icon} /> : icon}</span>
    )}
    <span {...stylex.props(styles.words)}>{children}</span>
    <span {...stylex.props(styles.end)}>{end}</span>
  </>
);

/** Something to do. */
export const Item = ({ icon, hotkey, onClick, children }: LineProps & { onClick: () => void }): ReactElement => (
  <Base.Item onClick={onClick} {...stylex.props(styles.item, styles.lit)}>
    <Line icon={icon} end={hotkey === undefined ? undefined : <Hotkey>{hotkey}</Hotkey>}>
      {children}
    </Line>
  </Base.Item>
);

/** A menu inside a menu. */
export const Sub = ({ icon, label, children }: Omit<LineProps, "hotkey"> & { label: string }): ReactElement => (
  <Base.SubmenuRoot>
    <Base.SubmenuTrigger delay={60} {...stylex.props(styles.item, styles.lit)}>
      <Line icon={icon} end={<Icon name="open" size={12} />}>
        {label}
      </Line>
    </Base.SubmenuTrigger>
    <Base.Portal>
      <Base.Positioner sideOffset={-4} alignOffset={-6} collisionPadding={8} {...stylex.props(surface.above)}>
        <Sheet>{children}</Sheet>
      </Base.Positioner>
    </Base.Portal>
  </Base.SubmenuRoot>
);

/** One of a few. */
export const Choices = (props: {
  value: string;
  onChange: (value: string) => void;
  children: ReactNode;
}): ReactElement => (
  <Base.RadioGroup value={props.value} onValueChange={props.onChange}>
    {props.children}
  </Base.RadioGroup>
);

export const Choice = ({ icon, hotkey, value, children }: LineProps & { value: string }): ReactElement => (
  <Base.RadioItem value={value} closeOnClick {...stylex.props(styles.item, styles.lit)}>
    <Line
      icon={icon}
      end={
        <>
          <Base.RadioItemIndicator>
            <Icon name="check" />
          </Base.RadioItemIndicator>
          {hotkey === undefined ? undefined : <Hotkey>{hotkey}</Hotkey>}
        </>
      }
    >
      {children}
    </Line>
  </Base.RadioItem>
);

export const Separator = (): ReactElement => <Base.Separator {...stylex.props(styles.line)} />;

export const Title = ({ children }: { children: ReactNode }): ReactElement => (
  <Base.Group>
    <Base.GroupLabel {...stylex.props(styles.title)}>{children}</Base.GroupLabel>
  </Base.Group>
);

interface ContextProps {
  /** What the menu is about. A click with the other button on it opens the menu where the pointer is. */
  children: ReactElement;
  menu: ReactNode;
}

export const Context = ({ children, menu }: ContextProps): ReactElement => (
  <ContextMenu.Root>
    <ContextMenu.Trigger render={children} />
    <ContextMenu.Portal>
      <ContextMenu.Positioner {...stylex.props(surface.above)}>
        <ContextMenu.Popup {...stylex.props(surface.popup, styles.list)}>{menu}</ContextMenu.Popup>
      </ContextMenu.Positioner>
    </ContextMenu.Portal>
  </ContextMenu.Root>
);

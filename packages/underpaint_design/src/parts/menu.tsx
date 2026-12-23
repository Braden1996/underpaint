import { Menu as Base } from "@base-ui/react/menu";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { Icon } from "../icons/icon.tsx";
import { color, control, corner, leading, media, size, space } from "../tokens.stylex.ts";
import { surface } from "./surface.ts";

const styles = stylex.create({
  trigger: {
    display: "inline-flex",
    alignItems: "center",
    gap: space.s6,
    height: { default: control.row, [media.finger]: control.finger },
    paddingInline: space.s8,
    borderRadius: corner.row,
    fontSize: size.head,
    lineHeight: leading.head,
    fontWeight: 500,
    color: color.ink,
    backgroundColor: { default: "transparent", ":hover": color.hover, ":is([data-popup-open])": color.chosen },
    outlineColor: color.ink,
  },
  label: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" },
  list: { minWidth: "220px" },
  item: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    minHeight: { default: control.row, [media.finger]: control.finger },
    paddingInline: space.s8,
    borderRadius: corner.row,
    fontSize: size.text,
    lineHeight: leading.text,
    color: { default: color.body, ":is([data-highlighted])": color.ink },
    backgroundColor: { default: "transparent", ":is([data-highlighted])": color.chosen },
    outline: "none",
    cursor: "default",
  },
  words: { flex: "1" },
});

interface Props {
  label: string;
  value: string;
  choices: readonly { value: string; label: string; icon: ReactNode }[];
  onChange: (value: string) => void;
}

/** One of many: the button shows the one that is open. */
export const Picker = ({ label, value, choices, onChange }: Props): ReactElement => {
  const now = choices.find((choice) => choice.value === value);
  return (
    <Base.Root>
      <Base.Trigger aria-label={label} {...stylex.props(styles.trigger)}>
        {now?.icon}
        <span {...stylex.props(styles.label)}>{now?.label ?? value}</span>
        <Icon name="chevron-down" />
      </Base.Trigger>
      <Base.Portal>
        <Base.Positioner sideOffset={6} align="start" {...stylex.props(surface.above)}>
          <Base.Popup {...stylex.props(surface.popup, styles.list)}>
            <Base.RadioGroup
              value={value}
              onValueChange={(next: string) => {
                onChange(next);
              }}
            >
              {choices.map((choice) => (
                <Base.RadioItem key={choice.value} value={choice.value} closeOnClick {...stylex.props(styles.item)}>
                  {choice.icon}
                  <span {...stylex.props(styles.words)}>{choice.label}</span>
                  <Base.RadioItemIndicator>
                    <Icon name="check" />
                  </Base.RadioItemIndicator>
                </Base.RadioItem>
              ))}
            </Base.RadioGroup>
          </Base.Popup>
        </Base.Positioner>
      </Base.Portal>
    </Base.Root>
  );
};

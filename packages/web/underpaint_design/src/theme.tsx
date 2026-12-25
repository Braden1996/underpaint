import "@fontsource-variable/inter/opsz.css";

import { Tooltip } from "@base-ui/react/tooltip";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { light } from "./light.ts";
import { native } from "./native.ts";
import { color, leading, size, type } from "./tokens.stylex.ts";

const styles = stylex.create({
  root: {
    height: "100%",
    backgroundColor: color.frame,
    color: color.body,
    fontFamily: type.text,
    fontSize: size.text,
    lineHeight: leading.text,
    letterSpacing: "-0.006em",
    accentColor: color.accent,
  },
  dark: { colorScheme: "dark" },
  bright: { colorScheme: "light" },
});

export type ThemeName = "dark" | "light";

const classesOf = (name: ThemeName): string =>
  stylex.props(styles.root, name === "light" ? [light, styles.bright] : styles.dark).className ?? "";

/** Dresses the whole page, so that menus outside the tree of the desk wear the same. It also says in whose window it stands. */
export const dress = (page: HTMLElement, name: ThemeName): void => {
  page.className = classesOf(name);
  const { system } = native() ?? {};
  if (system !== undefined) page.dataset["system"] = system;
};

/** After the first tip the next ones come at once, as in a menu. */
export const Tips = ({ children }: { children: ReactNode }): ReactElement => (
  <Tooltip.Provider delay={450}>{children}</Tooltip.Provider>
);

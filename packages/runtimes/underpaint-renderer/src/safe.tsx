import { Button, Text } from "@underpaint/design";
import { color, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { Component, type ReactNode } from "react";

import { page } from "@underpaint/bridge";

import { begin } from "./begin.ts";

const styles = stylex.create({
  root: {
    display: "grid",
    placeContent: "center",
    justifyItems: "center",
    gap: space.s8,
    height: "100%",
    minHeight: 0,
    padding: space.s24,
    overflow: "hidden",
    textAlign: "center",
    color: color.body,
  },
  words: { maxWidth: "440px", overflowWrap: "anywhere", userSelect: "text" },
});

interface Props {
  /** What is in it, as a person would say it at the start of a sentence. */
  name: string;
  /** What shows in its place. Without it the words and a button do. */
  instead?: ReactNode;
  children: ReactNode;
}

interface State {
  fault: string | undefined;
}

/** Keeps a fault in one part of the window from the others. Give it another `key` to try again by itself. */
export class Safe extends Component<Props, State> {
  public override state: State = { fault: undefined };

  public static getDerivedStateFromError(fault: unknown): State {
    return { fault: String(fault) };
  }

  public override componentDidCatch(fault: unknown): void {
    begin(page.broke(`${this.props.name}: ${String(fault)}`));
  }

  private readonly again = (): void => {
    this.setState({ fault: undefined });
  };

  public override render(): ReactNode {
    const { name, instead, children } = this.props;
    const { fault } = this.state;
    if (fault === undefined) return children;
    if (instead !== undefined) return instead;
    return (
      <div role="alert" {...stylex.props(styles.root)}>
        <Text look="strong">{`${name} stopped`}</Text>
        <div {...stylex.props(styles.words)}>
          <Text look="note">{fault}</Text>
        </div>
        <Button onClick={this.again}>Try again</Button>
      </div>
    );
  }
}

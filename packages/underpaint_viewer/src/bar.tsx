import { Alert, FileIcon, IconButton, Mark, Picker, Row, Segments, Text } from "@underpaint/design";
import { color, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { filmed } from "./desk.ts";
import { useStudio } from "./studio.ts";

const styles = stylex.create({
  bar: {
    position: "relative",
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    flex: "none",
    height: "44px",
    paddingInline: space.s8,
    backgroundColor: color.sheet,
    borderBottom: `1px solid ${color.line}`,
  },
  side: { display: "flex", alignItems: "center", gap: space.s4, flex: "1 1 0" },
  end: { justifyContent: "flex-end" },
  mark: { display: "grid", placeItems: "center", width: "28px", color: color.ink },
  fault: { padding: space.s8, whiteSpace: "pre-wrap", overflowWrap: "anywhere" },
});

/** Which scene is open, how it is looked at, and what is wrong with it. */
export const Bar = (): ReactElement => {
  const { desk, scenes, view, show, load } = useStudio();
  return (
    <header {...stylex.props(styles.bar)}>
      <div {...stylex.props(styles.side)}>
        <span {...stylex.props(styles.mark)}>
          <Mark />
        </span>
        <Picker
          label="Scene"
          value={desk.script}
          choices={scenes.map((name) => ({ value: name, label: name, icon: <FileIcon name={name} /> }))}
          onChange={load}
        />
      </div>
      <Segments
        label="View"
        value={view}
        choices={[
          { value: "stage", label: "Stage", icon: "stage" },
          { value: "board", label: "Storyboard", icon: "board" },
        ]}
        onChange={(next) => {
          show({ view: next });
        }}
      />
      <div {...stylex.props(styles.side, styles.end)}>
        <Faults />
        <IconButton
          icon="search"
          label="Go to"
          hotkey="⌘K"
          onClick={() => {
            show({ finding: true });
          }}
        />
      </div>
    </header>
  );
};

/** Nothing at all while the scene is sound. */
const Faults = (): ReactElement | undefined => {
  const { desk, fault, go } = useStudio();
  if (fault !== undefined) {
    return (
      <Alert icon="fault" label="Script stopped">
        <div {...stylex.props(styles.fault)}>
          <Text look="time">{fault}</Text>
        </div>
      </Alert>
    );
  }
  if (desk.findings.length === 0) return undefined;
  return (
    <Alert icon="fault" label={String(desk.findings.length)}>
      {desk.findings.map((finding) => (
        <Row
          key={`${finding.rule} ${finding.who} ${finding.at}`}
          whole
          onClick={() => {
            go(filmed(desk, finding.at));
          }}
        >
          <Text as="span" look="strong">
            {finding.message}
          </Text>{" "}
          {finding.fix}
        </Row>
      ))}
    </Alert>
  );
};

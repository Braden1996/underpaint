import { Page, Row, Status, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { clock, filmed } from "../desk.ts";
import { useStudio } from "../studio.ts";

const styles = stylex.create({
  one: { paddingBlock: space.s8 },
  none: { display: "flex", alignItems: "center", gap: space.s8, padding: space.s8 },
  fix: { paddingInline: space.s12, paddingLeft: "36px" },
  fault: {
    marginBlock: space.s8,
    padding: space.s12,
    borderRadius: corner.row,
    backgroundColor: color.card,
    boxShadow: color.lift,
    whiteSpace: "pre-wrap",
    overflowWrap: "anywhere",
    fontVariantNumeric: "tabular-nums",
  },
  mark: { display: "grid", color: color.fault },
});

/** What stopped the script, and what the checks found in the scene. */
export const Problems = (): ReactElement => {
  const { desk, fault, watch } = useStudio();
  return (
    <Page.Column wide>
      {fault === undefined ? undefined : (
        <div {...stylex.props(styles.fault)}>
          <Text>{fault}</Text>
        </div>
      )}
      {fault === undefined && desk.findings.length === 0 ? (
        <div {...stylex.props(styles.none)}>
          <Status of="done" />
          <Text>The script runs, and every check passes</Text>
        </div>
      ) : undefined}
      {desk.findings.map((finding) => (
        <div key={`${finding.rule} ${finding.who} ${finding.at}`} {...stylex.props(styles.one)}>
          <Row.Root look="list">
            <span {...stylex.props(styles.mark)}>
              <Row.Lead icon="fault" />
            </span>
            <Row.Title
              strong
              onClick={() => {
                watch(filmed(desk, finding.at));
              }}
            >
              {finding.message}
            </Row.Title>
            <Row.End>{clock(filmed(desk, finding.at))}</Row.End>
          </Row.Root>
          <div {...stylex.props(styles.fix)}>
            <Text look="note">{finding.fix}</Text>
          </div>
        </div>
      ))}
    </Page.Column>
  );
};

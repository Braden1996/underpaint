import { Dialog } from "@base-ui/react/dialog";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { type Found, Search } from "./search.tsx";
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
});

interface Props {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  hint: string;
  items: readonly Found[];
}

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

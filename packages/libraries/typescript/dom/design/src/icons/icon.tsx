import type { ReactElement } from "react";

import { useIconSize } from "./room.ts";
import { type IconName, lines, solid } from "./shapes.ts";

const isSolid = (name: IconName): name is keyof typeof solid => name in solid;

/** A picture beside words, as large as the place that it stands in asks for. What it means has to be in those words, or in the label of its button. */
export const Icon = ({ name, size }: { name: IconName; size?: number }): ReactElement => {
  const wide = useIconSize(size);
  return (
    <svg width={wide} height={wide} viewBox="2.5 2.5 19 19" aria-hidden="true" style={{ flex: "none" }}>
      {isSolid(name) ? (
        <path d={solid[name]} fill="currentColor" />
      ) : (
        lines[name].map((shape) => (
          <path
            key={shape}
            d={shape}
            fill="none"
            stroke="currentColor"
            strokeWidth={1.5}
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        ))
      )}
    </svg>
  );
};

/** What a scene is written in. */
export const FileIcon = ({ name }: { name: string }): ReactElement => {
  const script = /\.m?[jt]s$/u.test(name);
  const wide = useIconSize();
  const [ink, mark] = script ? ["#6aa5e8", "TS"] : ["#d9b25f", "{ }"];
  return (
    <svg width={wide} height={wide} viewBox="0 0 16 16" aria-hidden="true" style={{ flex: "none" }}>
      <rect
        x="1.6"
        y="1.6"
        width="12.8"
        height="12.8"
        rx="3.2"
        fill={ink}
        fillOpacity={0.18}
        stroke={ink}
        strokeWidth={1.1}
      />
      <text
        x="8"
        y="10.9"
        fill={ink}
        fontSize="6.6"
        fontWeight="700"
        textAnchor="middle"
        fontFamily="ui-sans-serif, system-ui"
      >
        {mark}
      </text>
    </svg>
  );
};

/** The mark of Underpaint: a thumb print of paint with a keyhole of bare canvas. */
export const Mark = ({ size = 18 }: { size?: number }): ReactElement => (
  <svg width={size} height={size} viewBox="0 0 512 512" aria-hidden="true" style={{ flex: "none" }}>
    <path
      fill="currentColor"
      d="M58 84C84 66 122 58 158 64C168 66 172 74 171 86C167 150 159 214 159 266C159 292 163 312 173 326C185 304 208 292 232 288C241 286 244 279 240 271C223 257 212 234 212 208C212 177 231 156 257 156C283 156 302 177 302 208C302 234 291 257 274 271C270 279 273 286 282 288C306 292 329 304 341 326C351 312 355 292 355 266C355 196 348 120 344 62C343 48 350 41 364 39C396 35 428 37 456 44C452 110 452 176 452 248C452 376 374 456 256 456C138 456 60 376 60 248C60 190 62 138 58 84Z"
    />
  </svg>
);

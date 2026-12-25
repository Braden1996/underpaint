import { createContext, use } from "react";

/** Pixels across the place that an icon, a status or a face stands in. */
export const Room = createContext(20);

/** An icon keeps some air round it: four fifths of the place, unless it was given a size. */
export const useIconSize = (own?: number, share = 0.8): number => own ?? Math.round(use(Room) * share);

/** "3 scenes". */
export const count = (scenes: number): string => `${scenes} ${scenes === 1 ? "scene" : "scenes"}`;

/** The end of a long path, which says more than its start: "…/films/gate". */
export const near = (folder: string): string => {
  const parts = folder.split(/[/\\]/u).filter((part) => part !== "");
  return parts.length > 2 ? `…/${parts.slice(-2).join("/")}` : folder;
};

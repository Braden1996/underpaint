const MAX_BALANCED_LINES = 3;
const EXTRA_LINE_PENALTY = 260;
const UNEVEN_LINE_WIDTH_PENALTY_WEIGHT = 0.6;
const ORPHAN_FIRST_WORD_PENALTY = 120;

export function splitWordsIntoBalancedLines(
  wordWidths: readonly number[],
  spaceWidth: number,
  maxLineWidth: number,
): number[] | undefined {
  let bestLayout: { penalty: number; wordCountsPerLine: number[] } | undefined;
  const lineWidthBetween = (startIndex: number, endIndex: number): number =>
    wordWidths.slice(startIndex, endIndex).reduce((sum, width) => sum + width, 0) +
    spaceWidth * (endIndex - startIndex - 1);
  const searchPartitions = (
    startIndex: number,
    wordCountsPerLine: readonly number[],
    lineWidths: readonly number[],
  ): void => {
    if (startIndex === wordWidths.length) {
      const orphanFirstWordPenalty =
        wordCountsPerLine[0] === 1 && wordWidths.length > 2 ? ORPHAN_FIRST_WORD_PENALTY : 0;
      const unevenSpreadPenalty =
        (Math.max(...lineWidths) - Math.min(...lineWidths)) * UNEVEN_LINE_WIDTH_PENALTY_WEIGHT;
      const penalty = wordCountsPerLine.length * EXTRA_LINE_PENALTY + unevenSpreadPenalty + orphanFirstWordPenalty;
      if (!bestLayout || penalty < bestLayout.penalty) {
        bestLayout = { penalty, wordCountsPerLine: [...wordCountsPerLine] };
      }
      return;
    }
    if (wordCountsPerLine.length === MAX_BALANCED_LINES) return;
    for (
      let endIndex = startIndex + 1;
      endIndex <= wordWidths.length && lineWidthBetween(startIndex, endIndex) <= maxLineWidth;
      endIndex++
    ) {
      searchPartitions(
        endIndex,
        [...wordCountsPerLine, endIndex - startIndex],
        [...lineWidths, lineWidthBetween(startIndex, endIndex)],
      );
    }
  };
  searchPartitions(0, [], []);
  return bestLayout?.wordCountsPerLine;
}

export function splitSentenceIntoBalancedLines(
  text: string,
  maxLineWidth: number,
  measureText: (text: string) => number,
): string[] | undefined {
  const words = text.split(" ");
  let cursor = 0;
  return splitWordsIntoBalancedLines(words.map(measureText), measureText(" "), maxLineWidth)?.map((wordCount) =>
    words.slice(cursor, (cursor += wordCount)).join(" "),
  );
}

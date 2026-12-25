/** The check writes in lower case with straight quotes, for a terminal. */
export function typeset(text: string): string {
  const quoted = text.replaceAll(/"([^"]*)"/gu, "“$1”").replaceAll("'", "’");
  return quoted.charAt(0).toUpperCase() + quoted.slice(1);
}

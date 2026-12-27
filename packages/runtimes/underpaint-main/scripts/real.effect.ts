/**
 * Starts the real app and opens two movies in it, the second one while the app runs already. Then the app dies at once, and
 * nothing that it started may stay behind. `scripts/app.sh` starts this.
 */
import { $ } from "bun";

import { type Process, serving } from "./processes.ts";
import { staged, until } from "./stage.ts";

// Emit the same three columns as ps, including paths with spaces and non-ASCII characters.
const list = [
  "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)",
  `Get-CimInstance Win32_Process -Filter "Name = 'underpaint-cli.exe'" |`,
  "ForEach-Object { '{0} {1} {2}' -f $_.ProcessId, $_.ParentProcessId, $_.CommandLine }",
].join("\n");

await staged(async ({ place, movie, start, shown }) => {
  const commands = async (): Promise<Process[]> => {
    const listed =
      process.platform === "win32"
        ? await $`powershell.exe -NoProfile -NonInteractive -Command ${list}`.text()
        : await $`ps -A -ww -o pid=,ppid=,args=`.text();
    return serving(listed, place);
  };
  const [gate, letter] = await Promise.all([movie("gate"), movie("letter")]);
  const { app } = start(gate);
  await shown(gate);

  // Whoever starts the app again gets another window of the first one.
  const { app: again } = start(letter);
  await shown(gate, letter);
  await until("the second start ends by itself", () => again.exitCode ?? undefined);
  const both = await commands();
  if (both.length !== 2 || both.some((command) => command.parent !== app.pid)) {
    throw new Error(`not two commands of one app: ${JSON.stringify(both)}`);
  }

  app.kill("SIGKILL");
  await until("the commands end with the app", async () => ((await commands()).length === 0 ? true : undefined));
});
console.log("ok: two movies opened in one app, and nothing stayed behind when it died");

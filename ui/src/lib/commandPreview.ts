import type { CapturedCommand } from "./types";

const hex = (value: number, width: number) =>
  value.toString(16).toUpperCase().padStart(width, "0");

/** Formats one command's 16-bit opcode as `0x0000`, without its argument bytes. */
export const formatCommandCode = (command: CapturedCommand): string =>
  `0x${hex(command.command, 4)}`;

/** Formats one command with its full argument bytes (used for hover tooltips). */
export const formatCommandFull = (command: CapturedCommand): string =>
  `${formatCommandCode(command)}  ${command.args.map((arg) => hex(arg, 2)).join(" ")}`;

/**
 * Fits as many `0x0000` command codes as will sit within `maxWidth`, appending
 * ` +k` when any are left out. Always keeps at least the first command so a
 * very narrow box still shows something before CSS ellipsis takes over.
 */
export function fitCommandPreview(
  commands: readonly CapturedCommand[],
  maxWidth: number,
  measure: (text: string) => number,
): string {
  if (commands.length === 0) return "";

  const codes = commands.map(formatCommandCode);
  if (codes.length === 1) return codes[0]!;

  const full = codes.join(", ");
  if (measure(full) <= maxWidth) return full;

  for (let shown = codes.length - 1; shown >= 1; shown -= 1) {
    const candidate = `${codes.slice(0, shown).join(", ")} +${codes.length - shown}`;
    if (measure(candidate) <= maxWidth) return candidate;
  }

  return `${codes[0]} +${codes.length - 1}`;
}

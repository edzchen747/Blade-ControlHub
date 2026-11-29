import { describe, expect, it } from "vitest";
import { fitCommandPreview, formatCommandCode, formatCommandFull } from "./commandPreview";
import type { CapturedCommand } from "./types";

const cmd = (command: number, args: number[] = [0xaa, 0xbb]): CapturedCommand => ({
  command,
  args,
});

const charCount = (text: string) => text.length;

describe("formatCommandCode", () => {
  it("formats 16-bit command codes as 0x0000 without args", () => {
    expect(formatCommandCode(cmd(0x0000, [1, 2, 3]))).toBe("0x0000");
    expect(formatCommandCode(cmd(0x00ab, [0xff]))).toBe("0x00AB");
    expect(formatCommandCode(cmd(0x1234, []))).toBe("0x1234");
  });
});

describe("formatCommandFull", () => {
  it("formats opcode followed by uppercase hex argument bytes", () => {
    expect(formatCommandFull(cmd(0x0102, [0x00, 0x0f, 0xff]))).toBe("0x0102  00 0F FF");
  });
});

describe("fitCommandPreview", () => {
  it("returns empty string for no commands", () => {
    expect(fitCommandPreview([], 100, charCount)).toBe("");
  });

  it("shows a single command without any overflow suffix even in a tiny box", () => {
    expect(fitCommandPreview([cmd(0x0000)], 2, charCount)).toBe("0x0000");
    expect(fitCommandPreview([cmd(0x1234)], 100, charCount)).toBe("0x1234");
  });

  it("shows all commands separated by comma-space when they fit", () => {
    const commands = [cmd(0x0000), cmd(0x1234), cmd(0x5678)];
    expect(fitCommandPreview(commands, 22, charCount)).toBe("0x0000, 0x1234, 0x5678");
  });

  it("handles overflow with +1, +2, etc. for the commands that do not fit", () => {
    const commands = [cmd(0x0000), cmd(0x1234), cmd(0x5678), cmd(0x9abc)];
    // Full = "0x0000, 0x1234, 0x5678, 0x9ABC" (30 chars)
    // 3 + overflow = "0x0000, 0x1234, 0x5678 +1" (25 chars)
    // 2 + overflow = "0x0000, 0x1234 +2" (17 chars)
    // 1 + overflow = "0x0000 +3" (9 chars)
    expect(fitCommandPreview(commands, 30, charCount)).toBe("0x0000, 0x1234, 0x5678, 0x9ABC");
    expect(fitCommandPreview(commands, 29, charCount)).toBe("0x0000, 0x1234, 0x5678 +1");
    expect(fitCommandPreview(commands, 25, charCount)).toBe("0x0000, 0x1234, 0x5678 +1");
    expect(fitCommandPreview(commands, 24, charCount)).toBe("0x0000, 0x1234 +2");
    expect(fitCommandPreview(commands, 17, charCount)).toBe("0x0000, 0x1234 +2");
    expect(fitCommandPreview(commands, 16, charCount)).toBe("0x0000 +3");
  });

  it("falls back to first command plus overflow when width is smaller than one command", () => {
    const commands = [cmd(0x0000), cmd(0x1234)];
    expect(fitCommandPreview(commands, 3, charCount)).toBe("0x0000 +1");
  });
});

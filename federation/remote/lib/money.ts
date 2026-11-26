/**
 * Money as decimal strings, never floats. Sums and comparisons run on whole ten-thousandths in a
 * `bigint`, which holds every amount the API sends (`Amount` has at most four decimals).
 */
const SCALE = 4;
const FACTOR = 10n ** BigInt(SCALE);

/** `"1250.5"` as `12505000n`; `null` for anything that is not a plain decimal (or has too many decimals). */
export function parseUnits(text: string | null | undefined): bigint | null {
  const match = /^(-)?(\d*)(?:\.(\d*))?$/.exec((text ?? "").trim());
  if (!match || (match[2] === "" && !match[3])) return null;
  const fraction = match[3] ?? "";
  if (fraction.length > SCALE) return null;
  const units = BigInt(match[2] || "0") * FACTOR + BigInt(fraction.padEnd(SCALE, "0"));
  return match[1] ? -units : units;
}

/** Like `parseUnits`, with anything unreadable counted as zero (a field being typed). */
export function units(text: string | null | undefined): bigint {
  return parseUnits(text) ?? 0n;
}

/** Back to the API's decimal string, with at least two decimals: `12505000n` is `"1250.50"`. */
export function toDecimal(value: bigint): string {
  const negative = value < 0n;
  const size = negative ? -value : value;
  const fraction = (size % FACTOR)
    .toString()
    .padStart(SCALE, "0")
    .replace(/0+$/, "")
    .padEnd(2, "0");
  return `${negative ? "-" : ""}${size / FACTOR}.${fraction}`;
}

export function sum(values: Iterable<string | undefined>): bigint {
  let total = 0n;
  for (const value of values) total += units(value);
  return total;
}

export function min(a: bigint, b: bigint): bigint {
  return a < b ? a : b;
}

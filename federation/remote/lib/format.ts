import type { ExtensionLocale } from "@zerpto/ui/extension";
import { toDecimal } from "./money";

const tags: Record<ExtensionLocale, string> = { en: "en-US", id: "id-ID" };

/**
 * `"1250.5"` in `IDR` as the locale writes it. The decimal string goes to `Intl` as is (no float
 * on the way); an unknown currency code falls back to the code and the number.
 */
export function formatMoney(locale: ExtensionLocale, amount: string | bigint, currency: string) {
  const text = typeof amount === "bigint" ? toDecimal(amount) : amount;
  try {
    const format = new Intl.NumberFormat(tags[locale], {
      style: "currency",
      currency,
      minimumFractionDigits: 2,
      maximumFractionDigits: 4,
    }).format as (value: string) => string;
    return format(text);
  } catch {
    return `${currency} ${text}`;
  }
}

/** A decimal string as the locale writes numbers, with no currency. */
export function formatNumber(locale: ExtensionLocale, amount: string) {
  const format = new Intl.NumberFormat(tags[locale], { maximumFractionDigits: 4 }).format as (
    value: string,
  ) => string;
  return format(amount);
}

/** A `YYYY-MM-DD` day as the locale writes it, without a time zone shifting it. */
export function formatDay(locale: ExtensionLocale, day: string) {
  const date = new Date(`${day.slice(0, 10)}T00:00:00Z`);
  if (Number.isNaN(date.getTime())) return day;
  return new Intl.DateTimeFormat(tags[locale], { dateStyle: "medium", timeZone: "UTC" }).format(
    date,
  );
}

/** A timestamp (`created_at`) as the locale writes it, in the browser's time zone. */
export function formatDateTime(locale: ExtensionLocale, timestamp: string) {
  const date = new Date(timestamp);
  if (Number.isNaN(date.getTime())) return timestamp;
  return new Intl.DateTimeFormat(tags[locale], { dateStyle: "medium", timeStyle: "short" }).format(
    date,
  );
}

/** Today in the browser's time zone, as `YYYY-MM-DD`. */
export function today() {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

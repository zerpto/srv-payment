import { useHost } from "../host";
import { formatDateTime, formatDay, formatMoney, formatNumber } from "./format";

/** `formatMoney`, `formatDay` and `formatDateTime` in the host's locale. */
export function useFormat() {
  const { locale } = useHost();
  return {
    money: (amount: string | bigint, currency: string) => formatMoney(locale, amount, currency),
    number: (amount: string) => formatNumber(locale, amount),
    day: (day: string) => formatDay(locale, day),
    dateTime: (timestamp: string) => formatDateTime(locale, timestamp),
  };
}

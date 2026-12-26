const pluralRules = new Intl.PluralRules("en-US");
const shortDateFormatter = new Intl.DateTimeFormat("en-US", {
  month: "short",
  day: "numeric",
});

/**
 * Proper singular/plural label via Intl.PluralRules.
 * Example: formatCount(1, "item") -> "1 item", formatCount(3, "item") -> "3 items"
 */
export function formatCount(
  count: number,
  singular: string,
  plural = `${singular}s`
): string {
  const word = pluralRules.select(count) === "one" ? singular : plural;
  return `${count} ${word}`;
}

/**
 * Converts ISO timestamps older than 7 days to an absolute date (e.g. "Dec 19"),
 * keeping relative strings passed through as-is.
 */
export function formatTimestamp(value: string): string {
  const parsed = Date.parse(value);
  if (Number.isNaN(parsed)) return value;
  const ageDays = (Date.now() - parsed) / 86_400_000;
  if (ageDays >= 7) {
    return shortDateFormatter.format(new Date(parsed));
  }
  return value;
}

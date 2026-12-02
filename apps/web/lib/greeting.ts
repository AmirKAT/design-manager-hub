export function timeOfDayGreeting(timezone: string, now: Date): string {
  let hour: number;
  try {
    hour = Number(
      new Intl.DateTimeFormat("en-GB", {
        hour: "numeric",
        hourCycle: "h23",
        timeZone: timezone,
      }).format(now),
    );
  } catch {
    hour = Number(
      new Intl.DateTimeFormat("en-GB", {
        hour: "numeric",
        hourCycle: "h23",
        timeZone: "UTC",
      }).format(now),
    );
  }
  if (!Number.isFinite(hour) || hour < 12) return "Good morning.";
  if (hour < 17) return "Good afternoon.";
  return "Good evening.";
}

export function timezoneCookie(timezone: string): string {
  return `dmh_tz=${encodeURIComponent(timezone)}; Path=/; Max-Age=1209600; SameSite=Lax`;
}

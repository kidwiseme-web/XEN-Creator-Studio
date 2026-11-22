export function displayTime(microseconds: number): string {
  const us = Math.max(0, Math.round(microseconds));
  const whole = Math.floor(us / 1_000_000);
  const part = (value: number) => String(value).padStart(2, "0");
  return part(Math.floor(whole / 3600)) + ":" + part(Math.floor(whole / 60) % 60) + ":" +
    part(whole % 60) + "." + String(us % 1_000_000).padStart(6, "0");
}

export function parseTime(value: string): number {
  const input = value.trim();
  const parsed = /^(?:(\d{1,2}):([0-5]\d):([0-5]\d)|(\d{1,4}))(?:[.,](\d{1,6}))?$/.exec(input);
  if (!parsed) throw Error("Enter seconds or hours:minutes:seconds with up to six decimal places.");
  const seconds = parsed[4] ? Number(parsed[4]) : Number(parsed[1]) * 3600 + Number(parsed[2]) * 60 + Number(parsed[3]);
  return seconds * 1_000_000 + Number((parsed[5] ?? "").padEnd(6, "0"));
}

const DAY = 86_400_000;

const parse = (date: string) => {
  const [year, month, day] = date.split('-').map(Number);
  return Date.UTC(year, month - 1, day);
};

const format = (time: number) => new Date(time).toISOString().slice(0, 10);

export const addDays = (date: string, days: number) => format(parse(date) + days * DAY);

export const daysBetween = (from: string, to: string) => Math.round((parse(to) - parse(from)) / DAY);

export function today() {
  const now = new Date();
  return format(Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()));
}

const show = (options: Intl.DateTimeFormatOptions) => (date: string) =>
  new Date(parse(date)).toLocaleDateString('en-IN', { ...options, timeZone: 'UTC' });

export const dayMonth = show({ day: 'numeric', month: 'short' });
export const fullDate = show({ weekday: 'short', day: 'numeric', month: 'long', year: 'numeric' });

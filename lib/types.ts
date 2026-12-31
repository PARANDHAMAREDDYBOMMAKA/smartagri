export type Place = {
  place: string;
  latitude: number;
  longitude: number;
};

export type Me = {
  name: string;
  email: string;
  farm: Place | null;
  channels: { email: boolean; dailySummary: boolean; whatsappPhone: string | null };
};

export type Work = {
  spray: { from: number; to: number } | null;
  water: 'skip' | 'early' | 'normal';
  harvest: boolean;
};

export type Weather = {
  now: {
    time: string;
    isDay: boolean;
    code: number;
    temperature: number;
    feelsLike: number;
    humidity: number;
    rain: number;
    wind: number;
    gusts: number;
  };
  hours: { time: string; code: number; isDay: boolean; temperature: number; rainChance: number }[];
  days: {
    date: string;
    code: number;
    high: number;
    low: number;
    rain: number;
    rainChance: number;
    gusts: number;
    work: Work;
  }[];
};

export type Period = { number: number; name: string | null; from: string; to: string };

export type Step = {
  start_day: number;
  end_day: number;
  kind: string;
  title: string;
  how: string;
  starts: string;
  ends: string;
  state: 'done' | 'now' | 'later';
};

export type Crop = {
  name: string;
  teluguName: string;
  sownOn: string;
  day: number;
  days: number;
  steps: Step[];
};

export type Ground = { soilType: string | null; waterSource: string | null };

export type Today = Ground & {
  place: string;
  weather: Weather;
  warnings: FarmAlert[];
  crop: Crop | null;
  karthi: Period;
  nextKarthi: Period;
};

export type SeasonWork = {
  crop_telugu: string;
  crop_english: string;
  instruction_english: string;
  starts_crop: boolean;
  suits_farm: boolean;
  why_english: string;
};

export type Season = { karthi_in_english: string; summary: string; works: SeasonWork[] };

export type Task = { title: string; detail: string; wait: boolean };

export type SoilReport = {
  kind: string;
  reading: { clay: number; sand: number; ph: number; carbon: number };
  advice: { summary: string; tips: string[] } | null;
};

export type Price = {
  found: boolean;
  price: string;
  market: string;
  date: string;
  source: string;
  url: string;
};

export type Chat = { id: string; title: string; open: boolean; updatedAt: string };

export type ChatTurn = { role: 'user' | 'assistant'; content: string };

export type FarmAlert = {
  id: string;
  kind: string;
  severity: 'info' | 'watch' | 'severe';
  title: string;
  body: string;
  date: string;
  createdAt: string;
};

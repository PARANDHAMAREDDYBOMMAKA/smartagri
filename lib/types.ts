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

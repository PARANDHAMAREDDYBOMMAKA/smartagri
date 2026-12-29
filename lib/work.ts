import type { Work } from './types';
import { clock, type IconName } from './weather';

export type Task = { name: string; icon: IconName; advice: string; good: boolean };

const watering = {
  skip: 'Skip it, rain is likely',
  early: 'Early morning or evening',
  normal: 'As usual',
};

export const tasksFor = ({ spray, water, harvest }: Work): Task[] => [
  {
    name: 'Spraying',
    icon: 'spray',
    advice: spray ? `${clock(spray.from)} to ${clock(spray.to)}` : 'No good time',
    good: spray !== null,
  },
  { name: 'Watering', icon: 'water-outline', advice: watering[water], good: water !== 'skip' },
  {
    name: 'Harvesting',
    icon: 'barley',
    advice: harvest ? 'Dry enough' : 'Wait, or keep crops covered',
    good: harvest,
  },
];

export function headlineFor({ spray, water, harvest }: Work) {
  if (water === 'skip') return 'Rain is likely today. Skip watering.';
  if (spray) return `Good time to spray: ${clock(spray.from)} to ${clock(spray.to)}`;
  if (harvest) return 'A dry day for harvesting';
  return 'Keep harvested crops covered today';
}

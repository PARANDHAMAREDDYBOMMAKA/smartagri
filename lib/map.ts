export type Point = { latitude: number; longitude: number };

export const TILE = 256;
export const CLOSEST = 18;
export const FURTHEST = 8;

const radians = (degrees: number) => (degrees * Math.PI) / 180;
const worldSize = (zoom: number) => TILE * 2 ** zoom;

export function toPixels({ latitude, longitude }: Point, zoom: number) {
  const size = worldSize(zoom);
  const angle = radians(latitude);
  return {
    x: ((longitude + 180) / 360) * size,
    y: ((1 - Math.log(Math.tan(angle) + 1 / Math.cos(angle)) / Math.PI) / 2) * size,
  };
}

export function toPoint({ x, y }: { x: number; y: number }, zoom: number): Point {
  const size = worldSize(zoom);
  const height = Math.PI * (1 - (2 * y) / size);
  return {
    latitude: (Math.atan(Math.sinh(height)) * 180) / Math.PI,
    longitude: (x / size) * 360 - 180,
  };
}

export function tilesAround(center: Point, zoom: number, width: number, height: number) {
  const middle = toPixels(center, zoom);
  const left = middle.x - width / 2;
  const top = middle.y - height / 2;
  const most = 2 ** zoom - 1;
  const tiles = [];
  for (let x = Math.floor(left / TILE) - 1; x <= Math.floor((left + width) / TILE) + 1; x++) {
    for (let y = Math.floor(top / TILE) - 1; y <= Math.floor((top + height) / TILE) + 1; y++) {
      if (x >= 0 && y >= 0 && x <= most && y <= most) {
        tiles.push({ key: `${zoom}/${x}/${y}`, left: x * TILE - left, top: y * TILE - top });
      }
    }
  }
  return tiles;
}

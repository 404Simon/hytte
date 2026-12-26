export interface Palette {
  zenith: number;
  horizon: number;
  hills: number;
  sunHeight: number;
  snow: boolean;
}

const MONTHS: [Palette, ...Palette[]] = [
  { zenith: 238, horizon: 340, hills: 245, sunHeight: 118, snow: true },
  { zenith: 232, horizon: 20, hills: 235, sunHeight: 104, snow: true },
  { zenith: 225, horizon: 55, hills: 205, sunHeight: 88, snow: true },
  { zenith: 222, horizon: 95, hills: 150, sunHeight: 72, snow: false },
  { zenith: 228, horizon: 105, hills: 140, sunHeight: 56, snow: false },
  { zenith: 232, horizon: 90, hills: 146, sunHeight: 44, snow: false },
  { zenith: 236, horizon: 75, hills: 150, sunHeight: 48, snow: false },
  { zenith: 242, horizon: 62, hills: 118, sunHeight: 62, snow: false },
  { zenith: 248, horizon: 50, hills: 75, sunHeight: 82, snow: false },
  { zenith: 255, horizon: 42, hills: 48, sunHeight: 100, snow: false },
  { zenith: 262, horizon: 25, hills: 300, sunHeight: 116, snow: true },
  { zenith: 258, horizon: 30, hills: 262, sunHeight: 122, snow: true },
];

export function paletteOf(month: number): Palette {
  return MONTHS[month] ?? MONTHS[0];
}

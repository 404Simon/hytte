interface Spot {
  x: number;
  y: number;
  size: number;
}

export interface Tree extends Spot {
  near: boolean;
}

const CLEARING = { from: 950, to: 1074 };

const spots = scatter();
export const TREES = trees();
export const SNOWFLAKES = Array.from({ length: 46 }, () => spot(190, 1, 2.8));
export const STARS = Array.from({ length: 34 }, () => spot(90, 0.5, 1.5));

function* scatter(): Generator<number, never> {
  let state = 80;
  while (true) {
    state = (state * 16_807) % 2_147_483_647;
    yield state / 2_147_483_647;
  }
}

function random(from: number, to: number) {
  return from + spots.next().value * (to - from);
}

function spot(depth: number, smallest: number, largest: number): Spot {
  return { x: random(0, 1400), y: random(0, depth), size: random(smallest, largest) };
}

function trees(): Tree[] {
  return Array.from({ length: 21 }, (_, index) => ({
    x: 690 + index * 34 + random(0, 22),
    y: 199 + random(0, 6),
    size: random(9, 22),
    near: random(0, 1) > 0.5,
  })).filter(({ x }) => x < CLEARING.from || x > CLEARING.to);
}

export function spruce({ x, y, size }: Spot): string {
  const branch = (width: number, height: number) => `l${size * width} ${size * height}`;
  return [
    `M${x} ${y - size * 2.7}`,
    branch(0.62, 1.05),
    branch(-0.26, 0),
    branch(0.5, 0.85),
    branch(-0.3, 0),
    branch(0.42, 0.8),
    branch(-1.96, 0),
    branch(0.42, -0.8),
    branch(-0.3, 0),
    branch(0.5, -0.85),
    branch(-0.26, 0),
    "z",
  ].join("");
}

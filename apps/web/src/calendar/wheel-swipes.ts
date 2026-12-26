const DISTANCE = 50;
const PAUSE = 120;
const FIRM = 12;

interface Swipe {
  distance: number;
  done: boolean;
  strongest: number;
  weakest: number;
  time: number;
}

export function wheelSwipes() {
  let swipe: Swipe | undefined;

  return ({ deltaX, deltaY, timeStamp }: WheelEvent): boolean => {
    if (Math.abs(deltaX) <= Math.abs(deltaY)) return false;
    const strength = Math.abs(deltaX);
    if (swipe === undefined || startsAnew(swipe, deltaX, timeStamp)) {
      swipe = { distance: 0, done: false, strongest: 0, weakest: Infinity, time: 0 };
    }
    swipe.time = timeStamp;
    swipe.distance += deltaX;
    swipe.weakest = strength > swipe.strongest ? strength : Math.min(swipe.weakest, strength);
    swipe.strongest = Math.max(swipe.strongest, strength);
    if (swipe.done || Math.abs(swipe.distance) < DISTANCE) return false;
    swipe.done = true;
    return true;
  };
}

function startsAnew(swipe: Swipe, deltaX: number, timeStamp: number): boolean {
  const strength = Math.abs(deltaX);
  const turned = Math.sign(deltaX) !== Math.sign(swipe.distance);
  const fadedBefore = swipe.weakest < swipe.strongest / 2;
  return (
    turned ||
    timeStamp - swipe.time > PAUSE ||
    (fadedBefore && strength > FIRM && strength > 2 * swipe.weakest)
  );
}

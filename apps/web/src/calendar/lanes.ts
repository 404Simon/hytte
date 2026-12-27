import type { Day } from "../time/days";
import { type Place, placeInLanes } from "../wasm/hytte_wasm";
import { arrange, isSameSeries, type Occurrence } from "./occurrences";

export type Placed = Place & { occurrence: Occurrence };

export function lanesOf(occurrences: Occurrence[], first: Day, columns: number): Placed[] {
  return arrange(occurrences, (seen) => placeInLanes(seen, first, columns));
}

export function raise(placed: Placed[], openEvent: string | undefined, lastLane: number): Placed[] {
  if (lastLane < 0) return placed;
  const isOpen = ({ occurrence }: Placed) => occurrence.id === openEvent;
  return placed
    .filter(({ occurrence, lane }) => lane >= lastLane && isSameSeries(occurrence, openEvent))
    .toSorted((a, b) => Number(isOpen(a)) - Number(isOpen(b)))
    .reduce((current, { occurrence }) => swapInto(lastLane, current, occurrence), placed);
}

function swapInto(lastLane: number, placed: Placed[], { id }: Occurrence): Placed[] {
  const buried = placed.find(({ occurrence, lane }) => occurrence.id === id && lane > lastLane);
  if (buried === undefined) return placed;
  return placed.map((place) => {
    if (place === buried) return { ...place, lane: lastLane };
    const isInTheWay =
      place.lane === lastLane &&
      place.firstColumn <= buried.lastColumn &&
      buried.firstColumn <= place.lastColumn;
    return isInTheWay ? { ...place, lane: buried.lane } : place;
  });
}

import { type CSSProperties, memo, useId } from "react";

import { CABIN } from "../ui/logo";
import { type Palette, paletteOf } from "./palettes";
import { SNOWFLAKES, spruce, STARS, TREES } from "./scenery";

interface Props {
  month: number;
  className?: string;
}

const WIDE = "0 0 1400 230";
const NARROW = "668 0 460 230";

export const Landscape = memo(function Landscape({ month, className }: Props) {
  return (
    <div className={className} style={colors(paletteOf(month))} aria-hidden>
      <Scene view={WIDE} month={month} className="max-fold:hidden" />
      <Scene view={NARROW} month={month} className="fold:hidden" />
    </div>
  );
});

function Scene({ view, month, className }: { view: string; month: number; className: string }) {
  const id = useId();
  const { sunHeight, snow } = paletteOf(month);
  const narrow = view === NARROW;
  return (
    <svg viewBox={view} preserveAspectRatio="xMaxYMax slice" className={`size-full ${className}`}>
      <defs>
        <linearGradient id={`${id}sky`} x2="0" y2="1">
          <stop className="[stop-color:var(--zenith)]" />
          <stop
            offset="0.55"
            className="[stop-color:color-mix(in_oklab,var(--zenith),var(--horizon))]"
          />
          <stop offset="1" className="[stop-color:var(--horizon)]" />
        </linearGradient>
        <radialGradient id={`${id}glow`}>
          <stop className="[stop-color:var(--glow)]" />
          <stop offset="1" stopOpacity="0" className="[stop-color:var(--glow)]" />
        </radialGradient>
      </defs>
      <rect width="1400" height="216" fill={`url(#${id}sky)`} />
      <g className="fill-(--star)">
        {STARS.map(({ x, y, size }) => (
          <circle key={x} cx={x} cy={y} r={size} />
        ))}
      </g>
      <circle
        cx={narrow ? 1066 : 830}
        cy={narrow ? Math.min(sunHeight, 92) : sunHeight}
        r="30"
        className="fill-(--sun)"
      />
      <path
        className="fill-(--far)"
        d="M430 230L560 160l40 14 58-86 98 76 66-36 120-74 134 96 72-34 252 130v-16z"
      />
      {snow && (
        <path
          className="fill-(--peak)"
          d="M658 88l34 26-16 3-13-9-14 13-18-7zM942 54l42 30-18 4-15-10-17 14-22-10z"
        />
      )}
      <path
        className="fill-(--middle)"
        d="M330 230c120-34 200-52 290-46 110 6 160-36 260-28 150 10 250-34 520-8v82z"
      />
      {TREES.filter(({ x }) => !narrow || x > 1074).map((tree) => (
        <path
          key={tree.x}
          d={spruce(tree)}
          className={tree.near ? "fill-(--near-tree)" : "fill-(--far-tree)"}
        />
      ))}
      <g transform="translate(966 125) scale(0.19)">
        <circle cx="256" cy="360" r="340" fill={`url(#${id}glow)`} />
        <path d={CABIN} className="fill-(--cabin)" />
        <path d="M200 432V300l56-46 56 46v132z" className="fill-(--lamp)" />
      </g>
      <path
        className="fill-panel"
        d="M0 206c180-14 330 10 520 4 190-7 300-16 470-8 160 8 270-10 410-3v31H0z"
      />
      {snow && (
        <g className="fill-(--flake)">
          {SNOWFLAKES.map(({ x, y, size }) => (
            <circle key={x} cx={x} cy={y} r={size} />
          ))}
        </g>
      )}
    </svg>
  );
}

function colors({ zenith, horizon, hills, snow }: Palette): CSSProperties {
  const [dayTree, nightTree] = snow ? [218, 263] : [152, 202];
  return {
    "--zenith": `light-dark(oklch(0.8 0.085 ${zenith}), oklch(0.2 0.055 ${zenith}))`,
    "--horizon": `light-dark(oklch(0.93 0.075 ${horizon}), oklch(0.5 0.12 ${horizon}))`,
    "--far": `light-dark(oklch(0.8 0.06 ${hills}), oklch(0.33 0.06 ${hills}))`,
    "--middle": `light-dark(oklch(0.7 0.075 ${hills}), oklch(0.265 0.05 ${hills}))`,
    "--peak": `light-dark(oklch(0.97 0.012 240), oklch(0.62 0.04 ${hills}))`,
    "--near-tree": `light-dark(oklch(0.45 0.07 ${dayTree}), oklch(0.15 0.03 ${nightTree}))`,
    "--far-tree": `light-dark(oklch(0.56 0.07 ${dayTree}), oklch(0.2 0.035 ${nightTree}))`,
    "--sun": "light-dark(oklch(0.95 0.12 88), oklch(0.94 0.045 88))",
    "--cabin": "light-dark(oklch(0.52 0.19 31), oklch(0.5 0.16 33))",
    "--lamp": "oklch(0.86 0.16 84)",
    "--glow": "light-dark(transparent, oklch(0.86 0.16 84 / 0.5))",
    "--star": "light-dark(transparent, rgb(255 255 255 / 0.6))",
    "--flake": "light-dark(rgb(255 255 255 / 0.7), rgb(235 240 255 / 0.55))",
  };
}

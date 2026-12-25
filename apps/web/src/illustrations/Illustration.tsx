import type { Category, SILENCE } from "@flowctl/presets";
import { type ReactNode, useId } from "react";

export type Mode = Category | typeof SILENCE.category;

const mirror = "matrix(-1 0 0 1 320 0)";

/** A diving bell under a small boat, its lamp the only light in deep water. */
const deepWork = (
  <>
    <path d="M0 70q40-9 80 0t80 0 80 0 80 0v138H0z" fill="var(--far)" opacity=".55" />
    <path d="M172 55h52l-9 14h-34z" fill="var(--near)" />
    <path d="M196 55V37l14 18z" fill="var(--near)" opacity=".7" />
    <path d="M0 104q54-18 108-4t106 4 106-8v104H0z" fill="var(--mid)" opacity=".55" />
    <path d="M198 68v36" stroke="var(--light)" strokeWidth="1.2" opacity=".8" />
    <path d="M0 146q60-26 126-10t194-6v70H0z" fill="var(--mid)" />
    <path d="M0 178q80-26 170-8t150-10v40H0z" fill="var(--near)" />
  </>
);

/** A moth on a regular grid: the first computer bug, found by lamplight. */
const debugging = (
  <>
    {[...Array(60).keys()].map((i) => (
      <circle key={i} cx={16 + (i % 12) * 26.2} cy={22 + Math.floor(i / 12) * 39} r="2.6" fill="var(--mid)" opacity=".6" />
    ))}
  </>
);

const mothWing = (
  <>
    <path d="M158 100c-14 2-38 12-41 30-1 13 11 20 22 15 11-6 17-20 19-34z" fill="var(--mid)" />
    <path d="M158 88C140 70 112 56 84 57c-5 0-6 5-3 9 6 9 8 20 12 31 5 14 18 18 32 16 14-1 26-6 33-9z" fill="var(--near)" />
    <circle cx="117" cy="86" r="7" fill="var(--light)" />
    <circle cx="117" cy="86" r="3" fill="var(--near)" />
    <path d="M157 82c-3-12-10-20-20-24" fill="none" stroke="var(--near)" strokeWidth="2" strokeLinecap="round" />
  </>
);

const bookPage = (
  <>
    <path d="M160 160c-28-16-68-18-112-8v-44c42-12 86-8 112 10z" fill="var(--light)" />
    <path d="M160 160v-42c-10-7-22-11-36-14 12 14 24 30 36 56z" fill="var(--far)" opacity=".7" />
    <path d="M66 119c20-4 34-4 48 0M66 132c22-4 38-3 56 2" fill="none" stroke="var(--mid)" strokeWidth="2" strokeLinecap="round" />
  </>
);

const SHAPES = {
  quarter: "M-32-32h64a64 64 0 0 1-64 64z",
  arcs: "M-32-32h64a64 64 0 0 1-64 64V14a46 46 0 0 0 46-46H-4a28 28 0 0 1-28 28z",
  half: "M-32-32h64a32 32 0 0 1-64 0z",
  corner: "M-32-32h64l-64 64z",
} as const;

/** Shape, column, row, quarter turns and tone, as a small generative sketch would place them. */
const TILES: readonly (readonly [keyof typeof SHAPES, number, number, number, "far" | "mid" | "near" | "light"])[] = [
  ["quarter", 0, 0, 2, "far"],
  ["corner", 1, 0, 0, "near"],
  ["half", 3, 0, 0, "mid"],
  ["arcs", 4, 0, 1, "near"],
  ["arcs", 0, 1, 0, "mid"],
  ["quarter", 1, 1, 2, "near"],
  ["arcs", 2, 1, 3, "light"],
  ["corner", 4, 1, 2, "mid"],
  ["half", 0, 2, 2, "near"],
  ["arcs", 1, 2, 1, "mid"],
  ["quarter", 2, 2, 0, "far"],
  ["corner", 3, 2, 3, "near"],
  ["quarter", 4, 2, 3, "light"],
];

interface Scene {
  readonly tone: string;
  readonly light: { readonly cx: number; readonly cy: number; readonly r: number };
  /** Draw the light as a thin moon. */
  readonly crescent?: true;
  readonly behind: ReactNode;
  readonly front: ReactNode;
}

const SCENES: Record<Mode, Scene> = {
  "Deep Work": {
    tone: "tone-deep",
    light: { cx: 198, cy: 121, r: 17 },
    behind: deepWork,
    front: (
      <>
        <circle cx="198" cy="121" r="17" fill="none" stroke="var(--near)" strokeWidth="5" />
        <path d="M198 104v34M181 121h34" stroke="var(--near)" strokeWidth="2.5" />
        <g fill="none" stroke="var(--light)" opacity=".6">
          <circle cx="232" cy="96" r="3.5" />
          <circle cx="240" cy="82" r="2.2" />
        </g>
      </>
    ),
  },
  Debugging: {
    tone: "tone-debug",
    light: { cx: 160, cy: 100, r: 54 },
    behind: debugging,
    front: (
      <>
        {mothWing}
        <g transform={mirror}>{mothWing}</g>
        <path d="M160 78c5 0 7 5 7 12 0 14-2 36-7 44-5-8-7-30-7-44 0-7 2-12 7-12z" fill="var(--near)" />
      </>
    ),
  },
  Reading: {
    tone: "tone-read",
    light: { cx: 160, cy: 86, r: 34 },
    behind: (
      <>
        <path d="M0 122c50-34 96-30 140-8s120 6 180-20v106H0z" fill="var(--far)" />
        <path d="M0 150c70-24 200-20 320-10v60H0z" fill="var(--mid)" opacity=".7" />
      </>
    ),
    front: (
      <>
        <path d="M160 170c-32-14-74-16-120-6v-46h240v46c-46-10-88-8-120 6z" fill="var(--near)" />
        {bookPage}
        <g transform={mirror}>{bookPage}</g>
      </>
    ),
  },
  "Creative Coding": {
    tone: "tone-create",
    light: { cx: 227, cy: 100, r: 28 },
    behind: null,
    front: (
      <g transform="translate(-8 -5) scale(1.05)">
        {TILES.map(([shape, column, row, turn, tone]) => (
          <path
            key={`${column}-${row}`}
            d={SHAPES[shape]}
            transform={`translate(${32 + column * 64} ${36 + row * 64}) rotate(${turn * 90})`}
            fill={`var(--${tone})`}
          />
        ))}
      </g>
    ),
  },
  Silence: {
    tone: "tone-silent",
    light: { cx: 206, cy: 64, r: 15 },
    crescent: true,
    behind: null,
    front: (
      <>
        <path d="M0 158c84-20 200-16 320-4v46H0z" fill="var(--far)" />
        <path d="M0 176c110-14 214 4 320-8v32H0z" fill="var(--near)" />
      </>
    ),
  },
};

export function Illustration({ mode, className }: { readonly mode: Mode; readonly className: string }) {
  const id = useId();
  const { tone, light, crescent, behind, front } = SCENES[mode];
  return (
    <div aria-hidden="true" className={`art ${tone} ${className}`}>
      <svg viewBox="0 0 320 200" preserveAspectRatio="xMidYMid slice" focusable="false">
        <defs>
          <linearGradient id={`${id}sky`} x2="0" y2="1">
            <stop stopColor="var(--sky)" />
            <stop offset="1" stopColor="var(--glow)" />
          </linearGradient>
          <radialGradient id={`${id}halo`}>
            <stop stopColor="var(--light)" stopOpacity=".75" />
            <stop offset="1" stopColor="var(--light)" stopOpacity="0" />
          </radialGradient>
          <linearGradient id={`${id}disc`} x2="0" y2="1">
            <stop stopColor="var(--light)" />
            <stop offset="1" stopColor="var(--lamp)" />
          </linearGradient>
        </defs>
        <rect width="320" height="200" fill={`url(#${id}sky)`} />
        {behind}
        <circle cx={light.cx} cy={light.cy} r={light.r * 1.4 + 44} opacity={crescent && 0.4} fill={`url(#${id}halo)`} />
        {crescent ? (
          <path
            d="M.5-.87A1 1 0 1 0 .5.87 1 1 0 0 1 .5-.87z"
            transform={`translate(${light.cx} ${light.cy}) rotate(-28) scale(${light.r})`}
            fill={`url(#${id}disc)`}
          />
        ) : (
          <circle {...light} fill={`url(#${id}disc)`} />
        )}
        {front}
      </svg>
    </div>
  );
}

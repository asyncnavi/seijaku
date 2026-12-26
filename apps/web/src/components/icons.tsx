/** Decorative: every button that uses one also has a name. */
const props = { viewBox: "0 0 24 24", "aria-hidden": true } as const;
const line = { ...props, fill: "none", stroke: "currentColor", strokeWidth: 1.75, strokeLinecap: "round", strokeLinejoin: "round" } as const;

export const PlayIcon = () => (
  <svg {...props} className="size-6 translate-x-px fill-current">
    <path d="M8 5.6v12.8c0 .9 1 1.4 1.7.9l9.4-6.4a1.1 1.1 0 0 0 0-1.8L9.7 4.7C9 4.2 8 4.7 8 5.6z" />
  </svg>
);
export const PauseIcon = () => (
  <svg {...props} className="size-6 fill-current">
    <rect x="6.5" y="5" width="3.8" height="14" rx="1.2" />
    <rect x="13.7" y="5" width="3.8" height="14" rx="1.2" />
  </svg>
);
export const RetryIcon = () => (
  <svg {...line} className="size-6">
    <path d="M19 12a7 7 0 1 1-2.2-5.1M19 4v4h-4" />
  </svg>
);
export const LayersIcon = () => (
  <svg {...line} className="size-4.5 shrink-0 max-sm:hidden">
    <path d="m12 4 8.5 4.5L12 13 3.5 8.5zM4 13l8 4.2 8-4.2M4 17l8 4.2 8-4.2" />
  </svg>
);
export const ClockIcon = () => (
  <svg {...line} className="size-4.5">
    <circle cx="12" cy="13" r="7.5" />
    <path d="M12 9v4l2.5 1.5M9.5 2.5h5" />
  </svg>
);
export const VolumeIcon = ({ level }: { readonly level: number }) => (
  <svg {...line} className="size-5 shrink-0">
    <path d="M4 9.5v5h3.2L12 18.5v-13L7.2 9.5z" />
    {level > 0 && <path d="M15.5 9.3a4 4 0 0 1 0 5.4" />}
    {level > 0.5 && <path d="M18 6.8a7.5 7.5 0 0 1 0 10.4" />}
    {level === 0 && <path d="m16 10 4 4m0-4-4 4" />}
  </svg>
);

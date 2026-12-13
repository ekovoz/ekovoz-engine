// ============================================================================
// web/mostrador/svg_icons.js — Minimal SVG Stroke Icons (`24x24`, 1.5px, <= 1.2KB Gzip)
// Standard outline/filled variants using currentColor & aria-hidden="true" (`SLICE-OPT-B13`).
// ============================================================================

const SVG_ICON_PATHS = Object.freeze({
  book: '<path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5a2.5 2.5 0 0 0-2.5 2.5z"/><path d="M8 7h8"/>',
  palette: '<circle cx="12" cy="12" r="9"/><circle cx="9" cy="10" r="1"/><circle cx="14" cy="9" r="1"/><circle cx="15" cy="14" r="1"/>',
  sun: '<path d="M12 4v2m0 12v2m-7-8H3m18 0h-2M6.3 6.3l1.4 1.4m8.6 8.6 1.4 1.4m0-11.4-1.4 1.4m-8.6 8.6-1.4 1.4"/><circle cx="12" cy="12" r="4"/>',
  print: '<path d="M6 9V4h12v5"/><rect x="4" y="9" width="16" height="8" rx="2"/><path d="M7 14h10v6H7z"/>',
  study: '<circle cx="11" cy="11" r="6"/><path d="m20 20-4.2-4.2"/><path d="M9 11h4"/>',
  share: '<path d="M12 15V4m0 0-4 4m4-4 4 4"/><path d="M5 14v5a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-5"/>',
  offline: '<path d="M12 4v10m0 0-4-4m4 4 4-4"/><path d="M4 18h16"/>',
  workshop: '<path d="M4 20h4L19 9a2 2 0 0 0-4-4L4 16v4z"/>',
  data: '<ellipse cx="12" cy="6" rx="8" ry="3"/><path d="M4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6"/><path d="M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/>',
  compass: '<circle cx="12" cy="12" r="9"/><polygon points="15 9 13 13 9 15 11 11 15 9"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
  check: '<path d="M20 6 9 17l-5-5"/>',
  link: '<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1.5 1.5"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1.5-1.5"/>',
  shield: '<path d="M12 3 5 6v6c0 5 3.4 8.2 7 9 3.6-.8 7-4 7-9V6l-7-3z"/>',
  layers: '<path d="m12 3 9 5-9 5-9-5 9-5z"/><path d="m3 13 9 5 9-5"/><path d="m3 17 9 5 9-5"/>',
  sliders: '<path d="M4 7h16M4 12h16M4 17h16"/><circle cx="9" cy="7" r="2"/><circle cx="15" cy="12" r="2"/><circle cx="10" cy="17" r="2"/>',
  download: '<path d="M12 3v12m0 0-4-4m4 4 4-4"/><rect x="4" y="18" width="16" height="3" rx="1"/>',
});

/**
 * Emite un SVG lineal limpio (`currentColor`, `stroke-width="1.5"`, `aria-hidden="true"`).
 */
export function svgIcon(name = "book", { filled = false, className = "ek-ico", size = 16 } = {}) {
  const inner = SVG_ICON_PATHS[name] || SVG_ICON_PATHS.book;
  const fill = filled ? "currentColor" : "none";
  return `<svg class="${className}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="${fill}" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${inner}</svg>`;
}

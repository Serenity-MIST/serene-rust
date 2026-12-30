// SVG icon art by theguy000 (github.com/theguy000/prototype), variant C. Used by ../make-icons.mjs.
  const APP_COLORS = {
    "app": "#0078D4", "explorer": "#E6A832", "settings": "#4E8BFF", "serenebar": "#2BB3A8",
    "serenekeys": "#3B82F6",
    "debloat": "#22C55E", "serene-clean": "#06B6D4",
    "serene-session": "#8B5CF6", "serenetasks": "#10B981", "serene-search": "#3B82F6"
  };
  function hexToRgb(h) {
    const n = parseInt(h.slice(1), 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }
  function rgbToHex(r, g, b) {
    const c = v => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, "0");
    return "#" + c(r) + c(g) + c(b);
  }
  function mix(a, b, w) {
    const [ar, ag, ab] = hexToRgb(a), [br, bg, bb] = hexToRgb(b);
    return rgbToHex(ar * (1 - w) + br * w, ag * (1 - w) + bg * w, ab * (1 - w) + bb * w);
  }
  function lum(h) {
    const [r, g, b] = hexToRgb(h).map(v => { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }

  function palette(themeKey, iconId, mode) {
    const th = THEMES[themeKey];
    const t = th.t;
    const acc = mode === "app" ? (APP_COLORS[iconId] || t.accent) : t.accent;
    const light = th.light;
    const accHi = mix(acc, "#FFFFFF", light ? 0.22 : 0.30);
    return {
      bg:       t.bg,
      ink:      t.text,
      paper:    light ? "#FFFFFF" : mix(t.hover, "#FFFFFF", 0.08),
      paperLo:  light ? mix(t.hover, t.line, 0.45) : mix(t.bg, t.hover, 0.7),
      plateTop: light ? mix(t.hover, t.active, 0.55) : mix(t.active, "#FFFFFF", 0.06),
      plateBot: light ? mix(t.active, t.line, 0.35) : t.bg,
      well:     light ? mix(t.line, t.text, 0.24) : mix(t.bg, "#000000", 0.35),
      termBg:   light ? mix(t.text, t.bg, 0.14) : mix(t.bg, "#000000", 0.28),
      termInk:  light ? "#EEF3FA" : t.text,
      rim:      light ? mix(t.line, t.text, 0.28) : mix(t.line, "#FFFFFF", 0.14),
      sh:       light ? "#0F172A" : "#000000",
      acc:      acc,
      accHi:    accHi,
      accLo:    mix(acc, "#000000", light ? 0.22 : 0.28),
      accSoft:  mix(t.hover, acc, light ? 0.22 : 0.24),
      onAcc:    lum(acc) > 0.42 ? "#101622" : "#FFFFFF",
      glassTop: light ? mix("#FFFFFF", acc, 0.14) : mix(t.active, acc, 0.24),
      glassBot: light ? mix(t.active, acc, 0.12) : mix(t.bg, acc, 0.08),
      glassOp:  light ? "0.78" : "0.66",
      sheenHi:  light ? "0.62" : "0.22",
      sheenMid: light ? "0.16" : "0.05",
      rimHi:    light ? "#FFFFFF" : mix("#FFFFFF", accHi, 0.35),
      rimHiOp:  light ? "0.85" : "0.48",
      rimLo:    light ? mix(t.line, t.text, 0.30) : mix(t.line, acc, 0.30),
      rimLoOp:  light ? "0.82" : "0.34",
      glowTop:  light ? "0.26" : "0.38",
      glowBot:  light ? "0.14" : "0.22",
      specOp:   light ? "0.80" : "0.42"
    };
  }

  function gearPath(teeth, rOut, rIn, toothW) {
    const pts = [];
    for (let i = 0; i < teeth; i++) {
      const a = (i / teeth) * Math.PI * 2;
      const step = (Math.PI * 2) / teeth;
      const a0 = a - step * toothW * 0.5;
      const a1 = a - step * toothW * 0.32;
      const a2 = a + step * toothW * 0.32;
      const a3 = a + step * toothW * 0.5;
      pts.push([rIn, a0], [rOut, a1], [rOut, a2], [rIn, a3]);
    }
    return pts.map(([r, a], i) => `${i === 0 ? "M" : "L"}${(32 + Math.cos(a) * r).toFixed(2)} ${(32 + Math.sin(a) * r).toFixed(2)}`).join(" ") + " Z";
  }

  function halfGearPath(cx, cy, rOut, rIn, rHole) {
    const pts = [[rIn, -Math.PI / 2]];
    const angles = [-62, -21, 21, 62].map(d => (d * Math.PI) / 180);
    const halfBase = (12 * Math.PI) / 180;
    const halfTip = (7.5 * Math.PI) / 180;
    for (const a of angles) {
      pts.push([rIn, a - halfBase], [rOut, a - halfTip], [rOut, a + halfTip], [rIn, a + halfBase]);
    }
    pts.push([rIn, Math.PI / 2]);
    const outer = pts.map(([r, a], i) => `${i === 0 ? "M" : "L"}${(cx + Math.cos(a) * r).toFixed(2)} ${(cy + Math.sin(a) * r).toFixed(2)}`).join(" ");
    return `${outer} L${cx.toFixed(2)} ${(cy + rHole).toFixed(2)} A${rHole} ${rHole} 0 0 0 ${cx.toFixed(2)} ${(cy - rHole).toFixed(2)} Z`;
  }

  const G_A = gearPath(8, 25.5, 19.6, 0.56);
  const G_B = gearPath(8, 20.5, 15.8, 0.56);
  const G_C = gearPath(8, 25.5, 19.8, 0.52);
  const G_E = gearPath(8, 24.5, 18.8, 0.54);
  const HG_SERENE = halfGearPath(33.5, 32, 23.5, 18.5, 9.5);

  function wrapC(u, inner) {
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
      <defs>
        <linearGradient id="c1_${u}" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="{{accHi}}"/><stop offset="100%" stop-color="{{accLo}}"/></linearGradient>
        <linearGradient id="c1u_${u}" gradientUnits="userSpaceOnUse" x1="10" y1="10" x2="54" y2="54"><stop offset="0%" stop-color="{{accHi}}"/><stop offset="100%" stop-color="{{accLo}}"/></linearGradient>
        <filter id="cs_${u}" x="-12%" y="-12%" width="124%" height="130%"><feDropShadow dx="0" dy="2.2" stdDeviation="1.8" flood-color="{{sh}}" flood-opacity="0.28"/></filter>
      </defs>
      <g filter="url(#cs_${u})">${inner}</g></svg>`;
  }

  function isoCube(x, y, z, sz, top, left, right, st, sw) {
    const ox = 28, oy = 39;
    const dx = sz * 0.88, dy = sz * 0.5;
    const cx = ox + (x - y) * dx;
    const cy = oy + (x + y) * dy - z * sz;
    const p = (ax, ay) => `${(cx + ax).toFixed(1)},${(cy + ay).toFixed(1)}`;
    return `<polygon points="${p(0,-sz)} ${p(dx,-dy)} ${p(0,0)} ${p(-dx,-dy)}" fill="${top}" stroke="${st}" stroke-width="${sw}" stroke-linejoin="round"/>`
      + `<polygon points="${p(-dx,-dy)} ${p(0,0)} ${p(0,sz)} ${p(-dx,dy)}" fill="${left}" stroke="${st}" stroke-width="${sw}" stroke-linejoin="round"/>`
      + `<polygon points="${p(dx,-dy)} ${p(0,0)} ${p(0,sz)} ${p(dx,dy)}" fill="${right}" stroke="${st}" stroke-width="${sw}" stroke-linejoin="round"/>`;
  }

  function extraC(id, u, sub) {
    switch (id) {
      case "app":
        if (sub === "split") {
          return wrapC(u, `
            <polygon points="10,10 29,10 29,30 8,30 8,12" fill="url(#c1_${u})"/>
            <polygon points="8,34 29,34 29,54 10,54 8,52" fill="url(#c1_${u})" opacity="0.82"/>
            <path d="${HG_SERENE}" fill="{{paper}}" stroke="{{rim}}" stroke-width="1.2" stroke-linejoin="miter"/>`);
        }
        return wrapC(u, `
          <polygon points="11,8 30.5,8 30.5,30.5 8,30.5 8,11" fill="url(#c1u_${u})"/>
          <polygon points="33.5,8 53,8 56,11 56,30.5 33.5,30.5" fill="url(#c1u_${u})"/>
          <polygon points="8,33.5 30.5,33.5 30.5,56 11,56 8,53" fill="url(#c1u_${u})"/>
          <polygon points="33.5,33.5 56,33.5 56,53 53,56 33.5,56" fill="url(#c1u_${u})"/>`);
      case "serenekeys": return wrapC(u, `
        <polygon points="18,9 54,9 57,12 57,41 15,41 15,12" fill="{{accSoft}}" stroke="{{rim}}" stroke-width="1.2"/>
        <polygon points="10,21 48,21 51,24 51,52 48,55 10,55 7,52 7,24" fill="{{paper}}" stroke="{{rim}}" stroke-width="1.3"/>
        <rect x="7" y="21" width="44" height="10" fill="url(#c1_${u})"/>`);
      case "debloat": return wrapC(u, `
        <polygon points="32,7 53,15 53,33 32,57 11,33 11,15" fill="{{paper}}" stroke="{{rim}}" stroke-width="1.3"/>
        <polygon points="32,13 47,19 47,32 32,50 17,32 17,19" fill="url(#c1_${u})"/>
        <path d="M24 31l5 5 11-11" fill="none" stroke="{{onAcc}}" stroke-width="3.2" stroke-linecap="square"/>`);
      case "serene-clean": return wrapC(u, `
        <polygon points="32,7 54,19.5 54,44.5 32,57 10,44.5 10,19.5" fill="{{paper}}" stroke="{{rim}}" stroke-width="1.3"/>
        <polygon points="32,7 54,19.5 54,32 32,32" fill="url(#c1_${u})"/>
        <polygon points="32,32 54,32 54,44.5 32,57" fill="{{accSoft}}"/>
        <rect x="26" y="26" width="12" height="12" fill="{{paper}}" stroke="{{rim}}" stroke-width="1"/>`);
      case "serene-session": return wrapC(u, `
        <polygon points="11,10 53,10 57,14 57,50 53,54 11,54 7,50 7,14" fill="{{termBg}}" stroke="{{rim}}" stroke-width="1.4"/>
        <path d="M17 24l9 8-9 8" fill="none" stroke="url(#c1_${u})" stroke-width="3.6" stroke-linecap="square"/>
        <path d="M31 40h15" stroke="{{termInk}}" stroke-width="3.4" stroke-linecap="square"/>`);
      case "serenetasks": return wrapC(u, `
        <polygon points="11,10 53,10 57,14 57,50 53,54 11,54 7,50 7,14" fill="{{paper}}" stroke="{{rim}}" stroke-width="1.3"/>
        <path d="M11 36h9l5-14 7 22 6-14 5 6h10" fill="none" stroke="url(#c1_${u})" stroke-width="3.4" stroke-linecap="square"/>`);
      default: return wrapC(u, `
        <path d="M36 36l17 17" stroke="url(#c1u_${u})" stroke-width="7" stroke-linecap="square"/>
        <polygon points="27,10 42,18.5 42,35.5 27,44 12,35.5 12,18.5" fill="{{paper}}" stroke="url(#c1u_${u})" stroke-width="5"/>`);
    }
  }

  function svgTemplate(id, u, sub) {
    if (id === "explorer") return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
      <defs>
        <linearGradient id="ce1_${u}" x1="32" y1="8" x2="32" y2="27.5" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#E2930E"/><stop offset="100%" stop-color="#C67206"/></linearGradient>
        <linearGradient id="ce2_${u}" x1="15" y1="14.5" x2="49" y2="56" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#FFE15C"/><stop offset="55%" stop-color="#FFC62A"/><stop offset="100%" stop-color="#F5A80A"/></linearGradient>
        <linearGradient id="ce3_${u}" x1="32" y1="14.5" x2="32" y2="20.5" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#FFF4B0" stop-opacity="0.7"/><stop offset="100%" stop-color="#FFE15C" stop-opacity="0"/></linearGradient>
        <linearGradient id="ce4_${u}" x1="32" y1="38.5" x2="32" y2="56" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#DC5E22"/><stop offset="100%" stop-color="#B64210"/></linearGradient>
        <clipPath id="cec_${u}"><path d="M4 22.5Q4 19 7.5 19H19Q22 19 24.32 17.1L25.18 16.4Q27.5 14.5 30.5 14.5H56.5Q60 14.5 60 18V52Q60 56 56 56H8Q4 56 4 52Z"/></clipPath>
      </defs>
      <path d="M4 12Q4 8 8 8H20.5Q23.5 8 25.62 10.12L26.38 10.88Q28.5 13 31.5 13H56Q60 13 60 17V52Q60 56 56 56H8Q4 56 4 52Z" fill="url(#ce1_${u})"/>
      <path d="M4 22.5Q4 19 7.5 19H19Q22 19 24.32 17.1L25.18 16.4Q27.5 14.5 30.5 14.5H56.5Q60 14.5 60 18V52Q60 56 56 56H8Q4 56 4 52Z" fill="url(#ce2_${u})"/>
      <path d="M4 22.5Q4 19 7.5 19H19Q22 19 24.32 17.1L25.18 16.4Q27.5 14.5 30.5 14.5H56.5Q60 14.5 60 18V52Q60 56 56 56H8Q4 56 4 52Z" fill="none" stroke="url(#ce3_${u})" stroke-width="0.5" clip-path="url(#cec_${u})"/>
      <path d="M16.12 56Q15.25 56 15.19 55.13L15.12 53.98Q15.04 52.86 16.15 52.7L18.8 52.31Q19.84 52.16 20.25 51.2L20.34 50.98Q20.74 50.02 20.14 49.15L18.59 46.91Q17.96 45.98 18.75 45.19L21.19 42.75Q21.98 41.96 22.91 42.59L25.11 44.12Q26.02 44.74 27.03 44.32L27.25 44.23Q28.27 43.81 28.47 42.73L28.95 40.09Q29.15 38.99 30.28 38.99H33.72Q34.85 38.99 35.05 40.09L35.53 42.73Q35.73 43.81 36.74 44.23L36.97 44.32Q37.98 44.74 38.89 44.12L41.09 42.59Q42.02 41.96 42.81 42.75L45.25 45.19Q46.04 45.98 45.41 46.91L43.85 49.15Q43.26 50.02 43.66 50.98L43.76 51.2Q44.16 52.16 45.2 52.31L47.85 52.7Q48.96 52.86 48.88 53.98L48.81 55.13Q48.75 56 47.88 56Z" fill="url(#ce4_${u})"/>
      <rect x="24.5" y="50" width="15" height="2.125" rx="1.06" fill="#7A2907"/></svg>`;
    if (id === "settings") return wrapC(u, `<path d="${G_C}" fill="url(#c1_${u})" stroke="{{accLo}}" stroke-width="1"/>
      <polygon points="32,16 45.8,24 45.8,40 32,48 18.2,40 18.2,24" fill="{{paper}}" stroke="{{rim}}" stroke-width="1.1"/>
      <polygon points="32,22 40.7,27 40.7,37 32,42 23.3,37 23.3,27" fill="url(#c1_${u})"/>
      <polygon points="32,26.8 36.5,29.4 36.5,34.6 32,37.2 27.5,34.6 27.5,29.4" fill="{{bg}}"/>`);
    if (id === "serenebar") return wrapC(u, `<polygon points="11,20 53,20 58,25 58,39 53,44 11,44 6,39 6,25" fill="{{paper}}" stroke="{{rim}}" stroke-width="1.3"/>
      <polygon points="12,26 22,26 24,28 24,38 12,38" fill="url(#c1_${u})"/>
      <rect x="27.5" y="26.5" width="10.5" height="10.5" fill="{{plateTop}}" stroke="{{rim}}" stroke-width="0.9"/>
      <rect x="30" y="39.5" width="5.5" height="2" fill="{{acc}}"/>
      <rect x="41.5" y="26.5" width="10.5" height="10.5" fill="{{accSoft}}" stroke="{{rim}}" stroke-width="0.9"/>`);
    return extraC(id, u, sub);
  }
module.exports = { APP_COLORS, palette, svgTemplate };

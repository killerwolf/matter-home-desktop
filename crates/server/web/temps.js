// Page Températures (refonte mobile) : le choix de la durée (1 h, 24 h, 7 j), un graphique à une courbe par
// pièce (par thermomètre quand une pièce en a plusieurs), puis la liste par pièce : toucher une rangée
// masque ou affiche sa courbe. Un curseur au toucher donne les valeurs sur une ligne au-dessus du graphique.
// Le choix des courbes et de la durée est gardé dans le localStorage de l'app. Mêmes règles de courbe que le
// client de bureau (charts.js).
import { cursorLabel, gapThreshold, lineSegments, periodRange, tempChart, valueOnCurve } from "./charts.js";
import { NOT_RESPONDING, formatTemperature, tempClass } from "./tiles.js";
import { ICONS } from "./icons.js";
import { adoptLegacyKey } from "./api.js";

export const WINDOWS = [
  { key: "1h", label: "1 h", seconds: 3600, words: "1 heure" },
  { key: "24h", label: "24 h", seconds: 86400, words: "24 heures" },
  { key: "7d", label: "7 j", seconds: 7 * 86400, words: "7 jours" },
];
const KEY = "ostal.temps";
const REFRESH_MS = 60_000;
const REFRESH_WEEK_MS = 10 * 60_000; // une semaine change peu : relecture toutes les 10 min
const NONE = "—";
const NBSP = " ";

/** « 21,8 °C » avec une espace insécable : le chiffre et l'unité ne se séparent jamais à la ligne. */
export const degrees = (celsius) => formatTemperature(celsius).replace(" ", NBSP);

/** Le nom d'une courbe : la pièce seule quand elle n'a qu'un thermomètre, « Pièce · Nom » quand elle
 *  en a plusieurs ; sans pièce, le nom de l'appareil. `perRoom` : nombre de thermomètres par pièce. */
export function seriesName(sensor, perRoom) {
  if (!sensor.room) return sensor.label;
  return (perRoom.get(sensor.room) ?? 1) > 1 ? `${sensor.room} · ${sensor.label}` : sensor.room;
}

/** La ligne 2 d'une rangée : « min 18,2 °C · max 23,1 °C · 46 % » (les morceaux connus seulement). */
export function subLine({ range, humidity }) {
  const parts = [];
  if (range) parts.push(`min ${degrees(range.lo)}`, `max ${degrees(range.hi)}`);
  if (Number.isFinite(humidity)) parts.push(`${Math.round(humidity)}${NBSP}%`);
  return parts.join(" · ");
}

/** Ce que lit un lecteur d'écran pour une rangée : nom, valeur, extrêmes, humidité, et l'effet du toucher. */
export function rowLabel({ name, stale, current, range, humidity, hidden }) {
  const parts = [name];
  if (stale) parts.push(NOT_RESPONDING.toLowerCase());
  else if (current != null) parts.push(`${formatTemperature(current).replace(" °C", "")} degrés`.replace(".", ","));
  if (range) parts.push(`minimum ${formatTemperature(range.lo).replace(" °C", "")}`, `maximum ${formatTemperature(range.hi).replace(" °C", "")}`);
  if (Number.isFinite(humidity)) parts.push(`humidité ${Math.round(humidity)} pour cent`);
  return `${parts.join(", ")}. ${hidden ? "Courbe masquée : toucher pour l'afficher" : "Courbe affichée : toucher pour la masquer"}`;
}

/** La phrase du graphique, pour un lecteur d'écran : « Températures sur 24 heures. PiÃ¨ce A : de 18,2 à 23,1 °C. » */
export function chartLabel(windowKey, series) {
  const w = WINDOWS.find((x) => x.key === windowKey) ?? WINDOWS[1];
  const each = series
    .filter((s) => s.range)
    .map((s) => `${s.name} : de ${formatTemperature(s.range.lo).replace(" °C", "")} à ${degrees(s.range.hi)}.`.replace(NBSP, " "));
  return `Températures sur ${w.words}. ${each.join(" ")}`.trim();
}

function loadPrefs() {
  adoptLegacyKey(KEY, "matter-home.temps");
  try {
    const v = JSON.parse(localStorage.getItem(KEY) || "null");
    return {
      hidden: new Set(Array.isArray(v?.hidden) ? v.hidden.map(String) : []),
      window: WINDOWS.some((w) => w.key === v?.window) ? v.window : "24h",
    };
  } catch {
    return { hidden: new Set(), window: "24h" };
  }
}

function savePrefs(prefs) {
  try { localStorage.setItem(KEY, JSON.stringify({ hidden: [...prefs.hidden], window: prefs.window })); } catch { /* stockage refusé : le choix ne sera pas gardé */ }
}

const make = (tag, className, text) => {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
};

/**
 * `request(method, path)` lit l'API ; `getSensors()` rend les thermomètres dans l'ordre du plan :
 * [{ id, label, room, stale, current, humidity, mode }] ; `getOutside()` rend la rangée « À l'extérieur »
 * ({ temperature, sub, stale, aria }) ou `null` (l'extension Météo n'a pas de température).
 */
export function mountTemps(root, { request, getSensors, getOutside = () => null }) {
  const prefs = loadPrefs();
  let destroyed = false;
  let token = 0;
  let end = Math.floor(Date.now() / 1000);
  let buckets = 400;
  let chart = null;
  let drawnWidth = 0;
  let cursorT = null;

  // Une courbe garde sa couleur : elle vient de son rang dans l'ordre du plan.
  const initial = getSensors();
  const perRoom = new Map();
  for (const s of initial) if (s.room) perRoom.set(s.room, (perRoom.get(s.room) ?? 0) + 1);
  const sensors = initial.map((s, i) => ({
    ...s, name: seriesName(s, perRoom), colorIndex: (i % 8) + 1, dashed: i >= 8, raw: [], segments: [], range: null, gap: 0, error: false,
  }));

  // ---- Structure ----
  const wrap = make("div", "temps");
  const seg = make("div", "segment");
  seg.setAttribute("role", "group");
  seg.setAttribute("aria-label", "Période");
  const segButtons = WINDOWS.map((w) => {
    const b = make("button");
    b.type = "button";
    b.dataset.window = w.key;
    b.appendChild(make("span", "", w.label));
    b.addEventListener("click", () => { if (prefs.window !== w.key) { prefs.window = w.key; savePrefs(prefs); syncSeg(); hideCursor(); load(true); } });
    seg.appendChild(b);
    return b;
  });
  const note = make("p", "temps-note");
  note.setAttribute("role", "status");
  const plot = make("div", "chart-wrap");
  const host = make("div", "chart-host");
  const readout = make("div", "readout");
  readout.classList.add("off");
  readout.setAttribute("aria-hidden", "true");
  plot.append(readout, host);
  const list = make("div", "list trows");
  wrap.append(seg, note, plot, list);
  root.appendChild(wrap);

  const outsideRow = make("div", "trow out");
  const outsideName = make("span", "tname", "À l'extérieur");
  const outsideVal = make("span", "tval");
  const outsideSub = make("span", "tsub");
  outsideRow.append(outsideName, outsideVal, outsideSub);
  list.appendChild(outsideRow);

  for (const s of sensors) {
    const row = make("button", `trow s${s.colorIndex}${s.dashed ? " dash" : ""}`);
    row.type = "button";
    row.addEventListener("click", () => {
      if (prefs.hidden.has(s.id)) prefs.hidden.delete(s.id); else prefs.hidden.add(s.id);
      savePrefs(prefs);
      hideCursor();
      syncRows();
      draw(true);
    });
    const dot = make("span", "tdot");
    dot.setAttribute("aria-hidden", "true");
    s.cells = { row, name: make("span", "tname", s.name), val: make("span", "tval"), sub: make("span", "tsub") };
    row.append(dot, s.cells.name, s.cells.val, s.cells.sub);
    list.appendChild(row);
  }

  function syncSeg() {
    segButtons.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.window === prefs.window)));
  }

  /** La liste : pastille de la valeur actuelle (teintée par palier, ou « Ne répond plus » en orange), et la
   *  ligne des extrêmes et de l'humidité. */
  function syncRows() {
    for (const s of sensors) {
      const c = s.cells;
      const hidden = prefs.hidden.has(s.id);
      c.row.classList.toggle("off", hidden);
      c.row.setAttribute("aria-pressed", String(!hidden));
      if (s.stale) {
        // Ne répond plus : orange, avec l'icône et le mot (jamais la couleur seule).
        const mark = make("span", "ico");
        mark.innerHTML = ICONS.blocked;
        c.val.replaceChildren(mark, NOT_RESPONDING);
        c.val.className = "tval warn";
      } else {
        c.val.textContent = s.current == null ? NONE : degrees(s.current);
        c.val.className = s.current == null ? "tval" : `tval ${tempClass(s.current)}`;
      }
      c.sub.textContent = subLine({ range: s.range, humidity: s.humidity });
      c.sub.hidden = c.sub.textContent === "";
      c.row.setAttribute("aria-label", rowLabel({ name: s.name, stale: s.stale, current: s.current, range: s.range, humidity: s.humidity, hidden }));
    }
    const out = getOutside();
    outsideRow.hidden = !out;
    if (out) {
      outsideVal.textContent = degrees(out.temperature);
      outsideVal.className = `tval ${tempClass(out.temperature)}`;
      outsideSub.textContent = out.sub;
      outsideSub.hidden = out.sub === "";
      outsideRow.setAttribute("aria-label", out.aria);
      outsideRow.setAttribute("role", "group");
    }
  }

  // ---- Données ----
  const windowOf = () => WINDOWS.find((w) => w.key === prefs.window);

  function process() {
    const w = windowOf();
    const start = end - w.seconds;
    for (const s of sensors) {
      s.gap = gapThreshold(s.mode, w.seconds, buckets);
      s.segments = lineSegments(s.raw, start, end, buckets, s.gap);
      s.range = periodRange(s.raw.filter((p) => p.at >= start));
    }
  }

  let loadedAt = 0;
  let loadedWindow = null;
  let firstDone = false;

  async function load(showLoading) {
    const mine = ++token;
    end = Math.floor(Date.now() / 1000);
    const w = windowOf();
    const width = Math.max(plot.clientWidth, 320);
    buckets = Math.min(1600, Math.max(400, Math.ceil(width / 200) * 200));
    syncSeg();
    // « Chargement… » seulement au premier chargement ou quand la période change.
    if (showLoading || !firstDone || loadedWindow !== prefs.window) note.textContent = "Chargement…";
    const results = new Map();
    await Promise.all(sensors.map(async (s) => {
      try {
        const r = await request("GET", `/api/devices/${s.id}/history?since=${end - w.seconds}&until=${end}&metrics=temperature&limit=20000&buckets=${buckets}`);
        results.set(s.id, { raw: (r?.points ?? []).filter((p) => p.metric === "temperature" && Number.isFinite(p.value)).map((p) => ({ at: p.at, value: p.value })).sort((a, b) => a.at - b.at), error: false });
      } catch {
        results.set(s.id, { raw: [], error: true });
      }
    }));
    // Une lecture plus récente a pris la place : celle-ci ne touche à rien.
    if (destroyed || mine !== token) return;
    for (const s of sensors) Object.assign(s, results.get(s.id));
    firstDone = true;
    loadedAt = Date.now();
    loadedWindow = prefs.window;
    const failed = sensors.filter((s) => s.error).length;
    note.textContent = failed ? (failed === sensors.length ? "Historique indisponible." : `Historique indisponible pour ${failed} thermomètre${failed > 1 ? "s" : ""}.`) : "";
    process();
    syncRows();
    draw(true);
  }

  // ---- Graphique et curseur ----
  function draw(force) {
    const width = Math.max(280, Math.floor(plot.clientWidth));
    if (!force && width === drawnWidth && chart) return;
    drawnWidth = width;
    const height = width < 1000 ? 300 : 340;
    const w = windowOf();
    const visible = sensors.filter((s) => !prefs.hidden.has(s.id));
    chart = tempChart(visible.map((s) => ({ colorIndex: s.colorIndex, dashed: s.dashed, segments: s.segments })), end - w.seconds, end, { width, height });
    chart.svg.setAttribute("aria-label", chartLabel(prefs.window, visible));
    const hadFocus = host.contains(document.activeElement);
    host.replaceChildren(chart.svg);
    chart.svg.setAttribute("tabindex", "0");
    if (hadFocus) chart.svg.focus({ preventScroll: true });
    chart.svg.addEventListener("pointerdown", onPointer);
    chart.svg.addEventListener("pointermove", onPointer);
    chart.svg.addEventListener("pointerleave", (e) => { if (e.pointerType === "mouse") hideCursor(); });
    chart.svg.addEventListener("keydown", onKey);
    if (cursorT !== null) showCursor(cursorT);
  }

  /** La ligne de valeurs au-dessus du graphique : l'heure, puis « Pièce A 21,4 °C · Pièce B 19,3 °C ». */
  function showCursor(t) {
    if (!chart?.hasData) return;
    const w = windowOf();
    cursorT = Math.min(Math.max(t, end - w.seconds), end);
    const items = sensors
      .filter((s) => !prefs.hidden.has(s.id))
      .map((s) => ({ s, colorIndex: s.colorIndex, value: valueOnCurve(s.segments, cursorT, w.seconds / 200) }));
    chart.cursor.show(cursorT, items);
    const values = items.filter((i) => i.value !== null).map((i) => `${i.s.name} ${degrees(i.value)}`);
    readout.replaceChildren(make("div", "rtime", cursorLabel(cursorT, w.seconds)), make("div", "rvals", values.length ? values.join(" · ") : NONE));
    readout.classList.remove("off");
  }

  function hideCursor() {
    cursorT = null;
    pointerX = null;
    chart?.cursor.hide();
    readout.classList.add("off");
  }

  // Le curseur suit le doigt ou la souris au rythme de l'affichage, pas à chaque événement.
  let pointerX = null;
  let pointerFrame = 0;
  function onPointer(e) {
    pointerX = e.clientX;
    if (pointerFrame) return;
    pointerFrame = requestAnimationFrame(() => {
      pointerFrame = 0;
      if (!chart || destroyed || pointerX === null) return;
      const box = chart.svg.getBoundingClientRect();
      showCursor(chart.tAt(((pointerX - box.left) / box.width) * drawnWidth));
    });
  }

  function onKey(e) {
    const w = windowOf();
    const stepS = w.seconds / 100;
    if (e.key === "ArrowLeft" || e.key === "ArrowRight" || e.key === "ArrowUp" || e.key === "ArrowDown") {
      e.preventDefault();
      const back = e.key === "ArrowLeft" || e.key === "ArrowDown";
      showCursor((cursorT ?? end) + (back ? -stepS : stepS));
    } else if (e.key === "Escape") hideCursor();
  }

  // Un doigt qui touche ailleurs que sur le graphique ferme le curseur (il reste après le toucher).
  const onOutside = (e) => { if (!plot.contains(e.target)) hideCursor(); };
  document.addEventListener("pointerdown", onOutside);

  const resizer = typeof ResizeObserver === "function" ? new ResizeObserver(() => { if (!destroyed && Math.floor(plot.clientWidth) !== drawnWidth && plot.clientWidth > 0) draw(); }) : null;
  resizer?.observe(plot);
  const timer = setInterval(() => {
    if (document.hidden) return;
    if (prefs.window === "7d" && Date.now() - loadedAt < REFRESH_WEEK_MS - 1000) return;
    load(false);
  }, REFRESH_MS);

  syncSeg();
  syncRows();
  load(true);

  return {
    /** Valeurs en direct (actuelle, ne répond plus, humidité, météo) : la liste seule, sans refaire les courbes. */
    refreshLive() {
      const live = new Map(getSensors().map((s) => [s.id, s]));
      for (const s of sensors) {
        const l = live.get(s.id);
        if (l) { s.stale = l.stale; s.current = l.current; s.humidity = l.humidity; s.mode = l.mode ?? s.mode; }
      }
      syncRows();
    },
    destroy() {
      destroyed = true;
      clearInterval(timer);
      resizer?.disconnect();
      document.removeEventListener("pointerdown", onOutside);
      wrap.remove();
    },
  };
}

// Ce qu'on affiche pour un appareil : les mêmes règles que le client de bureau
// (crates/client/src/ui/devices.rs) : une valeur par appareil, « injoignable » et « pile faible »
// seulement quand c'est anormal, « Ouverte » / « Fermée » au féminin (porte, fenêtre).
import { ICONS, shutterIcon } from "./icons.js";

export const NO_VALUE = "—";
export const UNREACHABLE = "injoignable";
export const EXPECT_TTL_MS = 5000;
export const CLICK_GUARD_MS = 400;

const metric = (d, name) => d.latest[name];
export const isOn = (d) => (metric(d, "on_off") ? metric(d, "on_off").value > 0.5 : null);
export const isOpen = (d) => (metric(d, "open") ? metric(d, "open").value > 0.5 : null);
export const position = (d) => metric(d, "position")?.value ?? null;
export const temperature = (d) => metric(d, "temperature")?.value ?? null;
export const batteryLow = (d) => (metric(d, "battery_low")?.value ?? 0) > 0.5;

export function isStale(d) {
  const state = d.status?.state;
  return state === "unreachable" || (state === "connecting" && d.last_seen == null);
}

const oneDecimal = (c) => `${c.toFixed(1).replace(".", ",")} °C`;

export function watts(w) {
  if (Math.abs(w) >= 1000) return `${(w / 1000).toFixed(2).replace(".", ",")} kW`;
  if (Math.abs(w) >= 10) return `${Math.round(w)} W`;
  return `${w.toFixed(1).replace(".", ",")} W`;
}

export const openLabel = (open) => (open ? "Ouverte" : "Fermée");

/** Pictogramme choisi par l'utilisateur, sinon déduit de ce que l'appareil fait. */
export function symbolOf(d) {
  if (d.info.icon) return d.info.icon;
  const caps = d.info.caps;
  const types = (d.info.device_types ?? []).join(" ");
  if (caps.contact) return "Door";
  if (caps.cover) return "Shutter";
  if (caps.temperature) return "Thermometer";
  if (caps.power || (caps.on_off && types.includes("Prise"))) return "Plug";
  if (types.includes("Lampe")) return "Light";
  if (types.includes("Interrupteur")) return "Button";
  return null;
}

// Les appareils d'une extension (volets Somfy…) ont des identifiants dans cette plage
// (protocol::events::EXTENSION_ID_MIN..=MAX) ; ils sont en texte, car ils dépassent 2^53.
const EXTENSION_MIN = 0xffffffef00000000n;
const EXTENSION_MAX = 0xffffffefffffffffn;
export function isExtensionDevice(d) {
  try {
    const n = BigInt(d.id);
    return n >= EXTENSION_MIN && n <= EXTENSION_MAX;
  } catch {
    return false;
  }
}

/** Un volet d'extension sans retour d'état (RTS) : ce qu'on affiche est le dernier ordre donné par
 *  Ostal, pas l'état réel ; il ne sait qu'ouvrir et fermer (ni arrêt, ni mouvement en cours). */
export const isAssumedCover = (d) => Boolean(d.info.caps.cover) && !d.info.caps.cover_position && isExtensionDevice(d);

export const ASSUMED_NOTE = "d'après le dernier ordre d'Ostal";

const coverIsOpen = (d) => {
  const p = position(d);
  return p != null ? p > 0 : d.cover_motion === "opening";
};
const coverIsMoving = (d, expect) =>
  (expect && expect.motion) || d.cover_motion === "opening" || d.cover_motion === "closing";

function coverValue(d, expectedMotion) {
  if (isAssumedCover(d)) {
    const p = position(d);
    return p == null ? "Inconnu" : p > 0 ? "Ouvert" : "Fermé";
  }
  const motion = expectedMotion ?? d.cover_motion;
  const arrow = motion === "opening" ? " ▲" : motion === "closing" ? " ▼" : "";
  const p = position(d);
  let base;
  if (p != null && p <= 0) base = "Fermé";
  else if (p != null && p >= 100) base = "Ouvert";
  else if (p != null) base = `${Math.round(p)} %`;
  else if (d.info.caps.cover_position) base = NO_VALUE;
  else base = arrow ? "" : "▲ ▼";
  return `${base}${arrow}`.trim();
}

/**
 * La tuile d'un appareil. `expect` : une commande qui vient de partir (retour visuel immédiat).
 * action : "toggle" | "cover-open" | "cover-close" | "cover-stop" | "detail".
 */
export function tileOf(d, expect) {
  const caps = d.info.caps;
  const stale = isStale(d);
  const on = expect?.on ?? isOn(d);
  const symbol = symbolOf(d);
  let icon;
  let iconWarn = false;
  switch (symbol) {
    case "Light": icon = on ? ICONS.lightOn : ICONS.lightOff; break;
    case "Plug": icon = on ? ICONS.plugOn : ICONS.plugOff; break;
    case "Door":
    case "Window": {
      const open = stale ? null : isOpen(d);
      const window_ = symbol === "Window";
      icon = open ? (window_ ? ICONS.windowOpen : ICONS.doorOpen) : (window_ ? ICONS.windowClosed : ICONS.doorClosed);
      iconWarn = open === true;
      break;
    }
    case "Shutter": icon = shutterIcon(stale ? null : position(d)); break;
    case "Thermometer": icon = ICONS.thermometer; break;
    case "Button": icon = ICONS.button; break;
    default: icon = caps.temperature ? ICONS.thermometer : ICONS.generic;
  }
  let value = null;
  let valueWarn = false;
  let small = null; // { kind: "" | "warn" | "err", text }
  if (stale) {
    small = d.status?.state === "connecting" ? { kind: "", text: "connexion…" } : { kind: "err", text: UNREACHABLE };
  } else if (caps.temperature) {
    const t = temperature(d);
    value = t == null ? null : oneDecimal(t);
    const h = metric(d, "humidity");
    if (h) small = { kind: "", text: `${Math.round(h.value)} %` };
  } else if (caps.contact) {
    const open = isOpen(d);
    if (open != null) { value = openLabel(open); valueWarn = open; }
  } else if (caps.cover) {
    value = coverValue(d, expect?.motion);
    if (isAssumedCover(d) && position(d) != null) small = { kind: "", text: ASSUMED_NOTE };
  } else if (caps.on_off) {
    if (on === true) value = metric(d, "power") ? watts(metric(d, "power").value) : "Allumée";
    else value = on === false ? "Éteinte" : NO_VALUE;
  } else if (caps.power) {
    value = metric(d, "power") ? watts(metric(d, "power").value) : null;
  } else if (symbol === "Button") {
    value = "Bouton";
  }
  const low = batteryLow(d) && !stale;
  if (low) small = { kind: "warn", text: "pile faible" }; // le mot remplace l'humidité

  let action = "detail";
  if (!stale) {
    if (caps.cover) {
      // Un volet sans retour d'état ne s'arrête pas : le tap l'ouvre ou le ferme, d'après son
      // dernier ordre.
      action = !isAssumedCover(d) && coverIsMoving(d, expect) ? "cover-stop" : coverIsOpen(d) ? "cover-close" : "cover-open";
    } else if (symbol === "Light" && caps.on_off) {
      action = "toggle"; // seules les lumières se basculent d'un tap : une prise peut alimenter un frigo
    }
  }
  return { icon, iconWarn, value, valueWarn, small, lit: symbol === "Light" && on === true, dim: stale, lowBattery: low, action };
}

/** Un pont expose d'autres appareils, ou se déclare « Passerelle ». */
function bridgeIds(devices) {
  const ids = new Set();
  for (const d of devices.values()) {
    const b = d.info.bridge;
    if (b && devices.has(b.node_id)) ids.add(b.node_id);
    if ((d.info.device_types ?? []).includes("Passerelle")) ids.add(d.id);
  }
  return ids;
}

/** Pièce d'un appareil : la première pose qui tombe dans une pièce (HomePlan::room_of). */
export function roomOf(plan, id) {
  const inRoom = (floor, item) => {
    const rooms = floor.rooms ?? [];
    for (let i = rooms.length - 1; i >= 0; i--) {
      const r = rooms[i];
      if (item.x >= r.x && item.x <= r.x + r.w && item.y >= r.y && item.y <= r.y + r.h) {
        return { floor, room: r };
      }
    }
    return null;
  };
  for (const floor of plan?.floors ?? []) {
    for (const item of floor.items ?? []) {
      if (item.kind?.type !== "Device" || item.kind.node_id !== id) continue;
      const hit = inRoom(floor, item);
      if (hit) return hit;
    }
  }
  // Un volet qui équipe une porte ou une fenêtre est dans la pièce de cette ouverture.
  const link = (plan?.shutters ?? []).find((l) => String(l.node_id) === String(id));
  if (link) {
    for (const floor of plan?.floors ?? []) {
      const item = (floor.items ?? []).find((i) => String(i.id) === String(link.id));
      const hit = item && inRoom(floor, item);
      if (hit) return hit;
    }
  }
  return null;
}

/** Les pièces (dans l'ordre du plan), « Sans pièce », et à part les ponts. */
export function groups(devices, plan) {
  const bridges = bridgeIds(devices);
  const byName = (a, b) => devices.get(a).info.name.toLowerCase().localeCompare(devices.get(b).info.name.toLowerCase(), "fr") || (a < b ? -1 : 1);
  const perRoom = new Map();
  const loose = [];
  for (const id of devices.keys()) {
    if (bridges.has(id)) continue;
    const hit = roomOf(plan, id);
    if (!hit) { loose.push(id); continue; }
    const key = `${hit.floor.id}/${hit.room.id}`;
    if (!perRoom.has(key)) perRoom.set(key, []);
    perRoom.get(key).push(id);
  }
  const result = [];
  const floors = plan?.floors ?? [];
  for (const floor of floors) {
    for (const room of floor.rooms ?? []) {
      const key = `${floor.id}/${room.id}`;
      const ids = perRoom.get(key);
      if (ids) {
        result.push({ key, title: room.name, note: floors.length > 1 ? floor.name : null, ids: ids.sort(byName) });
      }
    }
  }
  if (loose.length) result.push({ key: "loose", title: "Sans pièce", note: null, ids: loose.sort(byName) });
  return { groups: result, bridges: [...bridges].sort(), averages: roomAverages(devices, plan) };
}

/** Température moyenne de chaque pièce (capteurs joignables), arrondie à la décimale affichée. */
export function roomAverages(devices, plan) {
  const sums = new Map();
  for (const d of devices.values()) {
    const t = temperature(d);
    if (t == null || isStale(d)) continue;
    const hit = roomOf(plan, d.id);
    if (!hit) continue;
    const key = `${hit.floor.id}/${hit.room.id}`;
    const e = sums.get(key) ?? [0, 0];
    sums.set(key, [e[0] + t, e[1] + 1]);
  }
  const out = new Map();
  for (const [key, [sum, n]] of sums) out.set(key, Math.round((sum / n) * 10) / 10);
  return out;
}

/** Palier de température le plus proche (16 ou moins : bleu ; 24 ou plus : rouge). */
export function tempClass(celsius) {
  const step = Math.max(16, Math.min(24, Math.round(celsius / 2) * 2));
  return `t${step}`;
}

export const formatTemperature = oneDecimal;

// ---------------------------------------------------------------------------
// La phrase d'état : jumelle de `protocol::status` (crates/protocol/src/status.rs) ; les mêmes
// textes, mot pour mot, essayés par tiles.test.mjs avec les mêmes cas.
// ---------------------------------------------------------------------------

/** Le nom est entre guillemets français : « « Lampe d'Adam » est injoignable. »,
 *  « « A » et « B » sont injoignables. », « « A », « B » et 1 autre sont injoignables. » ; pour des
 *  caméras, « La caméra « X » est injoignable. » et « Les caméras … ». */
export function unreachablePhrase(names, cameras = false) {
  const one = cameras ? "La caméra " : "";
  const many = cameras ? "Les caméras " : "";
  if (names.length === 0) return "";
  if (names.length === 1) return `${one}« ${names[0]} » est injoignable.`;
  if (names.length === 2) return `${many}« ${names[0]} » et « ${names[1]} » sont injoignables.`;
  const others = names.length - 2;
  return `${many}« ${names[0]} », « ${names[1]} » et ${others} ${others > 1 ? "autres" : "autre"} sont injoignables.`;
}

/** Le seuil d'une panne d'ensemble (jumelle de `protocol::status::dropped_together`) : au moins 3
 *  appareils, dont 80 % ou plus injoignables au même moment. */
export function droppedTogether(unreachable, total) {
  return total >= 3 && unreachable <= total && unreachable * 10 >= total * 8;
}

/** « Tous les appareils ont décroché en même temps : … » (ou « La plupart des appareils … »). */
export function droppedTogetherPhrase(all) {
  const lead = all ? "Tous les" : "La plupart des";
  return `${lead} appareils ont décroché en même temps : le Mac n'est sans doute plus sur le réseau de la maison (Wi-Fi, IPv6). Vérifiez le Wi-Fi du Mac.`;
}

/** Le titre pour `n` points (catégories) à regarder. */
export function headline(n) {
  if (n === 0) return "La maison va bien.";
  if (n === 1) return "Une chose à regarder";
  if (n === 2) return "Deux choses à regarder";
  return `${n} choses à regarder`;
}

/** « 10 appareils, tous joignables. » (le détail quand tout va bien). */
export function allReachable(devices) {
  if (devices === 0) return "Aucun appareil.";
  if (devices === 1) return "1 appareil, joignable.";
  return `${devices} appareils, tous joignables.`;
}

/**
 * Les points à regarder : une catégorie qui demande attention, jamais un appareil. `points` :
 * [{ kind: "devices" | "together" | "cameras" | "other", names?: [], all?: bool, text?: "" }]. Le détail est la phrase du
 * premier point non vide, les appareils passant d'abord, puis les caméras, puis les autres.
 */
export function summarize(points, deviceCount) {
  const rank = { devices: 0, together: 0, cameras: 1, other: 2 };
  const phrase = (p) => {
    if (p.kind === "other") return String(p.text ?? "").trim();
    if (p.kind === "together") return droppedTogetherPhrase(Boolean(p.all));
    return unreachablePhrase(p.names ?? [], p.kind === "cameras");
  };
  const real = points.filter((p) => phrase(p) !== "");
  const first = real.reduce((best, p) => (best === null || rank[p.kind] < rank[best.kind] ? p : best), null);
  return {
    count: real.length,
    title: headline(real.length),
    detail: first ? phrase(first) : allReachable(deviceCount),
  };
}

/** Un appareil « injoignable » au sens de la phrase d'état : le serveur l'a déclaré tel. Un
 *  appareil qui se connecte encore n'est pas à regarder. */
export const isUnreachable = (d) => d.status?.state === "unreachable";

/**
 * La phrase d'état de l'accueil : `devices` est la Map de l'app, `cameras` la liste du serveur.
 * Les ponts n'entrent ni dans le compte ni dans les noms (comme sur le Mac). Rend
 * { title, detail, count, ok }.
 */
export function statusSummary(devices, cameras = []) {
  const bridges = bridgeIds(devices);
  const shown = [...devices.values()].filter((d) => !bridges.has(d.id));
  const byName = (a, b) => a.localeCompare(b, "fr");
  const down = shown.filter(isUnreachable).map((d) => d.info.name).sort(byName);
  const points = [
    droppedTogether(down.length, shown.length)
      ? { kind: "together", all: down.length === shown.length }
      : { kind: "devices", names: down },
    { kind: "cameras", names: (cameras ?? []).filter((c) => c.status?.state === "unreachable").map((c) => c.name).sort(byName) },
  ];
  const s = summarize(points, shown.length);
  return { ...s, ok: s.count === 0 };
}

/** La ligne d'alerte de Maison (une seule, 44 pt) : `null` quand tout répond. Un appareil : « Garage ne
 *  répond plus » ; plusieurs : « 2 appareils ne répondent plus ». Les ponts n'entrent pas dans le compte
 *  (comme `statusSummary`). `ids` : les appareils concernés, par nom, le premier ouvre sa fiche.
 *  Texte propre à l'app web (lexique : « ne répond plus »), à ne pas confondre avec `unreachablePhrase`,
 *  jumelle de `protocol::status`. */
export function alertLine(devices) {
  const bridges = bridgeIds(devices);
  const byName = (a, b) => a.info.name.localeCompare(b.info.name, "fr");
  const down = [...devices.values()].filter((d) => !bridges.has(d.id) && isUnreachable(d)).sort(byName);
  if (!down.length) return null;
  return {
    count: down.length,
    ids: down.map((d) => d.id),
    text: down.length === 1 ? `${down[0].info.name} ne répond plus` : `${down.length} appareils ne répondent plus`,
  };
}

/** « 18:42 », l'heure locale d'un instant en millisecondes. */
export function clockText(ms) {
  const d = new Date(ms);
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
}

/** « depuis 18:02 » : depuis quand un appareil est injoignable (d'après `last_seen`, en secondes) ;
 *  `null` quand le serveur ne sait pas (jamais répondu) : on ne dit rien plutôt qu'une heure fausse. */
export function unreachableSince(d) {
  return d.last_seen ? `depuis ${clockText(d.last_seen * 1000)}` : null;
}

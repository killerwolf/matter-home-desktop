// App web Ostal : Maison (pièces en tuiles), Températures, Caméras, Plan. Sans framework, sans build.
//
// Plan du fichier (la refonte iPhone se fait par lots ; chacun a son point d'entrée ici) :
//   - état, événements, commandes, toast, alerte de confirmation   (coquille)
//   - Maison : renderDevices / roomElement / tileElement / patchTile                 (LOT 2 : tuiles de pièce)
//   - Températures : renderTemps (temps.js) ; Plan : renderPlan (plan.js)          (LOT 4 et LOT 5)
//   - Caméras : renderCameras, plein écran, événements de détection                    (LOT 4)
//   - Feuille générique (showSheet / closeSheet / glisser), fiche d'appareil (renderSheet) (LOT 3 : fiches)
//   - Feuille Mode, Réglages et ses pages                                               (coquille)
//   - Navigation, ligne d'alerte, démarrage à froid, connexion, démarrage              (coquille)
import * as api from "./api.js";
import { ICONS, eventIcon, modeIcon, mountIcons } from "./icons.js";
import {
  CLICK_GUARD_MS, EXPECT_TTL_MS, alertLine, batteryLow, clockText, formatTemperature, groups, isAssumedCover, isOn, isStale, position,
  tempClass, temperature, tileOf, unreachableSince, watts,
} from "./tiles.js";
import { lineChart, rangeOf } from "./charts.js";
import { mountTemps } from "./temps.js";
import { mountPlan } from "./plan.js";
import { createPlayer, createSnapshot, webCodecsSupported } from "./cameras.js";
import { classesText, createThumbCache, deleteEvent, descriptionText, loadEvents, niveauLabel, playClip, whenText } from "./events.js";
import { DEFAULT_MODE, LOST_MODE_NOTE, MODES, cameraOff, effect, isMode, modeChangeNotice, modeLabel, offText } from "./mode.js";
import * as push from "./push.js";
import { countValue, lastSeenShort, sortConnections, viaShort } from "./connections.js";
import * as presence from "./presence.js";
import * as agents from "./agents.js";
import * as ext from "./extensions.js";
import { ANDROID_NOTE, SHORTCUT_NAMES, copyLater, installedValue, isAndroid, myTokens, originInfo, prepareShortcuts, prepareWidget, sinceText, tokenHere, widgetsValue } from "./widgets.js";

const $ = (sel) => document.querySelector(sel);
const view = $("#view");

// ---------------------------------------------------------------------------
// État de la maison (le serveur est la source de vérité ; ici, une copie vivante)
// ---------------------------------------------------------------------------
const state = {
  devices: new Map(), // id (texte) -> { id, info, status, last_seen, mode, latest, open_since, cover_motion }
  plan: null,
  cameras: [],
  mode: DEFAULT_MODE, // le mode global de la maison, tenu par le serveur
  hasMode: false, // le serveur a annoncé un mode : sinon la pastille reste cachée
  connection: "connecting", // « connecting », « connected » ou « lost » (voir api.connectEvents)
  loaded: false,
  updatedAt: null, // l'heure du dernier état ou événement reçu (« À jour à 18:42 »)
  lostAt: null, // la liaison perdue après avoir été établie : la ligne d'alerte « Plus de connexion à la maison »
  startedAt: null, // l'instant du démarrage (squelettes pendant 3 s, puis « Plus de connexion à la maison »)
  presence: null, // GET /api/presence/people : { people, auto_mode, box_link, updated_at } ; null : rien à montrer (pas de box, serveur plus ancien)
  weather: null, // GET /api/weather : { enabled, place, reading: { temperature, humidity, pressure, at }, failing } ; null : rien à montrer (extension éteinte ou serveur plus ancien)
  phones: null, // GET /api/wifi/phones : { linked, box_link, mine, free } (noms seulement)
  requests: [], // GET /api/agent-requests : les demandes d'agents d'IA qui attendent mon accord (cartes de agents.js)
  tokens: null, // GET /api/tokens : mes accès { items: [{ id, kind, label, created }], label, public_origin } (Réglages › Raccourcis et widget)
};
const expects = new Map(); // id -> { on, motion, at, acked, req, timer }
let tab = "devices";
let events = null;

function deviceFrom(view) {
  const latest = {};
  for (const r of view.latest ?? []) latest[r.metric] = { value: r.value, at: r.at };
  return {
    id: view.device.node_id, info: view.device, status: view.status, last_seen: view.last_seen ?? null,
    mode: view.mode ?? null, latest, open_since: view.open_since ?? null, cover_motion: view.cover_motion ?? null,
  };
}

function applySnapshot(s) {
  state.devices = new Map(s.devices.map((v) => { const d = deviceFrom(v); return [d.id, d]; }));
  state.plan = s.plan;
  state.cameras = s.cameras ?? [];
  state.hasMode = isMode(s.mode);
  state.mode = state.hasMode ? s.mode : DEFAULT_MODE;
  state.loaded = true;
  state.updatedAt = Date.now();
  scheduleRender(true);
}

function applyEvent(e) {
  state.updatedAt = Date.now();
  const d = (id) => state.devices.get(id);
  switch (e.type) {
    case "device_updated": {
      const old = d(e.device.node_id);
      if (old) old.info = e.device;
      else state.devices.set(e.device.node_id, deviceFrom({ device: e.device, status: { state: "connecting" } }));
      scheduleRender(true);
      return;
    }
    case "device_removed": state.devices.delete(e.node_id); scheduleRender(true); return;
    case "status": if (d(e.node_id)) d(e.node_id).status = e.status; break;
    case "seen": if (d(e.node_id)) d(e.node_id).last_seen = e.at; break;
    case "mode": if (d(e.node_id)) d(e.node_id).mode = e.mode; break;
    case "reading": {
      const dev = d(e.node_id);
      if (!dev) return;
      if (e.metric === "open" && dev.latest.open?.value !== e.value) dev.open_since = e.at;
      dev.latest[e.metric] = { value: e.value, at: e.at };
      break;
    }
    case "cover_motion": if (d(e.node_id)) d(e.node_id).cover_motion = e.motion; break;
    case "plan_changed": state.plan = e.plan; scheduleRender(true); return;
    case "cameras_changed": state.cameras = e.cameras; scheduleRender(true); return;
    case "mode_changed": {
      // Un changement venu d'ailleurs (raccourci, automatisation, autre app) : une notification
      // brève dit d'où il vient. Pas pour celui que cette app vient de demander.
      const notice = e.mode !== state.mode ? modeChangeNotice(e.mode, e.source, modeRequested) : null;
      if (e.mode === modeRequested) modeRequested = null;
      if (isMode(e.mode)) state.mode = e.mode;
      if (notice) showModeNotice(notice);
      scheduleRender(true);
      loadPresence();
      return;
    }
    case "detection": {
      // Un passage commence (« en cours »), se met à jour, se termine, ou reçoit sa description
      // (même `id` à chaque fois) : en tête de liste, sans relancer les vidéos de l'onglet. La
      // capture change à chaque mise à jour d'un passage en cours et à sa fin (pas quand seule
      // la description arrive) : on l'oublie, sinon la vignette resterait périmée.
      const before = detections.list.find((x) => x.id === e.event.id);
      // Même comparaison que le client de bureau : l'état « en cours » ou la fin du passage ont
      // changé.
      if (!before || before.in_progress !== e.event.in_progress || before.end !== e.event.end) thumbs.forget(e.event.id);
      detections.list = [e.event, ...detections.list.filter((x) => x.id !== e.event.id)].slice(0, 60);
      if (tab === "cameras") renderDetections();
      return;
    }
    default: return;
  }
  settleExpect(e.node_id);
  scheduleRender(false);
}

// ---------------------------------------------------------------------------
// Commandes : retour visuel immédiat, jamais de double envoi
// ---------------------------------------------------------------------------
let requestCounter = 0;

function expectSettled(dev, e) {
  return (e.on == null || isOn(dev) === e.on) && (e.motion == null || dev.cover_motion === e.motion);
}

function settleExpect(id) {
  const e = expects.get(id);
  const dev = state.devices.get(id);
  if (e && dev && e.acked && expectSettled(dev, e)) clearExpect(id);
}

function clearExpect(id) {
  const e = expects.get(id);
  if (!e) return;
  clearTimeout(e.timer);
  expects.delete(id);
  scheduleRender(false);
}

/** Une notification brève, posée au-dessus de la barre d'onglets (jamais sur le titre) : une seule à la
 *  fois. `error` : bord rouge, icône ; `retry` : un bouton « Réessayer » qui refait le geste manqué. */
let toastTimer = null;
function toast(text, { error = false, retry = null } = {}) {
  document.querySelector(".toast")?.remove();
  clearTimeout(toastTimer);
  const node = make("div", `toast${error ? " error" : ""}`);
  node.setAttribute("role", error ? "alert" : "status");
  node.append(icon(error ? "errorX" : "info"), make("span", "toast-text", text));
  if (retry) {
    const again = make("button", "", "Réessayer");
    again.type = "button";
    again.addEventListener("click", () => { node.remove(); clearTimeout(toastTimer); retry(); });
    node.appendChild(again);
  }
  document.body.appendChild(node);
  toastTimer = setTimeout(() => node.remove(), retry ? 8000 : 4000);
}

/** La confirmation d'un geste qu'on ne défait pas : un dialogue [Annuler][action] dont les deux
 *  boutons se partagent la largeur (le dialogue natif ne peut pas nommer ses boutons). Rend une
 *  promesse : `true` si l'action est choisie. Annuler a le focus ; Échap et le fond annulent aussi. */
let confirmDone = null; // ferme le dialogue ouvert avec une réponse
function askConfirm({ title, text, action, plain = false }) {
  if (confirmDone) return Promise.resolve(false);
  return new Promise((resolve) => {
    const box = $("#confirm");
    const opener = document.activeElement;
    $("#confirm-title").textContent = title;
    $("#confirm-text").textContent = text;
    const ok = $("#confirm-ok");
    ok.textContent = action;
    ok.classList.toggle("plain", plain);
    const finish = (answer) => {
      confirmDone = null;
      box.hidden = true;
      $("#sheet").inert = false;
      box.removeEventListener("click", onBackdrop);
      $("#confirm-cancel").removeEventListener("click", onCancel);
      ok.removeEventListener("click", onOk);
      if (opener && document.contains(opener) && !opener.closest("[hidden]")) opener.focus();
      resolve(answer);
    };
    const onCancel = () => finish(false);
    const onOk = () => finish(true);
    const onBackdrop = (e) => { if (e.target === box) finish(false); };
    box.addEventListener("click", onBackdrop);
    $("#confirm-cancel").addEventListener("click", onCancel);
    ok.addEventListener("click", onOk);
    confirmDone = finish;
    $("#sheet").inert = true; // la feuille derrière devient inerte (ni focus ni lecteur d'écran)
    box.hidden = false;
    $("#confirm-cancel").focus();
  });
}

/** Le texte d'une erreur de l'API : « Plus de connexion à la maison. » quand le réseau manque (le `detail` d'une
 *  erreur réseau est la phrase d'avant, `HOUSE_SILENT`), sinon ce que dit le serveur, sinon `fallback`. */
function reasonOf(error, fallback) {
  return error?.status === 0 ? `${api.LOST_TITLE}.` : (error?.detail || fallback);
}

/** Un changement de mode venu d'ailleurs : « Mode Absent · raccourci iPhone », une notification brève. */
function showModeNotice(text) {
  toast(text);
}

/** Envoie une commande. Une tuile avec une commande en cours ignore un nouveau tap (ni double
 *  envoi, ni annulation par un double-tap) ; la tuile montre aussitôt l'effet attendu. Liaison perdue :
 *  les contrôles sont inertes (rien ne part, aucun message d'échec : la ligne d'alerte le dit déjà). */
async function sendCommand(dev, kind, command, expectation) {
  if (state.lostAt) return;
  const id = dev.id;
  const existing = expects.get(id);
  if (existing && (!existing.acked || Date.now() - existing.at < CLICK_GUARD_MS)) return;
  const e = { ...expectation, at: Date.now(), acked: false, req: ++requestCounter };
  e.timer = setTimeout(() => clearExpect(id), EXPECT_TTL_MS);
  clearTimeout(existing?.timer);
  expects.set(id, e);
  scheduleRender(false);
  try {
    await api.request("POST", `/api/devices/${id}/${kind}`, { command });
    if (expects.get(id)?.req === e.req) { e.acked = true; settleExpect(id); }
  } catch (error) {
    if (expects.get(id)?.req === e.req) clearExpect(id);
    if (error.code !== "unauthorized") toast("Commande non envoyée.", { error: true, retry: () => sendCommand(dev, kind, command, expectation) });
  }
}

/** Ce qu'on attend d'un ordre de volet : un mouvement, sauf pour un volet sans retour d'état
 *  (Somfy RTS), qui n'en annonce jamais. */
const coverExpect = (dev, motion) => (isAssumedCover(dev) ? {} : { motion });

function actOn(dev, action) {
  const e = expects.get(dev.id);
  const on = e?.on ?? isOn(dev);
  switch (action) {
    case "toggle": return sendCommand(dev, "on-off", on ? "Off" : "On", { on: !on });
    case "cover-open": return sendCommand(dev, "cover", "Open", coverExpect(dev, "opening"));
    case "cover-close": return sendCommand(dev, "cover", "Close", coverExpect(dev, "closing"));
    case "cover-stop": return sendCommand(dev, "cover", "Stop", { motion: "stopped" });
    default: return openDetail(dev.id);
  }
}

// ---------------------------------------------------------------------------
// Rendu : appareils
// ---------------------------------------------------------------------------
let renderQueued = false;
let structureDirty = true;
function scheduleRender(structure) {
  structureDirty ||= structure;
  if (renderQueued) return;
  renderQueued = true;
  requestAnimationFrame(() => { renderQueued = false; render(); });
}

const make = (tag, className, text) => {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
};
/** Un pictogramme de ICONS (chaîne fixe du code, jamais une donnée de la maison). */
const icon = (name, className = "ico") => {
  const node = make("span", className);
  node.innerHTML = ICONS[name] ?? "";
  return node;
};

function tileElement(id) {
  const b = document.createElement("button");
  b.type = "button";
  b.className = "tile";
  b.dataset.id = id;
  b.innerHTML = `<span class="icon"></span><span class="name"></span><span class="value"><span class="ico">${ICONS.blocked}</span><span class="vtext"></span></span><span class="small"></span>`;
  return b;
}

function patchTile(b, dev, bridgeCount) {
  const expect = expects.get(dev.id);
  const live = expect && Date.now() - expect.at < EXPECT_TTL_MS ? expect : null;
  const t = bridgeCount != null
    ? { icon: ICONS.bridge, iconWarn: false, value: `${bridgeCount} appareil${bridgeCount > 1 ? "s" : ""}`, valueWarn: false, small: isStale(dev) ? { kind: "err", text: "injoignable" } : null, lit: false, dim: isStale(dev), action: "detail" }
    : tileOf(dev, live);
  // Injoignable : le mot prend la place de la valeur (orange, avec son icône), pas de seconde ligne.
  const unreachable = t.small?.kind === "err";
  const valueText = unreachable ? t.small.text : (t.value ?? "");
  // Injoignable : « depuis 18:02 » dessous (d'après last_seen), rien si le serveur ne sait pas.
  const since = unreachable && dev.status?.state === "unreachable" ? unreachableSince(dev) : null;
  const small = unreachable ? (since ? { kind: "err", text: since } : null) : t.small;
  b.classList.toggle("lit", t.lit);
  b.classList.toggle("unreach", unreachable);
  b.classList.toggle("pending", Boolean(live) && !live.acked);
  b.dataset.action = t.action;
  const ico = b.querySelector(".icon");
  if (ico._html !== t.icon) { ico.innerHTML = t.icon; ico._html = t.icon; }
  ico.classList.toggle("warn", t.iconWarn);
  const nameEl = b.querySelector(".name");
  nameEl.textContent = dev.info.name;
  b.title = dev.info.name; // le nom complet, quand la ligne le coupe
  b.querySelector(".vtext").textContent = valueText;
  const value = b.querySelector(".value");
  value.classList.toggle("warn", t.valueWarn);
  value.classList.toggle("off", valueText === "Éteinte");
  const note = b.querySelector(".small");
  note.textContent = small?.text ?? "";
  note.className = `small ${small?.kind ?? ""}`;
  b.setAttribute("aria-label", [dev.info.name, valueText, small?.text].filter(Boolean).join(", "));
}

let presenceTimer = null;
/** Qui est à la maison : à l'ouverture, au retour de l'app, à chaque changement de mode et toutes les
 *  minutes (la box est relevée toutes les deux minutes). Un serveur plus ancien n'a pas la route :
 *  on ne montre rien, sans erreur. */
async function loadPresence() {
  if (!api.hasToken()) return;
  try {
    state.presence = await api.request("GET", "/api/presence/people");
  } catch (error) {
    if (presence.isMissingRoute(error)) state.presence = null;
    // Autre échec (réseau coupé) : on garde ce qu'on savait.
  }
  scheduleRender(false);
}

function startPresence() {
  clearInterval(presenceTimer);
  loadPresence();
  loadWeather();
  presenceTimer = setInterval(() => { if (!document.hidden) { loadPresence(); loadWeather(); } }, 60_000);
}

/** La météo extérieure (GET /api/weather), pour l'étiquette du plan : en même temps que la présence. */
async function loadWeather() {
  if (!api.hasToken()) return;
  try {
    state.weather = await api.request("GET", "/api/weather");
  } catch (error) {
    if (ext.isMissingRoute(error)) state.weather = null;
    // Autre échec (réseau coupé) : on garde ce qu'on savait.
  }
  scheduleRender(false);
}

function stopPresence() {
  clearInterval(presenceTimer);
  presenceTimer = null;
  state.presence = null;
  state.weather = null;
  state.phones = null;
  closePhonePick();
}

// ---- « Demandes à valider » : l'accord d'une personne pour un agent d'IA ----------------------------

const requestUi = { busy: new Set(), error: new Map(), timer: null, tick: null };

/** La carte « Demandes à valider » : une section par demande, tout en texte brut (`textContent`). Elle
 *  passe avant l'état de la maison : une demande expire au bout de 5 minutes. */
function patchRequests() {
  const slot = $("#requests-slot");
  if (!slot) return;
  const cards = state.loaded && !state.lostAt ? state.requests : [];
  slot.hidden = cards.length === 0;
  if (!cards.length) { slot._key = ""; return; }
  const key = JSON.stringify([cards, [...requestUi.busy], [...requestUi.error]]);
  if (slot._key === key) return;
  slot._key = key;
  const title = make("h2", "requests-title", cards.length > 1 ? "Demandes à valider" : "Demande à valider");
  const list = make("div", "requests");
  for (const c of cards) {
    const section = make("section", "card request");
    section.setAttribute("aria-label", agents.titleOf(c));
    const head = make("div", "request-head");
    head.append(make("strong", "", agents.titleOf(c)), make("span", "request-left", agents.remainingText(c.expires)));
    head.lastChild.dataset.expires = String(c.expires);
    section.append(head, make("p", "request-text", c.text));
    if (c.details.length) {
      const why = make("ul", "request-why");
      for (const d of c.details) why.appendChild(make("li", "", d));
      section.appendChild(why);
    }
    const rules = agents.rulesText(c.rules);
    if (rules) section.appendChild(make("p", "request-rules", rules));
    const error = requestUi.error.get(c.id);
    if (error) {
      const p = make("p", "request-error", error);
      p.setAttribute("role", "alert");
      section.appendChild(p);
    }
    const busy = requestUi.busy.has(c.id);
    const row = make("div", "request-actions");
    const approve = make("button", "primary", "Autoriser");
    approve.type = "button";
    approve.disabled = busy;
    approve.setAttribute("aria-label", `Autoriser la demande de ${c.agent}`);
    approve.addEventListener("click", () => decideRequest(c.id, "approve"));
    const refuse = make("button", "btn", "Refuser");
    refuse.type = "button";
    refuse.disabled = busy;
    refuse.setAttribute("aria-label", `Refuser la demande de ${c.agent}`);
    refuse.addEventListener("click", () => decideRequest(c.id, "refuse"));
    row.append(approve, refuse);
    section.appendChild(row);
    list.appendChild(section);
  }
  slot.replaceChildren(title, list);
}

async function decideRequest(id, verb) {
  requestUi.busy.add(id);
  requestUi.error.delete(id);
  scheduleRender(false);
  try {
    await api.request("POST", `/api/agent-requests/${id}/${verb}`);
    state.requests = state.requests.filter((c) => c.id !== id);
  } catch (error) {
    requestUi.error.set(id, agents.decisionError(error));
  }
  requestUi.busy.delete(id);
  scheduleRender(false);
  loadRequests();
}

/** Les demandes en attente : à l'ouverture, au retour de l'app, et toutes les 5 s tant qu'il y en a
 *  une (20 s sinon). Un serveur plus ancien n'a pas la route : rien à montrer, sans erreur. */
async function loadRequests() {
  if (!api.hasToken()) return;
  clearTimeout(requestUi.timer);
  // Page cachée : on ne relit pas (le retour de l'app le fait), on repasse plus tard.
  if (document.hidden) {
    requestUi.timer = setTimeout(loadRequests, agents.refreshDelay(state.requests));
    return;
  }
  try {
    state.requests = agents.requestCards(await api.request("GET", "/api/agent-requests"));
  } catch (error) {
    if (agents.isMissingRoute(error)) state.requests = [];
    // Autre échec (réseau coupé) : on garde ce qu'on savait.
  }
  for (const id of [...requestUi.error.keys()]) if (!state.requests.some((c) => c.id === id)) requestUi.error.delete(id);
  scheduleRender(false);
  clearTimeout(requestUi.timer);
  requestUi.timer = setTimeout(loadRequests, agents.refreshDelay(state.requests));
}

/** Le compte à rebours : chaque seconde, seulement le texte ; une demande expirée disparaît. */
function tickRequests() {
  if (!state.requests.length) return;
  const now = Date.now() / 1000;
  if (state.requests.some((c) => c.expires <= now)) {
    state.requests = state.requests.filter((c) => c.expires > now);
    scheduleRender(false);
    return;
  }
  for (const el of document.querySelectorAll("#requests-slot [data-expires]")) {
    el.textContent = agents.remainingText(Number(el.dataset.expires), now);
  }
}

function startRequests() {
  clearTimeout(requestUi.timer);
  clearInterval(requestUi.tick);
  loadRequests();
  requestUi.tick = setInterval(tickRequests, 1000);
}

function stopRequests() {
  clearTimeout(requestUi.timer);
  clearInterval(requestUi.tick);
  requestUi.timer = requestUi.tick = null;
  requestUi.busy.clear();
  requestUi.error.clear();
  state.requests = [];
}

// ---- « Lequel est votre téléphone ? » (première connexion, ou « Mon téléphone ») ----------------------

const pick = { open: false, first: false, choice: "", phones: null, busy: false, error: "", asked: false };

async function loadPhones(refresh = false) {
  try {
    state.phones = await api.request(refresh ? "POST" : "GET", refresh ? "/api/wifi/refresh" : "/api/wifi/phones");
    pick.error = "";
  } catch (error) {
    if (presence.isMissingRoute(error)) state.phones = null;
    else if (refresh) pick.error = "La liste n'a pas pu être actualisée.";
  }
  pick.phones = state.phones;
  scheduleRender(true);
  if (pick.open) renderPhonePick();
  return state.phones;
}

/** Après la connexion : si une box est reliée et que la personne n'a pas encore son téléphone, on
 *  demande une fois par ouverture (et pas avant une semaine si elle a dit « plus tard »). */
async function maybeAskPhone() {
  const phones = await loadPhones();
  if (pick.asked || !presence.shouldAskPhone(phones, presence.readLater())) return;
  pick.asked = true;
  openPhonePick(true);
}

function openPhonePick(first) {
  pick.open = true;
  pick.first = first;
  pick.phones = state.phones;
  pick.choice = state.phones?.mine ? state.phones.mine.toLowerCase() : "";
  pick.error = "";
  closeSheet();
  $("#phone-pick").hidden = false;
  document.documentElement.classList.add("noscroll");
  renderPhonePick();
  $("#pick-body").querySelector("input[type=radio]:checked, input[type=radio]")?.focus();
}

function closePhonePick() {
  pick.open = false;
  const el = $("#phone-pick");
  if (el) el.hidden = true;
  document.documentElement.classList.remove("noscroll");
}

/** La page « Lequel est votre téléphone ? » (maquette `Mob-Connexion-etats`) : grand titre, une phrase, la
 *  liste des téléphones vus sur le Wi-Fi, « Actualiser la liste », « Plus tard » (première fois), puis le
 *  bouton, grisé tant qu'aucun téléphone n'est choisi (aucune phrase d'explication en plus). */
function renderPhonePick() {
  const t = presence.chooserTexts(pick.phones);
  const list = presence.listWithMine(pick.phones);
  const body = $("#pick-body");
  const keep = body.scrollTop;
  $("#pick-cancel").hidden = pick.first;
  body.replaceChildren();
  const heading = make("h1", "pick-title", t.title);
  heading.id = "pick-heading";
  body.append(heading, make("p", "pick-intro", t.intro));
  if (list.length) {
    const group = make("div", "list pick-list");
    group.setAttribute("role", "radiogroup");
    group.setAttribute("aria-label", t.listTitle);
    for (const name of list) {
      const row = make("label", "row check");
      const input = make("input");
      input.type = "radio";
      input.name = "tel";
      input.value = name.toLowerCase();
      input.checked = pick.choice === name.toLowerCase();
      input.disabled = pick.busy;
      input.addEventListener("change", () => { pick.choice = input.value; pick.error = ""; renderPhonePick(); });
      const box = make("span", "cb");
      box.append(input, make("span", "box"));
      row.append(box, make("span", "row-text", name));
      group.appendChild(row);
    }
    body.appendChild(group);
  } else {
    const empty = make("p", "pick-empty", t.empty);
    empty.setAttribute("role", "status");
    body.appendChild(empty);
  }
  const links = make("div", "pick-links");
  const refresh = make("button", "ghost", t.refresh);
  refresh.type = "button";
  refresh.disabled = pick.busy;
  refresh.addEventListener("click", async () => { pick.busy = true; renderPhonePick(); await loadPhones(true); pick.busy = false; renderPhonePick(); });
  links.appendChild(refresh);
  if (pick.first) {
    const later = make("button", "ghost", t.later);
    later.type = "button";
    later.addEventListener("click", () => { presence.writeLater(); closePhonePick(); });
    links.appendChild(later);
  }
  body.appendChild(links);
  if (pick.error) { const e = make("p", "error", pick.error); e.setAttribute("role", "alert"); body.appendChild(e); }
  body.scrollTop = keep;
  const confirm = $("#pick-confirm");
  confirm.textContent = t.confirm;
  confirm.disabled = pick.busy || !pick.choice || !list.some((n) => n.toLowerCase() === pick.choice);
}

async function confirmPhonePick() {
  if (pick.busy || !pick.choice) return;
  const name = (presence.listWithMine(pick.phones).find((n) => n.toLowerCase() === pick.choice)) ?? pick.choice;
  if (pick.phones?.mine && pick.phones.mine.toLowerCase() === name.toLowerCase()) { closePhonePick(); return; }
  pick.busy = true;
  pick.error = "";
  renderPhonePick();
  try {
    state.phones = await api.request("PUT", "/api/wifi/phone", { phone: name });
    presence.clearLater();
    pick.busy = false;
    closePhonePick();
    scheduleRender(true);
    loadPresence();
  } catch (error) {
    pick.busy = false;
    pick.error = presence.chooseError(error);
    await loadPhones();
    renderPhonePick();
  }
}

function roomElement(key, title, note) {
  const section = make("article", "room");
  section.dataset.room = key;
  const head = make("div", "room-head");
  head.appendChild(make("h3", "", title));
  // La température moyenne de la pièce, juste à côté de son nom ; l'étage vient après.
  const pill = make("span", "pill");
  pill.hidden = true;
  head.appendChild(pill);
  if (note) head.appendChild(make("span", "note", note));
  section.appendChild(head);
  return section;
}

/** LOT 2 : la page Maison. Rien avant la première pièce (ni état, ni présence, ni météo, ni « Installer »,
 *  ni titre « Pièces ») : la ligne d'alerte est posée par `patchAlert`, hors de `#view`. Seule exception,
 *  la demande d'un agent d'IA qui attend l'accord d'une personne (rare, 5 minutes). Les tuiles de pièce
 *  ci-dessous sont encore celles d'avant la refonte. */
function renderDevices() {
  const layout = groups(state.devices, state.plan);
  const signature = JSON.stringify([layout.groups.map((g) => [g.key, g.title, g.ids]), layout.bridges, state.devices.size === 0]);
  if (structureDirty || view._signature !== signature || view._tab !== "devices") {
    view._signature = signature;
    view._tab = "devices";
    view.replaceChildren();
    const requestsSlot = make("div");
    requestsSlot.id = "requests-slot";
    requestsSlot.hidden = true;
    view.appendChild(requestsSlot);
    if (state.devices.size === 0) view.appendChild(make("p", "empty", "Aucun appareil sur ce serveur. Ajoutez-en depuis l'app Ostal sur le Mac."));
    const rooms = make("div", "rooms");
    rooms.id = "rooms";
    view.appendChild(rooms);
    for (const g of layout.groups) {
      const section = roomElement(g.key, g.title, g.note);
      for (const id of g.ids) section.appendChild(tileElement(id));
      rooms.appendChild(section);
    }
    if (layout.bridges.length) {
      // Les ponts forment un dernier bloc, comme une pièce.
      const section = roomElement("bridges", "Ponts", null);
      delete section.dataset.room;
      section.classList.add("bridges");
      for (const id of layout.bridges) { const t = tileElement(id); t.dataset.bridge = "1"; section.appendChild(t); }
      rooms.appendChild(section);
    }
    structureDirty = false;
  }
  for (const section of view.querySelectorAll(".room[data-room]")) {
    const avg = layout.averages.get(section.dataset.room);
    const pill = section.querySelector(".pill");
    pill.hidden = avg == null;
    if (avg != null) { pill.textContent = formatTemperature(avg); pill.className = `pill ${tempClass(avg)}`; }
  }
  for (const b of view.querySelectorAll(".tile")) {
    const dev = state.devices.get(b.dataset.id);
    if (!dev) continue;
    const count = b.dataset.bridge
      ? [...state.devices.values()].filter((o) => o.info.bridge?.node_id === dev.id).length
      : null;
    patchTile(b, dev, count);
  }
  // La pièce prend la teinte Lueur s'il y a une lampe allumée, la bordure orange s'il y a un appareil injoignable.
  for (const section of view.querySelectorAll(".room")) {
    section.classList.toggle("lit", Boolean(section.querySelector(".tile.lit")));
    section.classList.toggle("alert", Boolean(section.querySelector(".tile.unreach")));
  }
  // La liaison est perdue : les dernières valeurs restent (atténuées), les contrôles sont inertes.
  $("#rooms")?.classList.toggle("stale", Boolean(state.lostAt));
  patchRequests();
  if (sheetId) renderSheet();
}

// ---------------------------------------------------------------------------
// Rendu : températures (tous les capteurs sur un seul graphique, voir temps.js)
// ---------------------------------------------------------------------------
const historyCache = new Map(); // id -> { at, points } (courbe 24 h de la fiche d'un appareil)
const HISTORY_TTL_MS = 60_000;

async function loadHistory(id) {
  const cached = historyCache.get(id);
  if (cached && Date.now() - cached.at < HISTORY_TTL_MS) return cached.points;
  const until = Math.floor(Date.now() / 1000);
  const response = await api.request("GET", `/api/devices/${id}/history?since=${until - 86400}&until=${until}&metrics=temperature&buckets=144`);
  const points = (response?.points ?? []).filter((p) => p.metric === "temperature");
  historyCache.set(id, { at: Date.now(), points });
  return points;
}

let temps = null;

function stopTemps() {
  temps?.destroy();
  temps = null;
}

/** Les thermomètres (hors ponts), avec leur pièce et leur état actuel. */
function tempSensors() {
  const out = [];
  for (const g of groups(state.devices, state.plan).groups) {
    for (const id of g.ids) {
      const d = state.devices.get(id);
      if (!d?.info.caps.temperature) continue;
      out.push({
        id, label: d.info.name, room: g.key === "loose" ? null : g.title,
        stale: isStale(d), current: temperature(d), mode: d.mode,
      });
    }
  }
  return out;
}

function renderTemps() {
  const sensors = tempSensors();
  const signature = JSON.stringify(sensors.map((s) => [s.id, s.label, s.room]));
  if (view._tab === "temps" && temps && view._tempSignature === signature) { temps.refreshLive(); return; }
  stopTemps();
  view._tab = "temps";
  view._tempSignature = signature;
  view.replaceChildren();
  if (!sensors.length) {
    const p = document.createElement("p");
    p.className = "empty";
    p.textContent = state.loaded ? "Aucun thermomètre sur ce serveur." : "Chargement…";
    view.appendChild(p);
    return;
  }
  temps = mountTemps(view, { request: api.request, getSensors: tempSensors });
}

// ---------------------------------------------------------------------------
// Rendu : plan de la maison (lecture seule ; un tap sur un appareil ouvre la même feuille de
// détail que la page Appareils, voir plan.js)
// ---------------------------------------------------------------------------
let plan = null;

function stopPlan() {
  plan?.destroy();
  plan = null;
}

function renderPlan() {
  if (!plan || view._tab !== "plan") {
    stopPlan();
    view.replaceChildren();
    view._tab = "plan";
    plan = mountPlan(view, {
      getPlan: () => state.plan,
      getDevices: () => state.devices,
      getCameras: () => state.cameras,
      getWeather: () => (state.loaded ? ext.weatherCard(state.weather) : null),
      getExpect: (id) => expects.get(id) ?? null,
      get loaded() { return state.loaded; },
      onOpenDevice: (id) => openDetail(id),
      onOpenCameras: () => selectTab("cameras"),
    });
  } else plan.update();
  if (sheetId) renderSheet();
}

// ---------------------------------------------------------------------------
// Rendu : caméras (vignettes en flux réduit ; un clic passe une vignette en plein écran,
// en flux principal)
// ---------------------------------------------------------------------------
let players = [];
let camCards = []; // { el, cam, canvas, msg, fs, playable, thumb, player, snap, visible }
let thumbObserver = null;
const camSignature = () => JSON.stringify(state.cameras.map((c) => [c.id, c.name, c.status?.state, c.has_sub_stream, cameraOff(c, state.mode)]));
let camsDirty = false; // la grille est à refaire à la sortie du plein écran
let fullCam = null; // { id, card, player, mode: "api" | "css", pushed }
const MAX_THUMBNAILS = 4; // au plus 4 vignettes lues en même temps (décodeurs, WebSockets, batterie)

function stopPlayers() {
  thumbObserver?.disconnect();
  thumbObserver = null;
  players.forEach((p) => p.stop());
  players = [];
  camCards = [];
}

/** Ajuste les vignettes lues : celles qui sont à l'écran, quatre au plus, et aucune pendant un
 *  plein écran (le flux principal prend la place). */
function reconcileCams() {
  const visible = fullCam ? [] : camCards.filter((c) => c.visible);
  const live = new Set(visible.filter((c) => c.thumb).slice(0, MAX_THUMBNAILS));
  // Les vignettes à l'écran qui ne lisent pas de flux (pas de flux réduit, ou au-delà du plafond)
  // montrent l'image fixe du serveur, rafraîchie toutes les 20 s.
  const still = new Set(visible.filter((c) => !live.has(c)));
  // Flux actif : le libellé « En direct » (ou « Image fixe · HH:MM ») sous le nom ; sinon le message au centre.
  const showMsg = (c, st, stillImage) => {
    c.msg.textContent = st.text;
    c.msg.hidden = st.kind === "live";
    c.state.textContent = st.kind !== "live" ? "" : stillImage ? `Image fixe · ${clockText(Date.now())} · Touchez pour ouvrir` : "En direct";
  };
  for (const c of camCards) {
    if (live.has(c) && !c.player) {
      c.snap?.stop();
      players = players.filter((p) => p !== c.snap);
      c.snap = null;
      c.player = createPlayer(c.cam.id, "sub", c.canvas, (st) => showMsg(c, st, false));
      players.push(c.player);
    } else if (!live.has(c) && c.player) {
      c.player.stop();
      players = players.filter((p) => p !== c.player);
      c.player = null;
    }
    if (still.has(c) && !c.snap && !c.player) {
      c.snap = createSnapshot(c.cam.id, c.canvas, (st) => showMsg(c, st, true));
      players.push(c.snap);
    } else if (!still.has(c) && c.snap) {
      c.snap.stop();
      players = players.filter((p) => p !== c.snap);
      c.snap = null;
    }
    if (!c.player && !c.snap) {
      c.state.textContent = "";
      c.msg.hidden = false;
      c.msg.textContent = c.thumb ? "En attente…" : "Touchez pour ouvrir";
    }
  }
}

// ---------------------------------------------------------------------------
// Événements de détection (ticket n° 18), sous les caméras
// ---------------------------------------------------------------------------
const detections = { list: [], status: null, loaded: false, error: "", box: null, at: 0 };
const thumbs = createThumbCache();

/** La liste n'est relue qu'à l'entrée dans l'onglet (au plus une fois par minute) ; ensuite, les
 *  événements `detection` du WebSocket la complètent. */
function maybeRefreshDetections() {
  if (!detections.loaded || Date.now() - detections.at > 60_000) refreshDetections();
}

async function refreshDetections() {
  detections.at = Date.now();
  try {
    const r = await loadEvents();
    if (r === null) { detections.status = null; detections.error = "absent"; }
    else { detections.list = r.events ?? []; detections.status = r.detection ?? null; detections.error = ""; }
  } catch (error) {
    detections.error = reasonOf(error, "Événements indisponibles pour l'instant");
  }
  detections.loaded = true;
  if (tab === "cameras") renderDetections();
}

function renderDetections() {
  const box = detections.box;
  if (!box || !document.contains(box)) return;
  box.replaceChildren();
  if (detections.error === "absent") return; // serveur sans détection : rien à montrer
  const h = document.createElement("h2");
  h.className = "ev-title";
  h.textContent = "Événements";
  box.appendChild(h);
  const st = detections.status;
  if (st && !st.available) {
    const p = document.createElement("p");
    p.className = "ev-note";
    p.textContent = `Détection ${st.engine || "désactivée"}.`;
    box.appendChild(p);
  } else if (st?.paused) {
    const p = document.createElement("p");
    p.className = "ev-note";
    p.textContent = "Détection suspendue : le serveur est surchargé.";
    box.appendChild(p);
  }
  if (detections.error) {
    const p = document.createElement("p");
    p.className = "ev-note";
    p.textContent = detections.error;
    box.appendChild(p);
  }
  if (!detections.list.length) {
    const p = document.createElement("p");
    p.className = "empty";
    p.textContent = detections.loaded ? "Aucun événement ces 7 derniers jours." : "Chargement…";
    box.appendChild(p);
    return;
  }
  thumbs.newRender();
  const ul = document.createElement("ul");
  ul.className = "ev-list";
  for (const ev of detections.list) {
    const li = document.createElement("li");
    const b = document.createElement("button");
    b.type = "button";
    b.className = "ev";
    b.dataset.event = ev.id;
    // La capture, ou à défaut le pictogramme de la classe, sur un fond sombre.
    const thumb = make("span", "thumb");
    thumb.setAttribute("aria-hidden", "true");
    const pic = make("span", "ico");
    pic.innerHTML = eventIcon(ev.classes);
    thumb.appendChild(pic);
    const canvas = document.createElement("canvas");
    canvas.width = 160; canvas.height = 90;
    canvas.hidden = true;
    thumb.appendChild(canvas);
    const text = make("span", "ev-text");
    text.appendChild(make("strong", "", `${classesText(ev)} · ${ev.camera_name}${ev.in_progress ? " · en cours" : ""}`));
    text.appendChild(make("span", "", whenText(ev.start)));
    if (ev.description) text.appendChild(make("span", "ev-desc", descriptionText(ev)));
    const level = niveauLabel(ev.niveau);
    if (level) {
      // Le niveau a toujours son mot et son icône : « normal », « suspect » (orange), « critique » (rouge).
      const row = make("span", `ev-level niv-${ev.niveau}`);
      row.append(icon(ev.niveau === 0 ? "okCircle" : ev.niveau === 1 ? "alert" : "errorX"), level);
      text.appendChild(row);
    }
    b.append(thumb, text);
    b.addEventListener("click", () => openEvent(ev));
    li.appendChild(b);
    ul.appendChild(li);
    thumbs.draw(ev.id, canvas).then((ok) => { if (ok) canvas.hidden = false; });
  }
  box.appendChild(ul);
}

let releaseClip = null;

function openEvent(ev) {
  closeSheet();
  $("#sheet-title").textContent = `${classesText(ev)} · ${ev.camera_name}`;
  const body = $("#sheet-body");
  body.replaceChildren();
  const when = document.createElement("p");
  when.className = "ev-note";
  when.textContent = `${whenText(ev.start)} · score ${Math.round((ev.score ?? 0) * 100)} %`
    + (ev.in_progress ? " · en cours : le clip sera prêt à la fin du passage" : "")
    + (ev.has_clip ? ` · clip ${Math.round(ev.clip_s ?? 0)} s` : "");
  const shot = document.createElement("canvas");
  shot.className = "ev-shot";
  body.append(when, shot);
  if (ev.description) {
    const desc = document.createElement("p");
    desc.className = `ev-description${niveauLabel(ev.niveau) ? ` niv-${ev.niveau}` : ""}`;
    const niveau = niveauLabel(ev.niveau);
    desc.textContent = niveau ? `${descriptionText(ev)} (menace : ${niveau})` : descriptionText(ev);
    body.append(desc);
  }
  thumbs.draw(ev.id, shot).then((ok) => { if (!ok) shot.hidden = true; });
  if (ev.has_clip) {
    const video = document.createElement("video");
    video.className = "ev-clip";
    video.controls = true;
    video.playsInline = true;
    video.muted = true;
    video.hidden = true;
    const load = document.createElement("button");
    load.type = "button";
    load.textContent = "Lire le clip";
    load.addEventListener("click", async () => {
      load.disabled = true;
      load.textContent = "Chargement du clip…";
      try {
        releaseClip?.();
        releaseClip = await playClip(ev.id, video);
        shot.hidden = true;
        video.hidden = false;
        load.remove();
        video.play().catch(() => {});
      } catch (error) {
        load.disabled = false;
        load.textContent = error?.detail ? `Clip indisponible : ${error.detail}` : "Clip indisponible, réessayer";
      }
    });
    body.append(video, load);
  }
  const del = document.createElement("button");
  del.type = "button";
  del.className = "btn danger-btn";
  del.textContent = "Supprimer l'événement";
  del.addEventListener("click", async () => {
    const text = `${classesText(ev)} · ${ev.camera_name}, ${whenText(ev.start)}. La capture et le clip sont effacés.`;
    if (!await askConfirm({ title: "Supprimer l'événement ?", text, action: "Supprimer l'événement" })) return;
    try {
      await deleteEvent(ev.id);
      detections.list = detections.list.filter((x) => x.id !== ev.id);
      thumbs.forget(ev.id);
      closeSheet();
      renderDetections();
    } catch (error) {
      del.textContent = error?.detail ? `Suppression impossible : ${reasonOf(error)}` : "Suppression impossible";
    }
  });
  body.appendChild(del);
  showSheet();
}

function renderCameras() {
  view._tab = "cameras";
  stopPlayers();
  view.replaceChildren();
  if (!webCodecsSupported()) {
    const b = document.createElement("p");
    b.className = "banner";
    b.textContent = "Ce navigateur ne sait pas décoder la vidéo (WebCodecs). Sur iPhone et iPad, il faut iOS 17 ou plus récent.";
    view.appendChild(b);
  }
  detections.box = document.createElement("section");
  detections.box.className = "events";
  detections.box.setAttribute("aria-label", "Événements de détection");
  maybeRefreshDetections();
  if (!state.cameras.length) {
    const p = document.createElement("p");
    p.className = "empty";
    p.textContent = state.loaded ? "Aucune caméra sur ce serveur." : "Chargement…";
    view.appendChild(p);
    view.appendChild(detections.box);
    return;
  }
  const grid = document.createElement("div");
  grid.className = "cams";
  for (const cam of state.cameras) {
    const el = document.createElement("div");
    el.className = "cam";
    el.dataset.camera = cam.id;
    const canvas = document.createElement("canvas");
    const msg = document.createElement("div");
    msg.className = "msg";
    const cap = document.createElement("div");
    cap.className = "cap";
    const capName = document.createElement("strong");
    capName.textContent = cam.name;
    const capState = document.createElement("span");
    capState.className = "cap-state";
    cap.append(capName, capState);
    el.append(canvas, msg, cap);
    grid.appendChild(el);
    // Éteinte dans le mode actuel : ni flux ni image fixe (le serveur les refuserait).
    if (cameraOff(cam, state.mode)) { msg.textContent = offText(state.mode); continue; }
    const online = cam.status?.state === "online";
    if (!online) { msg.textContent = cam.status?.state === "unreachable" ? "Caméra injoignable" : "Vérification…"; continue; }
    if (!webCodecsSupported()) { msg.textContent = "Vidéo non prise en charge"; continue; }
    // Lisible : une icône « plein écran » en surimpression, et toute la vignette est cliquable.
    const fs = document.createElement("button");
    fs.type = "button";
    fs.className = "cam-fs";
    fs.setAttribute("aria-label", `${cam.name} : plein écran`);
    fs.innerHTML = ICONS.fullscreenEnter;
    el.appendChild(fs);
    el.classList.add("ok");
    const thumb = Boolean(cam.has_sub_stream);
    msg.textContent = thumb ? "En attente…" : "Touchez pour ouvrir";
    camCards.push({ el, cam, canvas, msg, state: capState, fs, playable: true, thumb, player: null, snap: null, visible: false });
  }
  view.appendChild(grid);
  view.appendChild(detections.box);
  renderDetections();
  if (!camCards.length || !api.hasToken()) return;

  // Seules les vignettes à l'écran sont lues.
  thumbObserver = new IntersectionObserver((entries) => {
    for (const entry of entries) {
      const c = camCards.find((x) => x.el === entry.target);
      if (c) c.visible = entry.isIntersecting;
    }
    reconcileCams();
  }, { rootMargin: "100px" });
  camCards.forEach((c) => thumbObserver.observe(c.el));
}

// ---- Plein écran -----------------------------------------------------------
// L'API Fullscreen sur la vignette (le conteneur, pour que les icônes en surimpression
// restent visibles). Sur iPhone, Safari ne l'offre pas pour un élément qui n'est pas une vidéo :
// repli en plein écran CSS (l'élément devient fixe et couvre tout l'écran). Le bouton retour du
// navigateur et Échap quittent dans les deux cas.
const fsSupported = () => Boolean(document.fullscreenEnabled || document.webkitFullscreenEnabled);
const fsElement = () => document.fullscreenElement || document.webkitFullscreenElement || null;

function requestFs(el) {
  const fn = el.requestFullscreen || el.webkitRequestFullscreen;
  if (!fn) return Promise.reject(new Error("plein écran indisponible"));
  try { return Promise.resolve(fn.call(el)); } catch (error) { return Promise.reject(error); }
}

function leaveFs() {
  const fn = document.exitFullscreen || document.webkitExitFullscreen;
  try { Promise.resolve(fn?.call(document)).catch(() => {}); } catch { /* déjà sorti */ }
}

/** Plein écran CSS : tout ce qui est derrière devient inerte (ni focus, ni lecteur d'écran). */
function setBackgroundInert(card, on) {
  for (let node = card; node && node.id !== "app"; node = node.parentElement) {
    for (const sibling of node.parentElement?.children ?? []) if (sibling !== node) sibling.inert = on;
  }
  for (const sibling of document.body.children) if (sibling.id !== "app" && !sibling.contains(card)) sibling.inert = on;
}

function useCssFullscreen(full) {
  full.mode = "css";
  setBackgroundInert(full.card.el, true);
  full.card.el.classList.add("cssfull");
  document.documentElement.classList.add("noscroll");
}

function enterFull(id) {
  if (fullCam) return;
  const card = camCards.find((c) => c.cam.id === id && c.playable);
  if (!card) return;
  // La demande part tout de suite : le navigateur ne l'accepte que dans le geste de l'utilisateur.
  const pending = fsSupported() ? requestFs(card.el) : null;
  const full = { id, card, player: null, mode: pending ? "api" : "css", pushed: false };
  fullCam = full;
  reconcileCams(); // les vignettes s'arrêtent, le flux principal prend la place
  card.el.classList.add("full");
  card.fs.innerHTML = ICONS.fullscreenExit;
  card.fs.setAttribute("aria-label", `${card.cam.name} : quitter le plein écran`);
  card.msg.hidden = false;
  card.msg.textContent = "Connexion…";
  full.player = createPlayer(card.cam.id, "main", card.canvas, (s) => { card.msg.textContent = s.text; card.msg.hidden = s.kind === "live"; });
  if (pending) pending.catch(() => { if (fullCam === full) useCssFullscreen(full); });
  else useCssFullscreen(full);
  try { history.pushState({ fullCamera: id }, ""); full.pushed = true; } catch { /* sans historique : Échap et le bouton restent */ }
  card.fs.focus({ preventScroll: true });
}

function exitFull() {
  const full = fullCam;
  if (!full) return;
  fullCam = null;
  full.player?.stop();
  if (fsElement()) leaveFs();
  const { card } = full;
  card.el.classList.remove("full", "cssfull");
  setBackgroundInert(card.el, false);
  document.documentElement.classList.remove("noscroll");
  card.fs.innerHTML = ICONS.fullscreenEnter;
  card.fs.setAttribute("aria-label", `${card.cam.name} : plein écran`);
  // Retour au flux réduit (ou au message d'attente pour une caméra sans flux réduit).
  card.msg.hidden = false;
  card.msg.textContent = card.thumb ? "En attente…" : "Touchez pour ouvrir";
  if (full.pushed && history.state?.fullCamera !== undefined) history.back();
  if (camsDirty && tab === "cameras") {
    camsDirty = false;
    renderCameras();
    view._camSignature = camSignature();
  } else if (document.contains(card.el)) { reconcileCams(); card.fs.focus({ preventScroll: true }); }
}

function onFullscreenChange() {
  // Sortie par Échap ou par le geste du système : on revient au flux réduit.
  if (fullCam?.mode === "api" && !fsElement()) exitFull();
}
document.addEventListener("fullscreenchange", onFullscreenChange);
document.addEventListener("webkitfullscreenchange", onFullscreenChange);
window.addEventListener("popstate", () => {
  if (!fullCam) return;
  fullCam.pushed = false; // l'entrée d'historique est déjà retirée
  exitFull();
});

// ---------------------------------------------------------------------------
// Feuille générique : une carte posée en bas, à la hauteur de son contenu (plafonnée : au-delà, le
// contenu défile dans la feuille). Poignée, titre, « Fermer ». Elle se ferme par « Fermer », par le
// voile, par Échap, ou en la tirant vers le bas par la poignée ou la barre de titre. Le fond devient
// inerte et le focus reste dans la feuille, puis revient à ce qui l'a ouverte. Contenus : la fiche d'un
// appareil (LOT 3), un événement de caméra, le mode, Réglages et ses pages.
// ---------------------------------------------------------------------------
let sheetId = null;
let sheetOpener = null;
const sheetEl = $("#sheet");

/** Affiche la feuille. `size` : « tall » pour les pages de Réglages (presque tout l'écran), sinon à la
 *  hauteur du contenu. */
function showSheet(size = "") {
  if (sheetEl.hidden) sheetOpener = document.activeElement;
  sheetEl.classList.toggle("tall", size === "tall");
  sheetEl.classList.remove("settling");
  sheetEl.style.removeProperty("transform");
  $("#sheet-back").hidden = !settingsUi.open || settingsUi.page === "root";
  $("#sheet-body").scrollTop = 0;
  sheetEl.hidden = false;
  $("#sheet-backdrop").hidden = false;
  $("#app").inert = true;
  sheetEl.setAttribute("tabindex", "-1");
  $("#sheet-close").focus();
}

function closeSheet() {
  releaseClip?.();
  releaseClip = null;
  const wasOpen = !sheetEl.hidden;
  sheetEl.hidden = true;
  $("#sheet-backdrop").hidden = true;
  $("#app").inert = false;
  delete $("#sheet-body").dataset.id;
  sheetId = null;
  pushUi.open = false;
  modeUi.open = false;
  connUi.open = false;
  extUi.open = false;
  widgetsUi.open = false;
  extUi.page = null;
  settingsUi.open = false;
  settingsUi.page = "root";
  settingsUi.rows = null;
  if (wasOpen) {
    const target = sheetOpener;
    sheetOpener = null;
    if (target && document.contains(target) && !target.closest("[hidden]")) target.focus();
  }
}

/** Tirer la feuille vers le bas : elle suit le doigt ; lâchée assez bas ou assez vite, elle se ferme,
 *  sinon elle remonte. Seuls la poignée et la barre de titre tirent (le contenu garde son défilement). */
function enableSheetDrag() {
  let drag = null;
  const settle = () => { sheetEl.classList.add("settling"); sheetEl.style.removeProperty("transform"); };
  for (const handle of [$("#sheet-grab"), $("#sheet-bar")]) {
    handle.addEventListener("pointerdown", (e) => {
      if (e.button > 0 || e.target.closest("button")) return;
      drag = { id: e.pointerId, y: e.clientY, at: e.timeStamp, dy: 0 };
      handle.setPointerCapture?.(e.pointerId);
      sheetEl.classList.remove("settling");
    });
    handle.addEventListener("pointermove", (e) => {
      if (!drag || e.pointerId !== drag.id) return;
      drag.dy = Math.max(0, e.clientY - drag.y);
      sheetEl.style.transform = `translateY(${drag.dy}px)`;
    });
    const end = (cancelled) => (e) => {
      if (!drag || e.pointerId !== drag.id) return;
      const { dy, at } = drag;
      drag = null;
      const speed = dy / Math.max(1, e.timeStamp - at); // px par ms
      if (!cancelled && (dy > Math.min(140, sheetEl.offsetHeight / 3) || (dy > 24 && speed > 0.6))) closeSheet();
      else settle();
    };
    handle.addEventListener("pointerup", end(false));
    handle.addEventListener("pointercancel", end(true));
  }
}
enableSheetDrag();

function openDetail(id) {
  if (!state.devices.has(id)) return;
  sheetId = id;
  renderSheet(true);
  showSheet();
}

function button(label, onClick, active) {
  const b = document.createElement("button");
  b.type = "button";
  b.textContent = label;
  if (active) b.classList.add("active");
  b.addEventListener("click", onClick);
  return b;
}

/** Le texte de la fiche : la grande valeur, et sous elle la pièce et ce qui se passe. */
function sheetTexts(dev, t) {
  const err = t.small?.kind === "err";
  const parts = [groupTitle(dev.id)];
  if (dev.cover_motion === "opening") parts.push("Ouverture en cours");
  else if (dev.cover_motion === "closing") parts.push("Fermeture en cours");
  if (t.small && !err) parts.push(dev.info.caps.temperature && !t.lowBattery ? `Humidité ${t.small.text}` : t.small.text);
  return {
    value: err ? t.small.text : (t.value ?? ""),
    warn: err || t.valueWarn,
    lit: t.lit,
    sub: parts.filter(Boolean).join(" · "),
  };
}

function renderSheet(rebuild) {
  const dev = state.devices.get(sheetId);
  if (!dev) { closeSheet(); return; }
  const t = tileOf(dev, null);
  const texts = sheetTexts(dev, t);
  $("#sheet-title").textContent = dev.info.name;
  const body = $("#sheet-body");
  const lost = Boolean(state.lostAt); // la liaison est perdue : les commandes de la fiche sont inertes (LOT 3 : à refaire avec la fiche)
  if (!rebuild && body.dataset.id === dev.id && body.dataset.lost === String(lost)) {
    // Mise à jour en place : la valeur et l'état des boutons, sans refaire la feuille.
    const v = body.querySelector(".sheet-value");
    v.textContent = texts.value;
    v.hidden = texts.value === "";
    v.classList.toggle("warn", texts.warn);
    v.classList.toggle("lit", texts.lit);
    body.querySelector(".sheet-sub").textContent = texts.sub;
    for (const b of body.querySelectorAll("[data-power]")) b.setAttribute("aria-pressed", String((t.lit || isOn(dev) === true) === (b.dataset.power === "on")));
    return;
  }
  body.dataset.id = dev.id;
  body.dataset.lost = String(lost);
  const frag = document.createDocumentFragment();
  const value = document.createElement("div");
  value.className = `sheet-value${texts.warn ? " warn" : ""}${texts.lit ? " lit" : ""}`;
  value.textContent = texts.value;
  value.hidden = texts.value === "";
  const sub = document.createElement("div");
  sub.className = "muted sheet-sub";
  sub.textContent = texts.sub;
  frag.append(value, sub);

  const caps = dev.info.caps;
  const controls = document.createElement("div");
  controls.className = "controls";
  controls.setAttribute("role", "group");
  controls.setAttribute("aria-label", `Commandes de ${dev.info.name}`);
  const stale = isStale(dev);
  if (caps.on_off && !stale) {
    const on = button("Allumer", () => sendCommand(dev, "on-off", "On", { on: true }));
    const off = button("Éteindre", () => sendCommand(dev, "on-off", "Off", { on: false }));
    on.dataset.power = "on";
    off.dataset.power = "off";
    for (const b of [on, off]) b.setAttribute("aria-pressed", String((isOn(dev) === true) === (b.dataset.power === "on")));
    controls.append(on, off);
  }
  if (caps.cover && !stale) {
    controls.append(button("Ouvrir", () => sendCommand(dev, "cover", "Open", coverExpect(dev, "opening"))));
    // Un volet RTS (Somfy) ne s'arrête pas en route : ouvrir et fermer seulement.
    if (!isAssumedCover(dev)) controls.append(button("Arrêter", () => sendCommand(dev, "cover", "Stop", { motion: "stopped" })));
    controls.append(button("Fermer", () => sendCommand(dev, "cover", "Close", coverExpect(dev, "closing"))));
  }
  for (const b of controls.querySelectorAll("button")) b.disabled = lost;
  if (controls.children.length) frag.appendChild(controls);

  if (caps.temperature) {
    const plot = document.createElement("div");
    frag.appendChild(plot);
    const end = Math.floor(Date.now() / 1000);
    const id = dev.id;
    loadHistory(id).then((points) => {
      if (sheetId !== id) return;
      const series = [{ colorIndex: 1, points: points.map((p) => ({ at: p.at, value: p.value })) }];
      const range = rangeOf(series);
      if (range) {
        const r = document.createElement("div");
        r.className = "range muted";
        r.textContent = `min ${formatTemperature(range.lo)} · max ${formatTemperature(range.hi)} · 24 h`;
        plot.appendChild(r);
      }
      plot.appendChild(lineChart(series, end - 86400, end));
    }).catch(() => { plot.className = "w-note"; plot.textContent = "Historique indisponible."; });
  }

  const details = document.createElement("details");
  const summary = document.createElement("summary");
  summary.textContent = "Informations techniques";
  const dl = document.createElement("dl");
  dl.className = "tech";
  const rows = [
    ["Pièce", groupTitle(dev.id)],
    ["Type", (dev.info.device_types ?? []).join(", ") || null],
    ["Fabricant", dev.info.vendor], ["Produit", dev.info.product],
    ["Nœud", dev.id],
    ["Liaison", dev.status?.state === "online" ? "joignable" : dev.status?.state === "connecting" ? "connexion…" : "injoignable"],
    ["Dernière communication", dev.last_seen ? new Date(dev.last_seen * 1000).toLocaleString("fr-FR") : null],
    ["Pile", dev.latest.battery ? `${Math.round(dev.latest.battery.value)} %${batteryLow(dev) ? " (faible)" : ""}` : batteryLow(dev) ? "faible" : null],
    ["Puissance", dev.latest.power ? watts(dev.latest.power.value) : null],
    ["Position", position(dev) != null ? `${Math.round(position(dev))} %` : null],
  ];
  for (const [k, v] of rows) {
    if (v == null || v === "") continue;
    const dt = document.createElement("dt"); dt.textContent = k;
    const dd = document.createElement("dd"); dd.textContent = v;
    dl.append(dt, dd);
  }
  details.append(summary, dl);
  frag.appendChild(details);
  const via = dev.info.bridge && state.devices.get(dev.info.bridge.node_id);
  if (via) frag.appendChild(make("p", "w-note", `Exposé par ${via.info.name}.`));
  body.replaceChildren(frag);
}

function groupTitle(id) {
  return groups(state.devices, state.plan).groups.find((g) => g.ids.includes(id))?.title ?? null;
}

// ---------------------------------------------------------------------------
// Réglages : une feuille en liste groupée derrière « ⋯ » (Maison), deux groupes sans titre, puis des
// pages qui s'empilent DANS la même feuille (« ‹ Retour »). Chaque page a son identifiant
// (`#sheet-body[data-id]`) et son drapeau `xUi.open` : une réponse qui arrive après qu'on a quitté la
// page ne repeint jamais la page d'à côté.
// ---------------------------------------------------------------------------
const settingsUi = { open: false, page: "root", rows: null };
const PAGE_TITLES = { notifications: "Notifications", widgets: "Raccourcis et widget", extensions: "Extensions", account: "Compte" };

/** Une rangée de liste groupée (44 pt) : le texte, la valeur à droite, le chevron. Un `<button>` : elle
 *  ouvre une page ou agit. */
function listRow({ id, label, value = "", onClick, danger = false, chevron = true }) {
  const row = make("button", `row${danger ? " danger" : ""}`);
  row.type = "button";
  if (id) row.id = id;
  row.append(make("span", "row-text", label));
  if (!danger) row.appendChild(make("span", "row-value", value));
  if (chevron) row.appendChild(icon("chevron", "ico chev"));
  row.addEventListener("click", onClick);
  return row;
}

/** Une rangée « libellé + interrupteur » (51 × 31) : le vrai champ est transparent, dessus. */
function switchRow(label, checked, onChange, { disabled = false } = {}) {
  const row = make("label", "row");
  const input = make("input");
  input.type = "checkbox";
  input.setAttribute("role", "switch");
  input.checked = checked;
  input.disabled = disabled;
  input.addEventListener("change", () => onChange(input.checked, input));
  const sw = make("span", "toggle");
  sw.append(input, make("span", "track"));
  row.append(make("span", "row-text", label), sw);
  return row;
}

/** Une rangée « case + libellé » (24 pt). */
function checkRow(label, checked, onChange, { disabled = false } = {}) {
  const row = make("label", "row check");
  const input = make("input");
  input.type = "checkbox";
  input.checked = checked;
  input.disabled = disabled;
  input.addEventListener("change", () => onChange(input.checked, input));
  const box = make("span", "cb");
  box.append(input, make("span", "box"));
  row.append(box, make("span", "row-text", label));
  return row;
}

function openSettings() {
  closeSheet();
  settingsUi.open = true;
  settingsUi.page = "root";
  renderSettings();
  showSheet();
  loadSettingsValues();
}

/** Les valeurs des rangées (Activées, Installés, 1 active, 2 connexions…) viennent de quatre routes ;
 *  elles arrivent en tâche de fond et se posent sur place, sans refaire la liste. */
function loadSettingsValues() {
  loadPushState();
  loadConnections();
  loadExtensions();
  refreshTokens();
}

function renderSettings() {
  const page = settingsUi.page;
  $("#sheet-back").hidden = page === "root";
  $("#sheet-title").textContent = PAGE_TITLES[page] ?? "Réglages";
  $("#sheet-body").scrollTop = 0;
  if (page === "notifications") renderPush();
  else if (page === "widgets") renderWidgets();
  else if (page === "extensions") renderExtensions();
  else if (page === "account") renderAccount();
  else renderSettingsRoot();
}

function goPage(page) {
  const from = settingsUi.page;
  settingsUi.page = page;
  pushUi.open = page === "notifications";
  widgetsUi.open = page === "widgets";
  extUi.open = page === "extensions";
  connUi.open = page === "account";
  extUi.page = null;
  extUi.error = "";
  widgetsUi.message = "";
  widgetsUi.error = "";
  $("#sheet").classList.toggle("tall", page !== "root");
  renderSettings();
  if (page === "root") ($(`#row-${from}`) ?? $("#sheet-close")).focus();
  else $("#sheet-back").focus();
  if (page === "notifications") { pushUi.message = ""; pushUi.error = ""; loadPushState(); }
  else if (page === "widgets") refreshTokens();
  else if (page === "extensions") loadExtensions();
  else if (page === "account") loadConnections();
}

/** « ‹ Retour » : d'une page d'extension vers la liste, sinon vers Réglages. */
function backPage() {
  if (settingsUi.page === "extensions" && extUi.page) {
    extUi.page = null;
    extUi.error = "";
    renderExtensions();
    $("#sheet-back").focus();
    return;
  }
  goPage("root");
}

function renderSettingsRoot() {
  const body = $("#sheet-body");
  body.dataset.id = "settings";
  const rows = {};
  settingsUi.rows = rows;
  const first = make("div", "list");
  const add = (list, key, label, onClick) => { rows[key] = listRow({ id: `row-${key}`, label, onClick }); list.appendChild(rows[key]); };
  add(first, "notifications", "Notifications", () => goPage("notifications"));
  add(first, "phone", "Mon téléphone", () => { closeSheet(); loadPhones().then(() => openPhonePick(false)); });
  add(first, "widgets", "Raccourcis et widget", () => goPage("widgets"));
  add(first, "extensions", "Extensions", () => goPage("extensions"));
  const second = make("div", "list");
  add(second, "account", "Compte", () => goPage("account"));
  second.appendChild(listRow({ id: "row-logout", label: "Se déconnecter", danger: true, chevron: false, onClick: confirmLogout }));
  const stack = make("div", "stack");
  stack.append(first, second, make("p", "group-note center", "Agents d'IA, journal et plan : dans l'app de bureau."));
  body.replaceChildren(stack);
  refreshSettingsRoot();
}

function refreshSettingsRoot() {
  const rows = settingsUi.rows;
  if (!settingsUi.open || settingsUi.page !== "root" || !rows) return;
  const set = (key, value) => { rows[key].querySelector(".row-value").textContent = value; };
  set("notifications", push.notificationsValue(pushUi.status, Boolean(pushUi.mine)));
  rows.phone.hidden = !state.phones?.linked; // sans box reliée, il n'y a rien à choisir
  set("phone", presence.phoneValue(state.phones));
  set("widgets", widgetsValue(state.tokens));
  set("extensions", ext.activeValue(extUi.list));
  rows.account.querySelector(".row-text").textContent = api.account() || "Compte";
  set("account", countValue(connUi.list));
}

async function confirmLogout() {
  if (!await askConfirm({ title: "Se déconnecter ?", text: "Il faudra saisir de nouveau l'identifiant et le mot de passe.", action: "Se déconnecter" })) return;
  await api.logout();
  showLogin();
}

// ---- Notifications (web push, ticket n° 17) ---------------------------------------------------------
const pushUi = { open: false, registration: null, status: null, mine: null, message: "", busy: false, error: "" };

function pushEnv() {
  return {
    ua: navigator.userAgent,
    touch: navigator.maxTouchPoints > 1,
    standalone: window.matchMedia?.("(display-mode: standalone)").matches || navigator.standalone === true,
    hasNotification: "Notification" in window,
    hasPushManager: "PushManager" in window,
    hasServiceWorker: "serviceWorker" in navigator,
    permission: "Notification" in window ? Notification.permission : "default",
  };
}

/** Sans attente : la demande de permission doit rester la première attente du toucher
 *  (Safari). L'inscription du service worker est chargée à l'ouverture de la page. */
function pushDeps() {
  if (!pushUi.registration) throw new Error("Service worker indisponible : rechargez l'app et réessayez.");
  return {
    Notification: window.Notification,
    registration: pushUi.registration,
    request: api.request,
    publicKey: pushUi.status?.public_key ?? "",
    label: push.deviceLabel(navigator.userAgent, navigator.maxTouchPoints > 1),
  };
}

/** L'inscription du service worker, gardée. Au plus 5 s : sans service worker actif, `ready` ne
 *  se résout jamais. */
async function loadRegistration() {
  if (!pushUi.registration) {
    pushUi.registration = await Promise.race([
      navigator.serviceWorker.ready,
      new Promise((resolve) => { setTimeout(() => resolve(null), 5000); }),
    ]);
  }
  return pushUi.registration;
}

/** Au démarrage : l'abonnement de cet appareil, s'il a été renouvelé, repart au serveur. */
async function syncPush() {
  try {
    const permission = "Notification" in window ? Notification.permission : "default";
    const view = await push.syncOnStart(permission, async () => {
      if (!push.pushSupport(pushEnv()).ok) return null;
      pushUi.status = await api.request("GET", "/api/push");
      return (await loadRegistration()) ? pushDeps() : null;
    });
    if (view) pushUi.mine = view;
  } catch { /* serveur ancien ou injoignable : réessayé au prochain démarrage */ }
}

/** La clé du serveur et l'abonnement de cet appareil, chargés avant tout toucher sur « Autoriser » (la
 *  demande de permission doit être la première attente de ce toucher, exigence de Safari). */
async function loadPushState() {
  try {
    pushUi.status = await api.request("GET", "/api/push");
    const support = push.pushSupport(pushEnv());
    if (support.ok) await loadRegistration();
    pushUi.mine = support.ok && pushUi.registration && Notification.permission === "granted"
      ? await push.currentSubscription(pushDeps()).catch(() => null)
      : null;
    if (pushUi.mine) pushUi.status = await api.request("GET", "/api/push");
    pushUi.error = "";
  } catch (error) {
    pushUi.error = error?.status === 404 ? "Ce serveur ne gère pas encore les notifications : mettez-le à jour." : reasonOf(error, "Réglages indisponibles pour l'instant.");
  }
  if (pushUi.open) renderPush();
  refreshSettingsRoot();
}

async function pushAction(work) {
  if (pushUi.busy) return;
  pushUi.busy = true;
  pushUi.error = "";
  pushUi.message = "";
  renderPush();
  try {
    await work();
    pushUi.status = await api.request("GET", "/api/push");
  } catch (error) {
    pushUi.error = error?.status === 0 ? reasonOf(error) : (error?.detail || error?.message || "Échec, réessayez.");
  } finally {
    pushUi.busy = false;
    if (pushUi.open) renderPush();
    refreshSettingsRoot();
  }
}

/** Réglages › Notifications : « Autoriser » est l'abonnement de CET appareil ; quatre cases (cinq avec
 *  les automatismes) disent pour quoi ; « Envoyer un essai ». L'interrupteur du serveur (il coupe tout,
 *  pour tous les appareils) et la liste des appareils abonnés restent en dessous. */
function renderPush() {
  const body = $("#sheet-body");
  body.dataset.id = "notifications";
  const stack = make("div", "stack");
  const note = (parent, text, cls = "group-note") => { const p = make("p", cls, text); parent.appendChild(p); return p; };
  const st = pushUi.status;
  if (!st) {
    if (pushUi.error) note(stack, pushUi.error, "group-note error").setAttribute("role", "alert");
    else note(stack, "Chargement…");
    body.replaceChildren(stack);
    return;
  }
  const support = push.pushSupport(pushEnv());
  const mine = pushUi.mine && st.subscriptions.find((s) => s.id === pushUi.mine.id);
  if (pushUi.error) note(stack, pushUi.error, "group-note error").setAttribute("role", "alert");

  // Cet appareil.
  const device = make("div", "group");
  const authorize = make("div", "list");
  const blocked = !mine && (!support.ok || !st.public_key);
  authorize.appendChild(switchRow("Autoriser", Boolean(mine), (on) => {
    // La permission est la première chose demandée au toucher (exigence de Safari).
    if (on) {
      pushAction(async () => {
        const result = await push.subscribe(pushDeps());
        if (result.status === "denied") throw new Error("Notifications refusées : réautorisez-les dans Réglages › Notifications › Ostal.");
        pushUi.mine = result.view;
      });
    } else {
      pushAction(async () => {
        await push.unsubscribe(pushDeps(), mine.id);
        pushUi.mine = null;
      });
    }
  }, { disabled: pushUi.busy || blocked }));
  device.appendChild(authorize);
  if (!mine && !support.ok) {
    if (support.steps) {
      // Dans Safari : d'abord ajouter Ostal à l'écran d'accueil.
      const callout = make("div", "callout");
      const steps = make("ol", "steps");
      support.steps.forEach((text, i) => {
        const li = make("li");
        const inner = make("div", "step-body");
        inner.appendChild(make("p", "", text));
        li.append(make("span", "step-n now", String(i + 1)), inner);
        steps.appendChild(li);
      });
      const inner = make("div", "step-body");
      inner.append(make("strong", "", "Ajouter Ostal à l'écran d'accueil"), make("p", "", support.text), steps);
      callout.appendChild(inner);
      device.appendChild(callout);
      note(device, "Inactif dans Safari : ouvrez Ostal depuis l'icône de l'écran d'accueil pour l'activer.");
    } else note(device, support.text, support.reason === "ios-too-old" ? "group-note error" : "group-note");
  } else if (!mine && !st.public_key) {
    note(device, "Le serveur n'a pas encore de clé de notification : redémarrez-le et rouvrez cette page.");
  }
  stack.appendChild(device);

  if (mine) {
    const what = make("div", "group");
    what.appendChild(make("h3", "group-title", "Me prévenir pour"));
    const list = make("div", "list");
    for (const c of push.CATEGORIES) {
      list.appendChild(checkRow(c.label, mine.categories[c.id] !== false, (on) => pushAction(() => api.request("PUT", `/api/push/subscriptions/${mine.id}`, { categories: { ...mine.categories, [c.id]: on } })), { disabled: pushUi.busy }));
    }
    what.appendChild(list);
    stack.appendChild(what);
    const test = make("button", "secondary", "Envoyer un essai");
    test.type = "button";
    test.disabled = pushUi.busy || !st.enabled;
    test.addEventListener("click", () => pushAction(async () => {
      await api.request("POST", `/api/push/subscriptions/${mine.id}/test`);
      pushUi.message = "Essai envoyé : il arrive dans quelques secondes.";
    }));
    stack.appendChild(test);
    if (pushUi.message) note(stack, pushUi.message, "group-note center");
    else if (!st.enabled) note(stack, "Rallumez les notifications de la maison pour envoyer un essai.", "group-note center");
  }

  // Pour toute la maison : l'interrupteur du serveur. Coupé, rien n'est envoyé, à aucun appareil.
  const house = make("div", "group");
  const houseList = make("div", "list");
  houseList.appendChild(switchRow("Notifications de la maison", st.enabled, () => pushAction(() => api.request("PUT", "/api/push", { enabled: !st.enabled })), { disabled: pushUi.busy }));
  house.appendChild(houseList);
  if (!st.enabled) note(house, "Coupées : rien n'est envoyé, à aucun appareil.");
  stack.appendChild(house);

  if (st.subscriptions.length) {
    const subs = make("div", "group");
    subs.appendChild(make("h3", "group-title", "Appareils abonnés"));
    const list = make("div", "list");
    for (const s of st.subscriptions) {
      const row = make("div", "row has-action");
      const text = make("span", "row-text");
      text.appendChild(make("span", "", s.label + (pushUi.mine?.id === s.id ? " (cet appareil)" : "")));
      const parts = [s.service, `depuis le ${push.dateText(s.created_at)}`].filter(Boolean);
      if (s.last_error) parts.push(`dernier envoi : ${s.last_error}`);
      text.appendChild(make("span", "row-sub", parts.join(" · ")));
      const revoke = make("button", "row-action", "Retirer l'accès");
      revoke.type = "button";
      revoke.setAttribute("aria-label", `Retirer l'accès de ${s.label}`);
      revoke.disabled = pushUi.busy;
      revoke.addEventListener("click", async () => {
        if (!await askConfirm({ title: `Retirer l'accès de « ${s.label} » ?`, text: "Il ne recevra plus de notifications.", action: "Retirer l'accès" })) return;
        pushAction(async () => {
          await api.request("DELETE", `/api/push/subscriptions/${s.id}`);
          if (pushUi.mine?.id === s.id) pushUi.mine = null;
        });
      });
      row.append(text, revoke);
      list.appendChild(row);
    }
    subs.appendChild(list);
    stack.appendChild(subs);
  }
  body.replaceChildren(stack);
}

// ---- Compte : les connexions ouvertes (GET /api/me/installations), « Retirer l'accès » -----------------
// La connexion de cet appareil n'a pas de bouton : on s'en va par « Se déconnecter ».
const connUi = { open: false, list: null, error: "", busy: false };

async function loadConnections() {
  try {
    connUi.list = (await api.request("GET", "/api/me/installations")).connections;
    connUi.error = "";
  } catch (error) {
    connUi.error = error?.status === 404
      ? "Ce serveur ne gère pas encore les connexions : mettez-le à jour."
      : reasonOf(error, "Liste indisponible pour l'instant.");
  }
  if (connUi.open) renderAccount();
  refreshSettingsRoot();
}

const THIS_DEVICE = { iphone: "Cet iPhone", ipad: "Cet iPad", android: "Ce téléphone", computer: "Cet ordinateur" };

async function cutConnection(c) {
  const text = `« ${c.name} » est déconnecté tout de suite, et les raccourcis et le widget installés depuis cette connexion cessent de marcher.`;
  if (!await askConfirm({ title: `Retirer l'accès de « ${c.name} » ?`, text, action: "Retirer l'accès" })) return;
  connUi.busy = true;
  connUi.error = "";
  renderAccount();
  try {
    await api.request("DELETE", `/api/me/installations/${encodeURIComponent(c.id)}`);
  } catch (error) {
    // Déjà coupée (404) : la liste relue le montre. Le reste est dit.
    if (error?.status !== 404) connUi.error = reasonOf(error, "Échec, réessayez.");
  } finally {
    connUi.busy = false;
  }
  await loadConnections();
}

function renderAccount() {
  const body = $("#sheet-body");
  body.dataset.id = "account";
  const stack = make("div", "stack");
  if (connUi.error) stack.appendChild(make("p", "group-note error", connUi.error)).setAttribute("role", "alert");
  if (!connUi.list) {
    if (!connUi.error) stack.appendChild(make("p", "group-note", "Chargement…"));
    body.replaceChildren(stack);
    return;
  }
  const group = make("div", "group");
  group.appendChild(make("h3", "group-title", "Connexions ouvertes"));
  const list = make("div", "list");
  for (const c of sortConnections(connUi.list)) {
    const row = make("div", `row${c.current ? "" : " has-action"}`);
    const text = make("span", "row-text");
    text.appendChild(make("span", "", c.current ? (THIS_DEVICE[c.device] ?? "Cet appareil") : c.name));
    text.appendChild(make("span", "row-sub", `${viaShort(c.via)} · ${lastSeenShort(c.last_seen)}`));
    row.appendChild(text);
    if (c.current) {
      const here = make("span", "ok-here");
      here.append(icon("check"), "Cette connexion");
      row.appendChild(here);
    } else {
      const cut = make("button", "row-action", "Retirer l'accès");
      cut.type = "button";
      cut.setAttribute("aria-label", `Retirer l'accès de ${c.name}`);
      cut.disabled = connUi.busy;
      cut.addEventListener("click", () => cutConnection(c));
      row.appendChild(cut);
    }
    list.appendChild(row);
  }
  group.appendChild(list);
  stack.appendChild(group);
  body.replaceChildren(stack);
}

// ---- Extensions : fonctions facultatives du serveur (GET /api/extensions) ------------------------------
// **En lecture seule** : elles s'activent et se règlent seulement dans Ostal Server, sur le Mac (le
// serveur refuse tout réglage par l'API). La liste avec l'état de chaque extension, puis une page par
// extension : ce qui sort, l'état en une phrase et la ligne qui renvoie au Mac. `textContent` partout.
const extUi = { open: false, list: null, error: "", page: null };

async function loadExtensions() {
  try {
    extUi.list = (await api.request("GET", "/api/extensions")).extensions;
    extUi.error = "";
  } catch (error) {
    extUi.error = ext.errorText(error);
  }
  if (extUi.open) renderExtensions();
  refreshSettingsRoot();
}

function renderWeatherPage(parent, view) {
  parent.appendChild(make("p", "group-note", ext.weatherStatusText(view)));
}

function renderSomfyPage(parent, view) {
  parent.appendChild(make("p", "group-note", ext.somfyStatusText(view)));
  const lastError = ext.somfyLastError(view);
  if (lastError) parent.appendChild(make("p", "group-note error", `Dernier ordre non transmis : ${lastError}`));
  parent.appendChild(make("p", "group-note", "Les volets se pilotent depuis leurs tuiles et le plan : ouvrir et fermer seulement. Un volet RTS ne renvoie pas son état : Ostal affiche le dernier ordre qu'il lui a donné, pas l'état réel. Si vous bougez le volet à la télécommande, Ostal ne le sait pas."));
}

function renderBboxPage(parent, view) {
  parent.appendChild(make("p", "group-note", ext.bboxStatusText(view)));
  parent.appendChild(make("p", "group-note", "Ostal lit seulement la liste des appareils connectés à la box (leurs noms, jamais leurs adresses) : c'est ce qui dit quels téléphones sont à la maison. Il ne modifie rien sur la box. Chaque personne associe ensuite son téléphone dans « Mon téléphone »."));
}

function renderExtensions() {
  const body = $("#sheet-body");
  body.dataset.id = "extensions";
  const stack = make("div", "stack");
  const page = extUi.page ? (extUi.list ?? []).find((e) => e.id === extUi.page) : null;
  if (extUi.page && !page && extUi.list) extUi.page = null;
  $("#sheet-title").textContent = page ? page.name : PAGE_TITLES.extensions;
  if (extUi.error) stack.appendChild(make("p", "group-note error", extUi.error)).setAttribute("role", "alert");
  if (!extUi.list) {
    if (!extUi.error) stack.appendChild(make("p", "group-note", "Chargement…"));
    body.replaceChildren(stack);
    return;
  }
  if (!page) {
    const list = make("div", "list");
    for (const view of extUi.list) {
      const row = listRow({ id: `ext-${view.id}`, label: view.name, value: ext.stateLabel(view), onClick: () => { extUi.page = view.id; extUi.error = ""; renderExtensions(); $("#sheet-back").focus(); } });
      list.appendChild(row);
    }
    stack.append(list, make("p", "group-note center", `${ext.ON_THE_MAC}.`));
    body.replaceChildren(stack);
    return;
  }
  // Ce que fait l'extension, avant tout : certaines sortent sur Internet.
  const callout = make("div", "callout");
  callout.appendChild(make("p", "", page.disclosure));
  const state_ = make("div", "list");
  const row = make("div", "row");
  row.append(make("span", "row-text", "État"), make("span", "row-value", ext.stateLabel(page)));
  state_.appendChild(row);
  const detail = make("div", "group");
  if (page.id === "weather") renderWeatherPage(detail, page);
  if (page.id === "somfy") renderSomfyPage(detail, page);
  if (page.id === "bbox") renderBboxPage(detail, page);
  stack.append(callout, state_, detail, make("p", "group-note center", `${ext.ON_THE_MAC}.`));
  body.replaceChildren(stack);
}

// ---- Raccourcis et widget -------------------------------------------------------------------------
// Les raccourcis de la personne (« Je pars », « Je rentre », Nuit, Vacances) et son widget Scriptable,
// préparés par le serveur avec l'adresse et un accès à elle (rien à taper sur l'iPhone). Chacun ne
// voit, n'installe et ne retire que les siens.
const widgetsUi = { open: false, tokens: null, links: null, busy: "", message: "", error: "", copied: false };

async function refreshTokens() {
  try {
    widgetsUi.tokens = await api.request("GET", "/api/tokens");
    state.tokens = widgetsUi.tokens; // la valeur de « Raccourcis et widget » suit les accès
    api.rememberPublicOrigin(widgetsUi.tokens?.public_origin);
  } catch (error) {
    widgetsUi.tokens = null;
    if (widgetsUi.open && error?.status !== 401) widgetsUi.error = error?.message || "État des accès indisponible.";
  }
  if (widgetsUi.open) renderWidgets();
  refreshSettingsRoot();
}

/** Repli du presse-papiers (`navigator.clipboard` absent ou refusé) : copie d'une zone cachée. */
function execCopy(text) {
  const area = document.createElement("textarea");
  area.value = text;
  area.setAttribute("readonly", "");
  area.className = "offscreen";
  document.body.appendChild(area);
  area.select();
  try { return document.execCommand("copy"); } finally { area.remove(); }
}

const clipboardDeps = () => ({
  write: navigator.clipboard?.write?.bind(navigator.clipboard),
  ClipboardItem: globalThis.ClipboardItem,
  writeText: navigator.clipboard?.writeText?.bind(navigator.clipboard),
  execCopy,
});

async function installShortcuts() {
  if (tokenHere(widgetsUi.tokens, "mode") && !await askConfirm({
    title: "Réinstaller vos raccourcis ?",
    text: "Vos raccourcis déjà installés sur ce téléphone cesseront de marcher : il faut ajouter les nouveaux. Ceux des autres personnes ne changent pas.",
    action: "Continuer",
    plain: true,
  })) return;
  widgetsUi.busy = "shortcuts";
  widgetsUi.error = "";
  widgetsUi.message = "Signature des raccourcis sur le Mac…";
  renderWidgets();
  try {
    widgetsUi.links = await prepareShortcuts(api.request, location.origin);
    widgetsUi.message = "";
  } catch (error) {
    widgetsUi.message = "";
    widgetsUi.error = error?.message || "Raccourcis indisponibles.";
  }
  widgetsUi.busy = "";
  await refreshTokens();
}

async function installWidget() {
  // Safari : la copie doit partir pendant le geste, avant toute attente (rien d'`await` avant cette ligne).
  widgetsUi.busy = "widget";
  widgetsUi.error = "";
  widgetsUi.message = "";
  const pending = prepareWidget(api.request, location.origin);
  renderWidgets();
  let manual = "";
  try {
    const { result, text } = await copyLater(pending, clipboardDeps());
    widgetsUi.copied = true;
    if (result === "copied") widgetsUi.message = "Widget copié : collez-le dans Scriptable.";
    else {
      widgetsUi.message = "Copie impossible ici : copiez le texte ci-dessous à la main.";
      manual = text;
    }
  } catch (error) {
    widgetsUi.error = error?.message || "Widget indisponible.";
  }
  widgetsUi.busy = "";
  await refreshTokens();
  if (manual && widgetsUi.open) renderWidgets(manual);
}

/** Retire l'accès d'un des miens (`/api/tokens/{id}`) : les autres, les miens comme ceux des autres
 *  personnes, ne bougent pas. */
async function revokeToken(token) {
  const shortcuts = token.kind === "mode";
  const ok = await askConfirm(shortcuts
    ? { title: "Retirer l'accès des raccourcis ?", text: "Les raccourcis et les automatismes de ce téléphone qui l'utilisent ne marcheront plus.", action: "Retirer l'accès" }
    : { title: "Retirer l'accès du widget ?", text: "Le widget cessera de marcher jusqu'à ce qu'il soit réinstallé.", action: "Retirer l'accès" });
  if (!ok) return;
  try {
    await api.request("DELETE", `/api/tokens/${encodeURIComponent(token.id)}`);
    if (shortcuts) widgetsUi.links = null;
    else widgetsUi.copied = false;
    widgetsUi.error = "";
    widgetsUi.message = shortcuts ? "Accès des raccourcis retiré." : "Accès du widget retiré.";
  } catch (error) {
    widgetsUi.error = error?.message || "Retrait impossible.";
  }
  await refreshTokens();
}

/** Où l'on trouve Scriptable (le lien est écrit ici et non dans index.html : la coquille ne porte aucune adresse externe). */
const SCRIPTABLE_URL = "https://apps.apple.com/app/scriptable/id1405459188";

function renderWidgets(manualText = "") {
  const body = $("#sheet-body");
  body.dataset.id = "widgets";
  const stack = make("div", "stack");
  const note = (parent, text, cls = "group-note") => { const p = make("p", cls, text); parent.appendChild(p); return p; };
  if (widgetsUi.error) note(stack, widgetsUi.error, "group-note error").setAttribute("role", "alert");
  if (widgetsUi.message) note(stack, widgetsUi.message);
  // Android : ni Raccourcis ni Scriptable ; la présence par le Wi-Fi les remplace.
  if (isAndroid(navigator.userAgent)) {
    note(stack, ANDROID_NOTE);
    body.replaceChildren(stack);
    return;
  }
  const info = originInfo(location, widgetsUi.tokens?.public_origin);
  const busy = widgetsUi.busy !== "";
  const loaded = Boolean(widgetsUi.tokens);

  // « Retirer l'accès » : seulement pour ce qui est installé (rien de grisé) ; plusieurs téléphones, une ligne chacun.
  const removeRows = (list, kind) => {
    const mine = myTokens(widgetsUi.tokens, kind);
    if (mine.length === 1) {
      list.appendChild(listRow({ label: "Retirer l'accès", danger: true, chevron: false, onClick: () => revokeToken(mine[0]) }));
    } else if (mine.length > 1) {
      for (const token of mine) {
        const here = token === tokenHere(widgetsUi.tokens, kind);
        const row = make("div", "row has-action");
        row.appendChild(make("span", "row-text", `${token.label}${here ? " (ce téléphone)" : ""} ${sinceText(token.created)}`.trim()));
        const cut = make("button", "row-action", "Retirer l'accès");
        cut.type = "button";
        cut.setAttribute("aria-label", `Retirer l'accès de ${token.label}`);
        cut.disabled = busy;
        cut.addEventListener("click", () => revokeToken(token));
        row.appendChild(cut);
        list.appendChild(row);
      }
    }
  };

  // Raccourcis : « Je pars » et « Je rentre » disent où vous êtes et changent le mode de la maison.
  const shortcuts = make("div", "group");
  shortcuts.appendChild(make("h3", "group-title", "Raccourcis"));
  const shortcutList = make("div", "list");
  shortcutList.appendChild(listRow({
    id: "row-install-shortcuts", label: "Mes raccourcis",
    value: widgetsUi.busy === "shortcuts" ? "Préparation…" : (loaded ? installedValue(widgetsUi.tokens, "mode") : ""),
    onClick: () => { if (!busy && info.usable) installShortcuts(); },
  }));
  removeRows(shortcutList, "mode");
  if (busy || !info.usable) shortcutList.firstChild.setAttribute("aria-disabled", "true");
  shortcuts.appendChild(shortcutList);
  stack.appendChild(shortcuts);
  if (!info.usable) note(stack, info.warning);

  if (widgetsUi.links) {
    const add = make("div", "group");
    add.appendChild(make("h3", "group-title", "Touchez un raccourci, puis « Ajouter le raccourci »"));
    const list = make("div", "list");
    for (const name of SHORTCUT_NAMES) {
      const found = widgetsUi.links.shortcuts.find((x) => x.name === name);
      if (!found) continue;
      const a = make("a", "row");
      a.href = found.url;
      a.append(make("span", "row-text", name), icon("chevron", "ico chev"));
      list.appendChild(a);
    }
    add.appendChild(list);
    note(add, `Liens valables ${Math.round(widgetsUi.links.expiresInS / 60)} minutes. Si rien ne se passe, ouvrez cette page dans Safari : le téléchargement peut échouer dans l'app installée sur l'écran d'accueil.`);
    stack.appendChild(add);
  }

  // Widget Scriptable.
  const widget = make("div", "group");
  widget.appendChild(make("h3", "group-title", "Widget"));
  const widgetList = make("div", "list");
  widgetList.appendChild(listRow({
    id: "row-install-widget", label: "Mon widget",
    value: widgetsUi.busy === "widget" ? "Préparation…" : (loaded ? installedValue(widgetsUi.tokens, "read") : ""),
    onClick: () => { if (!busy && info.usable) installWidget(); },
  }));
  if (busy || !info.usable) widgetList.firstChild.setAttribute("aria-disabled", "true");
  removeRows(widgetList, "read");
  const store = make("a", "row");
  store.href = SCRIPTABLE_URL;
  store.target = "_blank";
  store.rel = "noopener noreferrer";
  store.append(make("span", "row-text", "Installer Scriptable (App Store, gratuit)"), icon("chevron", "ico chev"));
  widgetList.appendChild(store);
  widget.appendChild(widgetList);
  stack.appendChild(widget);
  if (widgetsUi.copied) {
    const steps = make("div", "group");
    steps.appendChild(make("h3", "group-title", "Dans Scriptable"));
    const list = make("div", "list");
    ["Touchez « + ».", "Collez le script copié.", "Nommez le script « Ostal ».", "Ajoutez le widget Scriptable à l'écran d'accueil et choisissez le script Ostal."]
      .forEach((text, i) => list.appendChild(make("div", "row", `${i + 1}. ${text}`)));
    steps.appendChild(list);
    stack.appendChild(steps);
  }
  if (manualText) {
    const area = make("textarea", "widgets-script");
    area.value = manualText;
    area.readOnly = true;
    area.setAttribute("aria-label", "Script Ostal à copier");
    stack.appendChild(area);
    body.replaceChildren(stack);
    area.focus();
    area.select();
    return;
  }
  body.replaceChildren(stack);
}

/** Le toucher d'une notification :`#evenement=<id>` ouvre la fiche de l'événement. */
async function openFromUrl(url) {
  const id = push.eventFromHash(new URL(url, location.href).hash);
  if (!id) return;
  history.replaceState(null, "", location.pathname);
  selectTab("cameras");
  try {
    const ev = await api.request("GET", `/api/events/${encodeURIComponent(id)}`);
    if (ev) openEvent(ev);
  } catch {
    toast("Cet événement n'existe plus.", { error: true });
  }
}

// ---------------------------------------------------------------------------
// Navigation, connexion, démarrage
// ---------------------------------------------------------------------------
const TITLES = { devices: "Maison", temps: "Températures", cameras: "Caméras", plan: "Plan" };

// ---------------------------------------------------------------------------
// Le mode de la maison : la pastille de la rangée de titre (sur les quatre vues) ouvre une feuille avec la
// présence en une ligne et les quatre modes ; elle se ferme au choix.
// ---------------------------------------------------------------------------
const modeChip = $("#mode-chip");
/** Le mode que cette app vient de demander (pas de notification pour lui). */
let modeRequested = null;
const modeUi = { open: false, pending: null };

function renderModeChip() {
  const shown = state.loaded && state.hasMode;
  modeChip.hidden = !shown;
  const lost = Boolean(state.lostAt);
  const auto = Boolean(state.presence?.auto_mode);
  const key = JSON.stringify([shown, state.mode, lost, auto]);
  if (modeChip._key === key) return;
  modeChip._key = key;
  const present = state.mode === "present";
  const named = presence.modeChipLabel(state.mode, auto);
  const pill = make("span", "mode-pill");
  pill.append(modeLabel(state.mode), icon("chevronDown"));
  modeChip.replaceChildren(pill);
  modeChip.className = `mode-chip${present ? " present" : ""}${lost ? " lost" : ""}`;
  modeChip.setAttribute("aria-label", lost ? `${named}. ${LOST_MODE_NOTE}` : `${named}. Changer de mode`);
}

function openModeSheet() {
  if (!state.loaded || !state.hasMode) return;
  closeSheet();
  modeUi.open = true;
  modeUi.pending = null;
  $("#sheet-title").textContent = "Mode de la maison";
  renderModeSheet();
  showSheet();
}

function renderModeSheet() {
  const body = $("#sheet-body");
  const lost = Boolean(state.lostAt);
  // Qui est là, en une ligne ; la liaison perdue et le mode automatique s'expliquent en dessous.
  const people = presence.presenceLine(state.presence);
  const card = presence.presenceCard(state.presence, state.mode);
  const lines = [people, card?.note, state.presence?.auto_mode ? "Le mode suit la présence des téléphones." : "", lost ? LOST_MODE_NOTE : ""].filter(Boolean);
  // Appelée à chaque changement de la maison : on ne refait la feuille que si elle change (le focus reste en place).
  const key = JSON.stringify([state.mode, lost, modeUi.pending, lines]);
  if (body.dataset.id === "mode" && body._modeKey === key) return;
  body._modeKey = key;
  body.dataset.id = "mode";
  const stack = make("div");
  if (lines.length) stack.appendChild(make("p", "mode-presence", lines.join(" · ")));
  const list = make("div", "list mode-list");
  list.setAttribute("role", "group");
  list.setAttribute("aria-label", "Mode de la maison");
  for (const m of MODES) {
    const active = m.id === state.mode;
    const row = make("button", `row ${m.id === "present" ? "present" : "away"}`);
    row.type = "button";
    row.dataset.mode = m.id;
    row.setAttribute("aria-pressed", String(active));
    row.disabled = lost || modeUi.pending !== null;
    const pic = make("span", "ico");
    pic.innerHTML = modeIcon(m.id);
    const text = make("span", "row-text");
    text.appendChild(make("span", "", m.label));
    // L'effet sur les caméras, sous le mode choisi seulement (phrase jumelle de `HomeMode::effect`, mode.js).
    if (active) text.appendChild(make("span", "mode-effect", effect(m.id)));
    row.append(pic, text);
    if (modeUi.pending === m.id) { const spin = make("span", "spin"); spin.setAttribute("aria-hidden", "true"); row.appendChild(spin); }
    else if (active) row.appendChild(icon("check", "ico check"));
    row.addEventListener("click", () => chooseMode(m.id));
    list.appendChild(row);
  }
  stack.appendChild(list);
  body.replaceChildren(stack);
}

/** Demande le changement au serveur. La rangée choisie porte un indicateur le temps de la réponse ; la
 *  feuille se ferme dès que le serveur a confirmé (2 touchers, pas 3). */
async function chooseMode(id) {
  if (modeUi.pending || state.lostAt) return;
  if (id === state.mode) { closeSheet(); return; }
  modeRequested = id;
  modeUi.pending = id;
  renderModeSheet();
  try {
    const result = await api.request("PUT", "/api/mode", { mode: id, source: { kind: "web" } });
    if (isMode(result?.mode)) { state.mode = result.mode; scheduleRender(true); }
    modeUi.pending = null;
    if (modeUi.open) closeSheet();
    return;
  } catch (error) {
    modeRequested = null;
    const text = error?.status === 0 ? "Mode non changé : plus de connexion à la maison." : reasonOf(error, "Le mode n'a pas pu être changé.");
    toast(text, { error: true, retry: () => chooseMode(id) });
  }
  modeUi.pending = null;
  if (modeUi.open) renderModeSheet();
}

modeChip.addEventListener("click", openModeSheet);
$("#settings-open").addEventListener("click", openSettings);

// ---- La ligne d'alerte (44 pt), sous la rangée de titre -------------------------------------------------

/** Une seule ligne, jamais deux : « Plus de connexion à la maison · Réessayer » (liaison perdue après un
 *  premier état, sur toutes les vues), sinon, sur Maison, « Garage ne répond plus · Voir › » ou
 *  « 2 appareils ne répondent plus ». Tout va bien : rien. */
function patchAlert() {
  const slot = $("#alert-slot");
  const lost = state.loaded && Boolean(state.lostAt);
  const alert = !lost && state.loaded && tab === "devices" ? alertLine(state.devices) : null;
  const retrying = lost && state.connection === "connecting";
  const key = JSON.stringify([lost, retrying, alert?.text ?? null, alert?.ids[0] ?? null]);
  slot.hidden = !lost && !alert;
  if (slot._key === key) return;
  slot._key = key;
  if (lost) {
    const line = make("div", "alert-line");
    line.setAttribute("role", "status");
    const retry = make("button", "alert-action", retrying ? "Nouvelle tentative…" : "Réessayer");
    retry.type = "button";
    retry.disabled = retrying;
    retry.addEventListener("click", retryConnection);
    line.append(make("span", "alert-text", api.LOST_TITLE), retry);
    slot.replaceChildren(line);
  } else if (alert) {
    const line = make("button", "alert-line");
    line.type = "button";
    line.setAttribute("aria-label", `${alert.text}. Voir`);
    line.append(icon("alert"), make("span", "alert-text", alert.text), make("span", "alert-action", "Voir ›"));
    line.addEventListener("click", () => {
      if (alert.ids.length === 1) openDetail(alert.ids[0]);
      else document.querySelector(".tile.unreach")?.scrollIntoView({ block: "center", behavior: "smooth" });
    });
    slot.replaceChildren(line);
  } else slot.replaceChildren();
}

function retryConnection() {
  state.connection = "connecting";
  patchAlert();
  events?.restart();
}

// ---- Avant le premier état : squelettes pendant 3 s, puis « Plus de connexion à la maison » ------------

let coldTimer = null;

/** Le même rendu pour les quatre vues (Températures, Caméras et Plan n'écrivent plus « Chargement… »). */
function renderUnloaded() {
  const phase = api.coldStartPhase(state.loaded, state.startedAt);
  const key = `unloaded:${phase}`;
  if (view._tab === key) return;
  stopTemps();
  stopPlan();
  stopPlayers();
  view._tab = key;
  view.replaceChildren();
  view.setAttribute("aria-busy", String(phase === "skeleton"));
  if (phase === "skeleton") {
    view.setAttribute("aria-label", "Chargement de la maison");
    for (let i = 0; i < 4; i++) {
      const skel = make("div", "skel");
      skel.setAttribute("aria-hidden", "true");
      skel.append(make("i"), make("i"));
      view.appendChild(skel);
    }
    return;
  }
  view.removeAttribute("aria-label");
  const cold = make("div", "cold");
  cold.setAttribute("role", "status");
  const retry = make("button", "primary", "Réessayer");
  retry.type = "button";
  retry.addEventListener("click", retryConnection);
  cold.append(make("h2", "", api.LOST_TITLE), make("p", "", api.LOST_HINT), retry);
  view.appendChild(cold);
}

function render() {
  renderModeChip();
  patchAlert();
  if (modeUi.open && !modeUi.pending) renderModeSheet();
  if (!state.loaded) { renderUnloaded(); return; }
  view.removeAttribute("aria-busy");
  view.removeAttribute("aria-label");
  if (tab === "devices") renderDevices();
  else if (tab === "plan") {
    structureDirty = false;
    renderPlan();
  } else if (tab === "temps") {
    structureDirty = false;
    renderTemps();
  } else if (tab === "cameras") {
    const signature = camSignature();
    if (fullCam && structureDirty && view._camSignature !== signature) {
      // En plein écran, le changement d'une autre caméra attend la sortie ; seule la disparition
      // ou la panne de la caméra affichée fait sortir tout de suite.
      structureDirty = false;
      const shown = state.cameras.find((c) => c.id === fullCam.id);
      if (!shown || shown.status?.state !== "online" || cameraOff(shown, state.mode)) { exitFull(); renderCameras(); view._camSignature = signature; camsDirty = false; }
      else camsDirty = true;
    } else if (view._tab !== "cameras" || (structureDirty && view._camSignature !== signature)) { structureDirty = false; exitFull(); renderCameras(); view._camSignature = signature; camsDirty = false; }
    else structureDirty = false;
  }
}

// ---- Les onglets : chacun garde son défilement ; un second toucher sur l'actif remonte en haut -----------

const scrollOf = new Map();
const reducedMotion = () => window.matchMedia?.("(prefers-reduced-motion: reduce)").matches === true;

/** Le grand titre se replie en titre de 17 pt au défilement. La rangée garde sa hauteur : rien ne bouge
 *  quand le titre change ; deux seuils (24 et 8 pt) évitent tout clignotement au bord. */
function updateTitleFold() {
  const bar = $("#topbar");
  const folded = bar.classList.contains("collapsed");
  if (!folded && window.scrollY > 24) bar.classList.add("collapsed");
  else if (folded && window.scrollY < 8) bar.classList.remove("collapsed");
}
window.addEventListener("scroll", updateTitleFold, { passive: true });

function selectTab(name) {
  if (tab === name && view._tab === name) {
    window.scrollTo({ top: 0, behavior: reducedMotion() ? "auto" : "smooth" });
    return;
  }
  if (tab !== name) scrollOf.set(tab, window.scrollY);
  tab = name;
  if (name !== "cameras") { exitFull(); stopPlayers(); }
  if (name !== "temps") stopTemps();
  if (name !== "plan") stopPlan();
  $("#title").textContent = TITLES[name];
  $("#settings-open").hidden = name !== "devices";
  document.querySelectorAll("#tabs [data-tab]").forEach((a) => {
    if (a.dataset.tab === name) a.setAttribute("aria-current", "page"); else a.removeAttribute("aria-current");
  });
  view._tab = null;
  structureDirty = true;
  window.scrollTo(0, 0);
  render();
  const back = scrollOf.get(name);
  if (back) window.scrollTo(0, back);
  updateTitleFold();
}

/** Le message d'erreur sous le mot de passe (avec son icône), ou rien. */
function setLoginError(text) {
  $("#login-error").hidden = !text;
  $("#login-error-text").textContent = text ?? "";
  $("#login-password").setAttribute("aria-invalid", text ? "true" : "false");
}

/** `info` : une information qui prend la place de la phrase d'accueil (« Session expirée »). */
function showLogin(message, info = false) {
  events?.close();
  events = null;
  clearTimeout(coldTimer);
  confirmDone?.(false);
  closeSheet();
  exitFull();
  stopPlayers();
  stopTemps();
  stopPlan();
  document.querySelector(".toast")?.remove();
  $("#login").hidden = false;
  $("#app").hidden = true;
  $("#topbar").hidden = true;
  $("#tabs").hidden = true;
  $("#alert-slot").hidden = true;
  $("#alert-slot")._key = null;
  $("#login-info").hidden = !(info && message);
  $("#login-info-text").textContent = info ? (message ?? "") : "";
  setLoginError(info ? "" : message);
  state.devices.clear();
  state.loaded = false;
  state.updatedAt = null;
  state.lostAt = null;
  state.startedAt = null;
  state.tokens = null;
  stopPresence();
  stopRequests();
  pick.asked = false;
  pushUi.mine = null;
  pushUi.status = null;
  connUi.list = null;
  extUi.list = null;
  Object.assign(widgetsUi, { tokens: null, links: null, busy: "", message: "", error: "", copied: false });
  modeChip._key = null;
  historyCache.clear();
}

function start() {
  $("#login").hidden = true;
  $("#app").hidden = false;
  $("#topbar").hidden = false;
  $("#tabs").hidden = false;
  mountIcons();
  state.startedAt = Date.now();
  clearTimeout(coldTimer);
  coldTimer = setTimeout(() => scheduleRender(false), api.COLD_START_MS + 50); // 3 s sans premier état : « Plus de connexion à la maison »
  selectTab(tab);
  events = api.connectEvents({
    onSnapshot: applySnapshot,
    onEvent: applyEvent,
    onStatus: (s) => {
      state.connection = s;
      // La liaison perdue après avoir été établie : la ligne d'alerte reste, sans clignoter à chaque nouvel essai.
      if (s === "connected") state.lostAt = null;
      else if (s === "lost" && state.loaded && !state.lostAt) state.lostAt = Date.now();
      scheduleRender(false);
    },
  });
  loadTokens();
  startPresence();
  startRequests();
  maybeAskPhone();
  // Ouverte depuis une notification (`/app/#evenement=…`) : la fiche de l'événement.
  if (location.hash) openFromUrl(location.href);
  syncPush();
}

/** Les accès (raccourcis et widget) : la valeur de la rangée « Raccourcis et widget » de Réglages. Un
 *  serveur plus ancien ou injoignable : pas de valeur. */
async function loadTokens() {
  try {
    state.tokens = await api.request("GET", "/api/tokens");
    api.rememberPublicOrigin(state.tokens?.public_origin);
  } catch { state.tokens = null; }
  scheduleRender(false);
}

function loginMessage(error) {
  switch (error.code) {
    case "invalid_credentials": return "Identifiant ou mot de passe incorrect.";
    case "too_many_attempts": return `Trop d'essais. Réessayez dans ${error.retryAfter ?? 30} s.`;
    case "version_incompatible": return "Le serveur et l'app ne parlent pas la même version. Mettez le serveur à jour.";
    case "network": return `${api.LOST_TITLE}. ${api.LOST_HINT}`;
    default: return "Connexion impossible.";
  }
}

$("#login-form").addEventListener("submit", async (event) => {
  event.preventDefault();
  const formEl = event.currentTarget;
  const form = new FormData(formEl);
  const submit = formEl.querySelector("button[type=submit]");
  if (submit.disabled) return; // pas de double envoi
  submit.disabled = true;
  // Dès la première tentative, « Session expirée » s'efface : c'est le résultat de cette tentative (ou
  // rien) qui s'affiche, jamais les deux messages ensemble.
  $("#login-info").hidden = true;
  setLoginError("");
  try {
    await api.login(String(form.get("username")), String(form.get("password")));
    formEl.reset();
    setLoginError("");
    submit.disabled = false;
    start();
  } catch (error) {
    console.error(error);
    setLoginError(loginMessage(error));
    if (error.code === "invalid_credentials") { formEl.elements.password.value = ""; formEl.elements.password.focus(); }
  } finally {
    submit.disabled = false;
  }
});

api.onUnauthorized(() => showLogin("Session expirée : reconnectez-vous.", true));

$("#tabs").addEventListener("click", (event) => {
  const a = event.target.closest("[data-tab]");
  if (!a) return;
  event.preventDefault();
  selectTab(a.dataset.tab);
});
$("#sheet-close").addEventListener("click", closeSheet);
$("#sheet-back").addEventListener("click", backPage);
$("#pick-confirm").addEventListener("click", confirmPhonePick);
$("#pick-cancel").addEventListener("click", closePhonePick);
$("#sheet-backdrop").addEventListener("click", closeSheet);
document.addEventListener("keydown", (e) => {
  if (confirmDone) {
    // La confirmation est au premier plan : Échap l'annule, Tab reste entre ses deux boutons.
    if (e.key === "Escape") { e.preventDefault(); confirmDone(false); }
    else if (e.key === "Tab") {
      const first = $("#confirm-cancel");
      const last = $("#confirm-ok");
      if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last.focus(); }
      else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
    }
    return;
  }
  if (e.key === "Escape" && fullCam?.mode === "css") { exitFull(); return; }
  if ($("#sheet").hidden) return;
  if (e.key === "Escape") { closeSheet(); return; }
  if (e.key !== "Tab") return;
  const focusable = [...$("#sheet").querySelectorAll("button, summary, [href], input, [tabindex]:not([tabindex='-1'])")].filter((n) => !n.disabled && n.offsetParent !== null);
  if (!focusable.length) return;
  const first = focusable[0];
  const last = focusable[focusable.length - 1];
  if (e.shiftKey && (document.activeElement === first || document.activeElement === $("#sheet"))) { e.preventDefault(); last.focus(); }
  else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
});

// Tap : commande directe (lumière, volet) ou détail ; appui long : toujours le détail.
// LOT 2 remplace ceci : la rangée ouvre la fiche, le contrôle à droite commande, plus d'appui long.
let pressTimer = null;
let longPressed = false;
view.addEventListener("pointerdown", (e) => {
  const tile = e.target.closest(".tile");
  if (!tile) return;
  longPressed = false;
  clearTimeout(pressTimer);
  pressTimer = setTimeout(() => { longPressed = true; navigator.vibrate?.(10); openDetail(tile.dataset.id); }, 500);
});
for (const type of ["pointerup", "pointercancel", "pointerleave", "pointermove"]) {
  view.addEventListener(type, (e) => { if (type !== "pointermove" || Math.abs(e.movementX) + Math.abs(e.movementY) > 6) clearTimeout(pressTimer); });
}
view.addEventListener("contextmenu", (e) => {
  const tile = e.target.closest(".tile");
  if (!tile) return;
  e.preventDefault();
  clearTimeout(pressTimer);
  openDetail(tile.dataset.id);
});
view.addEventListener("click", (e) => {
  const cam = e.target.closest(".cam");
  if (cam) {
    if (fullCam) { if (e.target.closest(".cam-fs")) exitFull(); } else if (cam.classList.contains("ok")) enterFull(cam.dataset.camera);
    return;
  }
  const tile = e.target.closest(".tile");
  if (!tile) return;
  if (longPressed) { longPressed = false; return; }
  const dev = state.devices.get(tile.dataset.id);
  if (dev) actOn(dev, tile.dataset.action);
});

// Réveil de l'appareil : après plus de 15 s cachée, la connexion est probablement morte sans
// que le navigateur le sache ; on repart d'une connexion neuve. Les caméras s'arrêtent tant que
// la page est cachée et reprennent au retour.
let hiddenAt = null;
function wake() {
  if (!api.hasToken()) return;
  events?.restart();
  loadPresence();
  loadWeather();
  loadRequests();
  if (tab === "cameras") renderCameras();
}
document.addEventListener("visibilitychange", () => {
  if (document.hidden) {
    hiddenAt = Date.now();
    exitFull();
    stopPlayers();
  } else if (hiddenAt !== null) {
    const away = Date.now() - hiddenAt;
    hiddenAt = null;
    if (away > 15_000) wake();
    else {
      events?.reconnectNow();
      loadRequests();
      if (tab === "cameras") renderCameras();
    }
  }
});
window.addEventListener("pageshow", (e) => { if (e.persisted) wake(); });
window.addEventListener("online", () => { if (!document.hidden) wake(); });
setInterval(() => { if ((tab === "devices" || tab === "plan") && !document.hidden) scheduleRender(false); }, 30_000);

if ("serviceWorker" in navigator) {
  navigator.serviceWorker.register("sw.js", { scope: "/app/" }).catch(() => {});
  // Le toucher d'une notification alors que l'app est déjà ouverte (voir sw.js).
  navigator.serviceWorker.addEventListener("message", (e) => {
    if (e.data?.type === "open" && typeof e.data.url === "string" && api.hasToken()) openFromUrl(e.data.url);
  });
}

mountIcons(); // les pictogrammes de l'écran de connexion (l'erreur, l'information)
if (api.hasToken()) start();
else showLogin();

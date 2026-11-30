// Essai à la main (non embarqué dans le serveur) : node crates/server/web/temps.test.mjs
// La page Températures : noms des courbes, ligne des extrêmes, phrases pour un lecteur d'écran.
import assert from "node:assert/strict";
import { WINDOWS, chartLabel, degrees, rowLabel, seriesName, subLine } from "./temps.js";

const NBSP = " ";

// Une pièce = une ligne ; plusieurs thermomètres dans une pièce : « Pièce · Nom ».
{
  const perRoom = new Map([["Salon", 1], ["Chambre", 2]]);
  assert.equal(seriesName({ room: "Salon", label: "Thermomètre" }, perRoom), "Salon");
  assert.equal(seriesName({ room: "Chambre", label: "Bureau" }, perRoom), "Chambre · Bureau");
  assert.equal(seriesName({ room: null, label: "Sonde du garage" }, perRoom), "Sonde du garage");
}

// La durée : 1 h, 24 h, 7 j (et non « 1 semaine »).
assert.deepEqual(WINDOWS.map((w) => w.label), ["1 h", "24 h", "7 j"]);
assert.deepEqual(WINDOWS.map((w) => w.key), ["1h", "24h", "7d"], "les clés mémorisées ne changent pas");

// La valeur : une espace insécable avant l'unité, virgule décimale.
assert.equal(degrees(21.8), `21,8${NBSP}°C`);

// Ligne 2 : « min 18,2 °C · max 23,1 °C · 46 % » ; les morceaux connus seulement.
{
  assert.equal(subLine({ range: { lo: 18.2, hi: 23.1 }, humidity: 46 }), `min 18,2${NBSP}°C · max 23,1${NBSP}°C · 46${NBSP}%`);
  assert.equal(subLine({ range: { lo: 16.1, hi: 20.4 }, humidity: null }), `min 16,1${NBSP}°C · max 20,4${NBSP}°C`);
  assert.equal(subLine({ range: null, humidity: 52 }), `52${NBSP}%`);
  assert.equal(subLine({ range: null, humidity: null }), "");
}

// Lecteur d'écran : le nom, la valeur, les extrêmes, l'humidité, et l'effet du toucher.
{
  const shown = rowLabel({ name: "Salon", stale: false, current: 21.8, range: { lo: 18.2, hi: 23.1 }, humidity: 46, hidden: false });
  assert.equal(shown, "Salon, 21,8 degrés, minimum 18,2, maximum 23,1, humidité 46 pour cent. Courbe affichée : toucher pour la masquer");
  const hidden = rowLabel({ name: "Chambre", stale: false, current: 19.3, range: null, humidity: null, hidden: true });
  assert.match(hidden, /Courbe masquée : toucher pour l'afficher$/);
  const stale = rowLabel({ name: "Chambre", stale: true, current: 19.3, range: null, humidity: null, hidden: false });
  assert.match(stale, /^Chambre, ne répond plus\./, "jamais « injoignable »");
}

// Le graphique, pour un lecteur d'écran.
assert.equal(
  chartLabel("24h", [{ name: "Salon", range: { lo: 18.2, hi: 23.1 } }, { name: "Chambre", range: null }]),
  "Températures sur 24 heures. Salon : de 18,2 à 23,1 °C.",
);
console.log("temps.test.mjs : ok");

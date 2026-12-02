// Essai à la main (non embarqué dans le serveur) : node crates/server/web/charts.test.mjs
// Les repères d'axe au changement d'heure (offset injecté, comme Europe/Paris).
import assert from "node:assert/strict";
import { axisRange, dayBands, roundMarks, tempChart, valueOnCurve, yLabel } from "./charts.js";

const sec = (iso) => Date.parse(iso) / 1000;
const fall = sec("2026-10-25T01:00:00Z"); // 3 h d'été -> 2 h d'hiver
const spring = sec("2026-03-29T01:00:00Z"); // 2 h d'hiver -> 3 h d'été
const paris = (change, before, after) => (t) => (t < change ? before : after);

// Heure d'hiver : l'heure locale 2 h existe deux fois, les deux instants sont des repères.
{
  const offset = paris(fall, 7200, 3600);
  const { marks, step } = roundMarks(sec("2026-10-24T22:00:00Z"), sec("2026-10-25T08:00:00Z"), offset);
  assert.equal(step, 3600);
  assert.equal(new Set(marks).size, marks.length, "instants distincts");
  assert.deepEqual([...marks].sort((a, b) => a - b), marks, "dans l'ordre");
  const twoAm = marks.filter((t) => (t + offset(t)) % 86400 === 7200);
  assert.equal(twoAm.length, 2, "2 h locale en double");
  assert.equal(twoAm[1] - twoAm[0], 3600);
  assert.equal(marks.length, 11); // 00 h à 09 h locales, 2 h comptée deux fois
}

// Heure d'été : l'heure locale 2 h n'existe pas, pas de repère pour elle.
{
  const offset = paris(spring, 3600, 7200);
  const { marks } = roundMarks(sec("2026-03-28T22:00:00Z"), sec("2026-03-29T06:00:00Z"), offset);
  assert.equal(marks.filter((t) => (t + offset(t)) % 86400 === 7200).length, 0);
  assert.equal(new Set(marks).size, marks.length);
}

// Courbe : interpolation dans un segment, rien dans un trou.
{
  const segments = [[{ at: 0, value: 10 }, { at: 100, value: 20 }], [{ at: 500, value: 30 }]];
  assert.equal(valueOnCurve(segments, 50), 15);
  assert.equal(valueOnCurve(segments, 300), null);
  assert.equal(valueOnCurve(segments, 500, 1), 30);
}
console.log("ok");

// Axe vertical (charte v2) : pas de 2 °C si la plage tient en 10 °C, sinon 4 °C ; des nombres seuls (C-06).
{
  assert.deepEqual(axisRange(16.1, 23.1).marks, [16, 18, 20, 22, 24], "la planche sans l'extérieur : 24, 22, 20, 18, 16");
  assert.deepEqual(axisRange(3.1, 23.1).marks, [0, 4, 8, 12, 16, 20, 24], "la planche avec l'extérieur : 0 à 24 par pas de 4");
  assert.equal(axisRange(3.1, 23.1).step, 4);
  assert.equal(axisRange(18.2, 23.1).min, 18);
  const flat = axisRange(20.1, 20.2);
  assert.ok(flat.max - flat.min >= 2 * flat.step, "une courbe plate garde deux intervalles");
  assert.ok(flat.min <= 20.1 && flat.max >= 20.2);
  for (const [lo, hi] of [[-5, 31], [0, 0.2], [12.3, 12.4], [3, 80], [-12, 24]]) {
    const a = axisRange(lo, hi);
    assert.ok(a.min <= lo && a.max >= hi, `contient ${lo}…${hi}`);
    assert.ok((a.max - a.min) / a.step <= 10, "dix intervalles au plus");
    assert.ok([2, 4, 10].includes(a.step));
  }
  assert.equal(yLabel(24, 2), "24");
  assert.ok(!yLabel(22, 2).includes("°"), "pas d'unité sur l'axe");
}

// Étiquettes d'une semaine : un jour par étiquette, centrée sur le jour ; les journées partielles trop courtes n'en ont pas.
{
  const day = 86400;
  const start = sec("2026-11-02T00:00:00Z");
  const marks = [1, 2, 3, 4, 5, 6].map((k) => start + k * day);
  const full = dayBands(start, start + 7 * day, marks);
  assert.equal(full.length, 7);
  assert.ok(Math.abs(full[0].fraction - 1 / 14) < 1e-9, "centrée sur son jour");
  const partial = dayBands(start - 3600, start + 6 * day + 3600, marks.slice(0, 6));
  assert.ok(partial.length <= 7 && partial.length >= 6);
  assert.ok(partial.every((d) => d.fraction >= 0.09 / 2), "pas d'étiquette dans une journée de quelques minutes");
}

// Le graphe (DOM minimal) : tirets pour l'extérieur, marqueurs carrés 8 × 8, axe selon les courbes affichées.
{
  const elements = [];
  globalThis.document = {
    createElementNS: (ns, name) => {
      const node = { name, attrs: {}, children: [], textContent: "", setAttribute(k, v) { this.attrs[k] = String(v); }, getAttribute(k) { return this.attrs[k]; }, appendChild(c) { this.children.push(c); return c; }, append(...cs) { this.children.push(...cs); }, replaceChildren(...cs) { this.children = cs; } };
      elements.push(node);
      return node;
    },
  };
  const walk = (n) => [n, ...n.children.flatMap(walk)];
  const t0 = sec("2026-11-02T00:00:00Z");
  const t1 = t0 + 86400;
  const curve = (v0, v1) => [[{ at: t0, value: v0 }, { at: (t0 + t1) / 2, value: (v0 + v1) / 2 }, { at: t1, value: v1 }]];
  const withOutside = tempChart([{ colorIndex: 0, dashed: true, segments: curve(3.1, 9.6) }, { colorIndex: 1, segments: curve(18.2, 23.1) }], t0, t1, { width: 393, height: 300 });
  const nodes = walk(withOutside.svg);
  const outsideLine = nodes.find((n) => n.name === "path" && n.attrs.class === "line s0 dash");
  assert.ok(outsideLine, "la courbe extérieure est en tirets (classe .dash, couleur s0)");
  assert.ok(!nodes.some((n) => n.name === "path" && n.attrs.class === "line s1 dash"), "une pièce n'est pas en tirets");
  const ends = nodes.filter((n) => n.name === "rect" && n.attrs.class?.startsWith("dot"));
  assert.equal(ends.length, 2, "un marqueur de fin par courbe");
  assert.ok(ends.every((n) => n.attrs.width === "8" && n.attrs.height === "8"), "carrés de 8 × 8");
  const labels = nodes.filter((n) => n.name === "text" && /^\d+$/.test(n.textContent)).map((n) => n.textContent);
  assert.deepEqual(labels, ["0", "4", "8", "12", "16", "20", "24"], "avec l'extérieur : 0 à 24 par pas de 4");
  assert.ok(nodes.filter((n) => n.name === "text" && /^\d+$/.test(n.textContent)).every((n) => n.attrs.x === "16"), "repères à 16 px du bord");
  const without = tempChart([{ colorIndex: 1, segments: curve(18.2, 23.1) }, { colorIndex: 2, segments: curve(16.1, 20.4) }], t0, t1, { width: 393, height: 300 });
  const labels2 = walk(without.svg).filter((n) => n.name === "text" && /^\d+$/.test(n.textContent)).map((n) => n.textContent);
  assert.deepEqual(labels2, ["16", "18", "20", "22", "24"], "sans l'extérieur : 16 à 24 par pas de 2");
  // Le curseur : un carré par courbe sous le doigt.
  withOutside.cursor.show((t0 + t1) / 2, [{ colorIndex: 0, value: 6 }, { colorIndex: 1, value: 20 }, { colorIndex: 2, value: null }]);
  const cursorSquares = walk(withOutside.svg).filter((n) => n.name === "rect" && n.attrs.class?.startsWith("dot")).length;
  assert.equal(cursorSquares, 4, "2 marqueurs de fin + 2 carrés du curseur (la valeur nulle n'en a pas)");
}
console.log("charts ok");

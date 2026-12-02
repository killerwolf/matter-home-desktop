// Captures de vérification sans maquette : comportements que la mesure d'écart ne couvre pas.
//   node crates/server/web-mock/capture.mjs --sortie /tmp/verif --ecrans crates/server/web-mock/ecrans-verif.mjs --sans-maquettes
// Un écran « non atteint » dit quelle vérification a échoué. Légende : voir ecrans.mjs.
const lampe = { texte: "Plafonnier" };
const charge = [{ attendre: lampe }, { pause: 500 }];
const titre = "document.getElementById('title')";
const barre = "document.getElementById('topbar')";

// Les tailles de texte calculées dans Chrome : html 17 px (1 rem), puis chaque style de l'échelle (GABARIT-MOBILE.md).
const tailles = `(() => {
  const mesure = (v) => { const p = document.createElement("span"); p.textContent = "x"; p.style.fontSize = v; document.body.append(p); const px = getComputedStyle(p).fontSize; p.remove(); return px; };
  const lu = { html: getComputedStyle(document.documentElement).fontSize, body: mesure("var(--fs-body)"), sub: mesure("var(--fs-sub)"), foot: mesure("var(--fs-foot)"), title2: mesure("var(--fs-title2)"), large: mesure("var(--fs-large-title)"), lhBody: getComputedStyle(document.body).lineHeight };
  window.__tailles = lu;
  return lu.html === "17px" && lu.body === "17px" && lu.sub === "15px" && lu.foot === "13px" && lu.title2 === "22px" && lu.large === "34px" && lu.lhBody === "22px";
})()`;

export default [
  { nom: "Tailles-de-texte", etapes: [...charge, { verifier: tailles, message: "html 17, corps 17, sous-titre 15, note 13, titre 2 22, grand titre 34, interligne 22" }] },
  { nom: "Tailles-de-texte-xxxlarge", etapes: [...charge, { taillePolice: "23px" }, { pause: 200 }, { js: tailles }, { verifier: "(() => { const t = Object.fromEntries(Object.entries(window.__tailles).map(([k, v]) => [k, Math.round(parseFloat(v))])); return t.html === 23 && t.body === 23 && t.sub === 19 && t.title2 === 28 && t.large === 40 && t.lhBody === 29; })()", message: "xxxLarge : corps 23, sous-titre 19, titre 2 28, grand titre 40, interligne 29 (GABARIT-MOBILE.md)" }] },

  // (a) Le grand titre (34 pt) se replie en titre de 17 pt au centre quand on défile, et revient en haut.
  { nom: "Titre-grand-avant", scenario: "grande-maison", etapes: [...charge,
    { verifier: `getComputedStyle(${titre}).fontSize === "34px" && !${barre}.classList.contains("collapsed")`, message: "grand titre de 34 pt avant le défilement" },
    { verifier: "document.documentElement.scrollHeight > innerHeight + 200", message: "la maison dépasse l'écran (scénario grande-maison)" }] },
  { nom: "Titre-replie", scenario: "grande-maison", etapes: [...charge,
    { defiler: null, y: 300 }, { pause: 400 },
    { verifier: `${barre}.classList.contains("collapsed") && getComputedStyle(${titre}).fontSize === "17px" && ${titre}.textContent === "Maison"`, message: "titre replié à 17 pt après défilement" },
    { verifier: `Math.abs(${barre}.getBoundingClientRect().top) < 1 && ${barre}.getBoundingClientRect().height === 106`, message: "la rangée de titre reste collée en haut, sans changer de hauteur" }] },
  { nom: "Titre-deplie-apres-retour", scenario: "grande-maison", etapes: [...charge,
    { defiler: null, y: 300 }, { pause: 300 }, { defiler: null, y: -300 }, { pause: 400 },
    { verifier: `!${barre}.classList.contains("collapsed") && getComputedStyle(${titre}).fontSize === "34px"`, message: "grand titre rétabli en haut de page" }] },

  // Aux grandes tailles de texte, « Températures » n'est pas tronqué : la pastille de mode passe sous le titre.
  { nom: "Titre-temperatures-grand-texte", etapes: [...charge, { clic: '#tabs [data-tab="temps"]' }, { attendre: { texte: "Salon" } }, { taillePolice: "23px" }, { pause: 500 },
    { verifier: `${titre}.scrollWidth <= ${titre}.clientWidth && ${titre}.textContent === "Températures"`, message: "le titre n'est pas tronqué (…)" },
    { verifier: `document.getElementById("mode-chip").getBoundingClientRect().top >= ${titre}.getBoundingClientRect().bottom - 1`, message: "la pastille de mode est sous le titre" }] },

  // (b) Une feuille plus haute que l'écran est plafonnée sous la zone sûre, et son contenu défile dedans
  //     (la poignée et la barre de titre restent en place). Petit écran : 375 × 540.
  { nom: "Feuille-plafonnee", taille: [375, 540],
    etapes: [...charge,
      { ouvrirFiche: [{ texte: "Pile faible", dans: "main, #view, [role=main]" }, { texte: "Thermomètre", avec: "pile faible" }], marque: [{ texte: "Informations techniques" }] }, { pause: 500 },
      { clic: { texte: "Informations techniques" } }, { pause: 400 },
      { verifier: `(() => { const s = document.getElementById("sheet"), b = document.getElementById("sheet-body"); return b.scrollHeight > b.clientHeight + 20 && Math.abs(s.getBoundingClientRect().top - 62) <= 1; })()`, message: "feuille plafonnée à 8 pt sous la zone sûre, contenu plus haut que son corps" },
      { js: `document.getElementById("sheet-body").scrollTop = 9999` }, { pause: 300 },
      { verifier: `(() => { const s = document.getElementById("sheet"), b = document.getElementById("sheet-body"); const r = s.getBoundingClientRect(); return b.scrollTop > 20 && r.bottom === innerHeight && r.top >= 62 - 1 && document.getElementById("sheet-bar").getBoundingClientRect().top < r.top + 40; })()`, message: "le corps défile, la barre de titre reste en haut de la feuille" }] },

  // (c) L'ordre des pièces : le lien d'entrée, le mode Modifier, un déplacement au clavier, l'enregistrement local, « Rétablir ».
  { nom: "Ordre-des-pieces", etapes: [...charge,
    { js: `localStorage.removeItem("ostal.rooms")` },
    { clic: { texte: "Modifier l'ordre des pièces" } }, { attendre: { texte: "Terminé" } }, { pause: 300 },
    { verifier: `document.querySelectorAll(".rank-list .grip").length >= 2 && document.getElementById("rooms-done").hidden === false && document.getElementById("settings-open").hidden === true`, message: "chaque pièce a sa poignée « ≡ » ; « Terminé » remplace le mode et « ⋯ »" },
    { js: `document.querySelector(".rank-list .grip").focus(); document.querySelector(".rank-list .grip").dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true }))` }, { pause: 400 },
    { verifier: `(() => { const k = JSON.parse(localStorage.getItem("ostal.rooms") || "null"); return Array.isArray(k) && k.length >= 2 && !!document.body.textContent.includes("Rétablir l'ordre du plan"); })()`, message: "l'ordre est enregistré (ostal.rooms) et « Rétablir l'ordre du plan » apparaît" },
    { clic: { texte: "Rétablir l'ordre du plan" } }, { pause: 300 },
    { verifier: `localStorage.getItem("ostal.rooms") === null`, message: "« Rétablir » efface la clé ostal.rooms" },
    { clic: { texte: "Terminé" } }, { pause: 300 },
    { verifier: `!!document.body.textContent.includes("Modifier l'ordre des pièces") && document.getElementById("rooms-done").hidden === true`, message: "« Terminé » ramène la liste et le lien d'entrée" }] },
];

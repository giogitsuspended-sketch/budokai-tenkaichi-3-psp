"use strict";
/* La ventana del conversor, la misma en Mac y en Android. No toca archivos: pide cosas al programa con pedir(acción, dato) y el programa llama a
 * desdeApp(mensaje). Mensajes:
 *   {tipo: "estado", so, idioma, disco, salida, psp, zip, iso, trabajando, actualizando, hay}     cómo está todo; con lo que cambie basta
 *   {tipo: "linea", texto}       una línea de convertir.py: «@P <tantos por mil> <texto>», «@ERROR <qué pasa>»; el resto se ignora
 *   {tipo: "fin", como: "bien" | "mal" | "parado", texto}
 *   {tipo: "aviso", clave, dato} un texto de textos.js
 *   {tipo: "actualizar", paso: "va" | "fin", clave, dato, mal}       el actualizador, solo en Android: lo que hace, o cómo acabó
 *   {tipo: "actualizar", paso: "mirado", clave, dato, estado, tiene, nueva, nota, aviso, avisoDato, antes}   qué hay y qué se puede hacer; aquí se pregunta */
(() => {
const $ = (id) => document.getElementById(id);
const IDIOMAS = { en: "English", es: "Español", pt: "Português", de: "Deutsch", fr: "Français", ru: "Русский", ja: "日本語", hi: "हिन्दी" };
const DIBUJOS = {
  abrir: '<path class="r" d="M4 9h9l3 4h12v14H4z"/><path d="M4 16h24"/>',
  salida: '<path class="r" d="M6 5h17l4 4v18H6z"/><path d="M11 5v7h10V5M11 27v-9h12v9"/>',
  disco: '<circle class="r" cx="16" cy="16" r="12"/><circle cx="16" cy="16" r="3.5"/><path d="M16 8a8 8 0 0 1 8 8"/>',
  psp: '<rect class="r" x="2" y="9" width="28" height="14" rx="7"/><rect x="9" y="12" width="14" height="8"/><path d="M5 16h2M25 16h2"/>',
  convertir: '<path class="r" d="M18 3 7 18h8l-2 11 12-16h-8z"/>',
  actualizar: '<circle class="r" cx="16" cy="16" r="13"/><path d="M16 23V10M10 15l6-6 6 6"/>',
};
const ORDEN = ["abrir", "salida", "disco", "psp", "convertir", "actualizar"];       // como en la ventana de Windows; actualizar, solo en Android
const e = { so: "", idioma: "en", disco: "", salida: "", psp: "", zip: false, iso: false, deCero: false, trabajando: false, actualizando: false, hay: false };
let aqui = "disco", parte = 0, dice = null, mal = false, responder = null;

const t = (clave, dato, i = 0) => ((TEXTOS[e.idioma] || TEXTOS.en)[clave] || TEXTOS.en[clave] || clave).replace(/%s/g, () => { const x = Array.isArray(dato) ? dato[i++] : dato; return x == null ? "" : x; });
const corto = (r) => (r || "").split(/[\\/]/).filter(Boolean).pop() || r || "";

function pedir(accion, dato) {
  const d = dato === undefined ? "" : JSON.stringify(dato);
  if (window.Android) window.Android.pedir(accion, d);
  else if (window.pywebview && window.pywebview.api) window.pywebview.api.pedir(accion, d);
}

function decir(texto, error) { dice = texto; mal = !!error; pintar(); }

function explica() {
  if (e.trabajando) return t("leyendo");
  if (!e.disco) return t("elige");
  return t(e.psp ? "listo_psp" : e.so === "android" ? "listo_android" : "listo", e.psp || e.salida) + "\n" + t("espacio");
}

function pintar() {
  document.documentElement.lang = e.idioma;
  for (const b of $("menu").children) {
    const k = b.dataset.k;
    b.hidden = e.so === "android" && (k === "psp" || k === "salida") || e.so !== "android" && k === "actualizar";
    b.classList.toggle("aqui", k === aqui);
    b.disabled = e.actualizando || e.trabajando && k !== "convertir" || k === "abrir" && !e.hay;
    b.querySelector("span").textContent = t(k === "convertir" && e.trabajando ? "cancelar" : k);
    b.querySelector("small").textContent = k === "disco" ? corto(e.disco) : k === "salida" ? e.salida : k === "psp" ? e.psp : "";
  }
  [...$("bolas").children].forEach((b, i) => b.style.setProperty("--llena", Math.max(0, Math.min(1, parte * 7 / 1000 - i))));
  document.body.classList.toggle("hecho", parte >= 1000);
  $("tanto").textContent = e.trabajando || parte ? (parte / 10).toFixed(parte >= 1000 ? 0 : 1) + " %" : "";
  $("barra").setAttribute("aria-valuenow", Math.round(parte / 10));
  for (const c of $("opciones").querySelectorAll("input")) {
    c.checked = !!e[c.dataset.k];
    c.disabled = e.trabajando || e.actualizando;
    c.nextSibling.textContent = t("op_" + c.dataset.k);
    c.parentNode.hidden = e.so === "android" && c.dataset.k === "zip";
  }
  $("idioma").value = e.idioma;
  $("idioma").disabled = e.trabajando || e.actualizando;
  $("texto").textContent = dice || explica();
  $("mensaje").classList.toggle("mal", mal);
}

/* Con `otro`, un botón más, que llama a `g`. Sin `si`, no hay botón de sí. */
function preguntar(texto, si, no, f, otro, g) {
  $("que").textContent = texto;
  $("si").textContent = si || "";
  $("si").hidden = !si;
  $("otro").textContent = otro || "";
  $("otro").hidden = !otro;
  $("no").textContent = no;
  $("pregunta").hidden = false;
  responder = (r) => { $("pregunta").hidden = true; responder = null; if (r === "otro") g(); else if (r) f(); };
  $("no").focus();
}

/* Antes de escribir se enseña lo que hay y lo que se va a poner. Por defecto, no. */
function mirado(m) {
  const puede = m.estado === "SePuede", rara = m.estado === "Desconocida", pone = (que) => () => { e.actualizando = true; decir(t(que === "poner" ? "act_poniendo" : "act_volviendo")); pedir(que); };
  const aviso = m.aviso ? "\n" + t(m.aviso, m.avisoDato) + " " + t("act_el_de_dentro") : "", que = t(m.clave, m.dato);
  decir(que + aviso, !puede && !rara && m.estado !== "AlDia" && m.estado !== "MasNueva");
  if (!puede && !rara && m.antes == null) return;
  preguntar(t("act_tiene", m.tiene) + "\n" + t("act_nueva", m.nueva) + (m.nota ? "\n" + m.nota : "") + "\n\n" + que + aviso + (puede ? "\n\n" + t("act_pregunta") : rara ? "\n\n" + t("act_pregunta_rara") : ""),
    puede || rara ? t("actualizar") : "", t("act_no"), pone("poner"), m.antes == null ? "" : t("act_volver", m.antes), pone("volver"));
}

function elegir(k) {
  if (e.actualizando) return;
  aqui = k;
  if (k === "actualizar") decir(t("act_elige"));
  if (k === "convertir") {
    if (e.trabajando) return preguntar(t("parar"), t("cancelar"), t("seguir"), () => pedir("parar"));
    if (!e.disco) { aqui = "disco"; return pedir("disco"); }
    parte = 0;
    e.trabajando = true;
    decir(null);
    return pedir("convertir", { zip: e.zip, iso: e.iso, deCero: e.deCero });
  }
  pintar();
  if (!e.trabajando) pedir(k);
}

window.desdeApp = (m) => {
  if (typeof m === "string") m = JSON.parse(m);
  if (m.tipo === "estado") {
    const antes = e.disco + e.salida + e.psp;
    for (const k of Object.keys(e)) if (k in m) e[k] = m[k];
    if (!IDIOMAS[e.idioma]) e.idioma = "en";
    if (antes !== e.disco + e.salida + e.psp) { dice = null; mal = false; parte = 0; aqui = e.disco ? "convertir" : "disco"; }
    pintar();
  } else if (m.tipo === "linea") {
    const x = /^@P (\d+) ?(.*)$/.exec(m.texto);
    if (x) { parte = Math.min(1000, +x[1]); decir(x[2][0] === "#" ? t(x[2].slice(1)) : x[2].replace(/\|/g, "\n")); }
  } else if (m.tipo === "fin") {
    e.trabajando = false;
    if (m.como === "bien") { parte = 1000; e.hay = true; e.deCero = false; aqui = "abrir"; decir(t("hecho", m.texto) + "\n" + t("privado")); }
    else { aqui = "convertir"; decir(m.como === "parado" ? t("parado") : t("error", !m.texto ? t("cerrado") : m.texto[0] === "#" ? t(m.texto.slice(1), m.dato) : m.texto), m.como !== "parado"); }
  } else if (m.tipo === "actualizar") {
    e.actualizando = m.paso === "va";
    aqui = "actualizar";
    parte = 0;
    if (m.paso === "mirado") mirado(m); else decir(t(m.clave, m.dato), m.mal);
  } else if (m.tipo === "aviso") decir(t(m.clave, m.dato), m.mal);
};

for (const k of ORDEN) {
  const b = document.createElement("button");
  b.className = "fila";
  b.dataset.k = k;
  b.innerHTML = '<svg viewBox="0 0 32 32" aria-hidden="true">' + DIBUJOS[k] + "</svg><div><span></span><small></small></div>";
  b.onclick = () => elegir(k);
  b.onpointerenter = (x) => { if (x.pointerType === "mouse" && !b.disabled) { aqui = k; pintar(); } };
  b.onfocus = () => { if (aqui !== k) { aqui = k; pintar(); } };
  $("menu").append(b);
}
const estrella = (x, y, r) => "M" + Array.from({ length: 10 }, (_, i) => { const a = Math.PI * (i / 5 - .5), q = i % 2 ? r * .42 : r; return (x + q * Math.cos(a)).toFixed(1) + " " + (y + q * Math.sin(a)).toFixed(1); }).join("L") + "Z";
const SITIOS = [[[16, 16]], [[11, 12], [21, 20]], [[16, 9], [10, 20], [22, 20]], [[11, 11], [21, 11], [11, 21], [21, 21]], [[16, 16], [9, 10], [23, 10], [9, 22], [23, 22]],
  [[11, 8], [21, 8], [9, 16], [23, 16], [11, 24], [21, 24]], [[16, 16], [11, 8], [21, 8], [7, 16], [25, 16], [11, 24], [21, 24]]];
SITIOS.forEach((s, n) => {
  const b = document.createElement("div");
  b.className = "bola";
  b.innerHTML = '<i></i><svg viewBox="0 0 32 32"><path d="' + s.map(([x, y]) => estrella(x, y, n ? 4.4 : 7)).join("") + '"/></svg>';
  $("bolas").append(b);
});
for (const k of ["iso", "zip", "deCero"]) {
  const l = document.createElement("label"), c = document.createElement("input");
  c.type = "checkbox";
  c.dataset.k = k;
  c.onchange = () => { e[k] = c.checked; pintar(); };
  l.append(c, document.createElement("span"));
  $("opciones").append(l);
}
for (const [c, n] of Object.entries(IDIOMAS)) $("idioma").add(new Option(n, c));
$("idioma").onchange = () => { e.idioma = $("idioma").value; dice = null; mal = false; pintar(); pedir("idioma", e.idioma); };
$("si").onclick = () => responder && responder(true);
$("otro").onclick = () => responder && responder("otro");
$("no").onclick = () => responder && responder(false);
document.addEventListener("keydown", (x) => {
  if (responder) { if (x.key === "Escape") responder(false); return; }
  if (x.key !== "ArrowDown" && x.key !== "ArrowUp" || x.target.tagName === "SELECT") return;
  const v = [...$("menu").children].filter((b) => !b.hidden && !b.disabled), i = v.findIndex((b) => b.dataset.k === aqui);
  const b = v[Math.max(0, Math.min(v.length - 1, i + (x.key === "ArrowDown" ? 1 : -1)))];
  if (b) b.focus();
  x.preventDefault();
});
// el botón de atrás de Android: true si aquí había algo que cerrar
window.atras = () => { if (!responder) return false; responder(false); return true; };
pintar();
const listo = () => pedir("listo");
if (window.Android) listo(); else if (window.pywebview && window.pywebview.api) listo(); else window.addEventListener("pywebviewready", listo);
})();

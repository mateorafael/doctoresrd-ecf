// UI sin dependencias externas. Toda acción fiscal se revalida en Rust (fail-closed).
function inv(c, a) {
  const api = window.__TAURI__ && window.__TAURI__.core;
  if (!api) return Promise.reject("La app no pudo conectar con el programa. Ciérrela y ábrala de nuevo.");
  return api.invoke(c, a);
}
const $ = (id) => document.getElementById(id);
const MSG = {
  NotLoggedIn: "Entre con su cuenta de DoctoresRD.",
  NotPaid: "Su pago de DoctoresRD no está al día. Renueve en doctoresrd.com para entrar.",
  Unverifiable: "No pudimos confirmar su pago (¿sin internet?). El programa se queda cerrado hasta poder comprobarlo.",
};
let paso = 0;
let homeShown = false;
let view = "pos";
const S = {};
const cart = [];
const STORE = "doctoresrd-facturas";
function loadInvoices(){
  try { return JSON.parse(localStorage.getItem(STORE) || "[]"); }
  catch { return []; }
}
function saveInvoices(list){ localStorage.setItem(STORE, JSON.stringify(list)); }
function sameDay(iso){
  const a = new Date(iso), b = new Date();
  return a.getFullYear()===b.getFullYear() && a.getMonth()===b.getMonth() && a.getDate()===b.getDate();
}
function whenText(iso){
  const d = new Date(iso);
  const now = new Date();
  const t = d.toLocaleTimeString("es-DO",{hour:"numeric",minute:"2-digit"});
  if (sameDay(iso)) return "Hoy, " + t;
  return d.toLocaleDateString("es-DO",{day:"numeric",month:"short"}) + ", " + t;
}
function rememberInvoice(inv){
  const list = loadInvoices();
  list.unshift(inv);
  saveInvoices(list);
}
function renderInvoices(){
  const q = ($("inv-q").value || "").trim().toLowerCase();
  const list = loadInvoices().filter(x => !q || (x.cliente||"").toLowerCase().includes(q) || (x.servicios||"").toLowerCase().includes(q));
  const today = loadInvoices().filter(x => sameDay(x.fecha));
  const sum = today.reduce((s,x)=>s+x.total,0);
  $("inv-today").textContent = today.length
    ? ("Hoy: " + money(sum) + " · " + today.length + (today.length===1?" factura":" facturas"))
    : "Hoy todavía no ha cobrado.";
  $("inv-list").innerHTML = list.map(x => `
    <div class="inv-row">
      <div class="inv-top">
        <b>${x.cliente || "Sin nombre"}</b>
        <span class="inv-amt">${money(x.total)}</span>
      </div>
      <p class="small">${whenText(x.fecha)} · ${x.para} · ${x.servicios}<br>${x.estado}</p>
      <button type="button" class="sec again" data-id="${x.id}">Cobrar otra vez</button>
    </div>`).join("");
  $("inv-list").querySelectorAll(".again").forEach(b => b.onclick = () => repeatInvoice(b.dataset.id));
}
function repeatInvoice(id){
  const x = loadInvoices().find(i => String(i.id)===String(id));
  if (!x) return;
  $("pos-tipo").value = x.tipo;
  $("pos-cliente").value = x.cliente || "";
  $("pos-rnc").value = x.rnc || "";
  toggleRnc();
  cart.length = 0;
  (x.items||[]).forEach(it => cart.push({...it}));
  renderCart();
  showView("pos");
}

const PASOS = [
 ["Empezar", () => `
  <h2>1. Antes de facturar</h2>
  <p>Impuestos Internos (la DGII) le pide algunos datos la primera vez. Eso se hace aquí, en este computador.</p>
  <div class="tip">Usted es quien factura. DoctoresRD solo le da este programa.
  Su firma digital y sus facturas se quedan <b>en esta computadora</b>; no se suben a DoctoresRD.</div>
  <p>Va a necesitar: su RNC o cédula, acceso a la Oficina Virtual de Impuestos Internos, y el archivo de su firma digital (el que le entregaron cuando la pidió).</p>`],
 ["Sus datos", () => `
  <h2>2. Sus datos</h2>
  <p>Escríbalos tal como aparecen en Impuestos Internos. Si es persona física, use su cédula (11 dígitos) sin guiones. Si es una clínica o empresa, el RNC (9 dígitos).</p>
  <input id="rnc" placeholder="Su RNC o cédula" value="${S.rnc||""}" inputmode="numeric">
  <input id="razon" placeholder="Su nombre, como figura en Impuestos Internos" value="${S.razon||""}">
  <div class="tip">Si no está seguro del nombre exacto, búsquelo en dgii.gov.do › Consultas › RNC.</div>`],
 ["Firma", () => `
  <h2>3. Su firma digital</h2>
  <p>Elija el archivo que le dieron al pedir su firma digital. Casi siempre termina en .p12 o .pfx, y tiene una contraseña.</p>
  <div class="tip">Se guarda <b>solo en esta computadora</b>. No se sube a internet. Si cambia de computador, tendrá que cargarlo otra vez.</div>
  <button id="pick" class="sec">Elegir archivo</button> <span id="p12name">${S.p12||""}</span>
  <input id="p12pw" type="password" placeholder="Contraseña del archivo">
  <button id="savecert">Guardar en este computador</button> <p id="certmsg"></p>`],
 ["Tipos", () => `
  <h2>4. Qué facturas va a usar</h2>
  <p>Marque las que necesita. Impuestos Internos le da una serie de números para cada tipo.</p>
  ${[["31","Para empresas o seguros, cuando piden factura con RNC."],
     ["32","Para pacientes."],
     ["33","Para cobrar algo que faltó en una factura ya hecha."],
     ["34","Para anular o rebajar una factura ya hecha."]]
    .map(([c,t])=>`<label><input type="checkbox" class="tipo" value="${c}" style="width:auto;display:inline" ${(S.tipos||["31","32","34"]).includes(c)?"checked":""}> ${t}</label><br>`).join("")}`],
 ["Pruebas", () => `
  <h2>5. Probar la conexión</h2>
  <p>Empiece en <b>Pruebas</b>. El modo real es solo cuando Impuestos Internos ya lo autorizó a facturar en serio.</p>
  <select id="amb"><option value="TesteCF">Pruebas</option><option value="CerteCF">En proceso de autorización</option><option value="eCF">Ya autorizado (facturas de verdad)</option></select>
  <button id="probar">Probar si llega a Impuestos Internos</button><p id="probmsg"></p>`],
 ["Listo", () => `
  <h2>6. Qué hacer en Impuestos Internos</h2>
  <ol>
   <li>Entre a la Oficina Virtual › Facturación Electrónica › <b>Solicitud para ser Emisor Electrónico</b>.</li>
   <li>En software de facturación, marque <b>"Adquirido a través de un proveedor externo"</b>.
     Proveedor: <b>Rafael Mateo / DoctoresRD</b>. No marque que usted lo desarrolló, ni que es software propio.</li>
   <li>Haga las pruebas que ellos piden, usando “En proceso de autorización”.</li>
   <li>Pida los números de factura para los tipos que marcó.</li>
   <li>Cuando lo autoricen, cambie a “Ya autorizado”.</li>
  </ol>
  <div class="alert">La solicitud también pide unas direcciones de internet para recibir facturas de otras empresas.
  Este programa <b>todavía no hace eso</b>, y DoctoresRD no pone esas direcciones por usted.
  No escriba direcciones de doctoresrd.com ahí. Le avisamos cuando exista una solución.</div>
  <div class="tip">Guarde copias de sus facturas (por ejemplo en su propio Google Drive). Eso es responsabilidad suya.</div>
  <button id="exp" class="sec">Sacar facturas guardadas</button>`],
];

function money(cents){
  return "RD$ " + (cents/100).toLocaleString("es-DO",{minimumFractionDigits:2, maximumFractionDigits:2});
}
function centsOf(v){
  const n = parseFloat(String(v).replace(/,/g,""));
  return Number.isFinite(n) ? Math.round(n*100) : 0;
}
function totalCents(){
  return cart.reduce((sum, it) => sum + it.precio, 0);
}
function renderCart(){
  const box = $("pos-items");
  box.innerHTML = cart.map((it,i) => `
    <div class="ticket-row">
      <div>${it.nombre}</div>
      <div>${money(it.precio)}</div>
      <button type="button" class="rm" data-i="${i}">Quitar</button>
    </div>`).join("");
  box.querySelectorAll(".rm").forEach(b => b.onclick = () => { cart.splice(+b.dataset.i,1); renderCart(); });
  $("pos-total").textContent = money(totalCents());
  $("pos-msg").textContent = "";
}
function toggleRnc(){
  $("pos-rnc-wrap").hidden = $("pos-tipo").value !== "E31";
}
function addItem(){
  const nombre = $("pos-desc").value.trim();
  const precio = centsOf($("pos-precio").value);
  if (!nombre) { $("pos-msg").textContent = "Escriba lo que va a cobrar."; return; }
  if (precio <= 0) { $("pos-msg").textContent = "Escriba el precio."; return; }
  cart.push({ nombre, cantidad: 100, precio, itbis: false });
  $("pos-desc").value = "";
  $("pos-precio").value = "";
  $("pos-desc").focus();
  renderCart();
}
function cobrar(){
  if (!cart.length) { $("pos-msg").textContent = "Sume al menos un servicio."; return; }
  const tipo = $("pos-tipo").value;
  const cliente = $("pos-cliente").value.trim();
  const rnc = $("pos-rnc").value.trim();
  if (tipo === "E31" && !rnc) { $("pos-msg").textContent = "Para una empresa o un seguro, escriba su RNC."; return; }
  const t = totalCents();
  $("pos-msg").textContent = "";
  inv("issue_invoice", {
    ambiente: "TesteCF",
    factura: {
      tipo, encf: null, fecha_vencimiento_secuencia: null,
      tipo_ingresos: "01", tipo_pago: 1,
      emisor: { rnc: S.rnc || "", razon_social: S.razon || "", direccion: S.direccion || "N/D" },
      fecha_emision: new Date().toLocaleDateString("es-DO",{day:"2-digit",month:"2-digit",year:"numeric"}).replace(/\//g,"-"),
      comprador: (rnc || cliente) ? { rnc: rnc || null, razon_social: cliente || null } : null,
      items: cart.map(it => ({ nombre: it.nombre, gravado_itbis18: false, servicio: true, cantidad_centesimas: 100, precio_centavos: it.precio })),
      referencia: null, indicador_nota_credito: null, fecha_hora_firma: ""
    }
  }).then(r => {
    finishInvoice(cliente, rnc, tipo, t, "Enviada a Impuestos Internos");
  }).catch(e => {
    const msg = errText(e);
    if (/not found|unknown|issue_invoice/i.test(msg)) {
      finishInvoice(cliente, rnc, tipo, t, "Guardada en este computador. Para enviarla a Impuestos Internos, complete Ajustes.");
    } else {
      $("pos-msg").textContent = msg;
    }
  });
}
function finishInvoice(cliente, rnc, tipo, total, estado){
  rememberInvoice({
    id: Date.now(),
    fecha: new Date().toISOString(),
    cliente, rnc, tipo,
    para: tipo==="E31" ? "Empresa o seguro" : "Paciente",
    items: cart.map(it => ({...it})),
    servicios: cart.map(it => it.nombre).join(", "),
    total, estado
  });
  cart.length = 0;
  $("pos-cliente").value = "";
  $("pos-rnc").value = "";
  $("pos-desc").value = "";
  $("pos-precio").value = "";
  renderCart();
  $("pos-msg").textContent = "Listo. La ve en Facturas.";
  showView("invoices");
}

function render(){
  $("steps").innerHTML = PASOS.map((p,i)=>`<span class="${i===paso?"on":""}">${i+1}. ${p[0]}</span>`).join("");
  $("step").innerHTML = PASOS[paso][1]();
  $("prev").hidden = paso===0; $("next").hidden = paso===PASOS.length-1;
  if ($("pick")) $("pick").onclick = async()=>{ const f = await window.__TAURI__.dialog.open({filters:[{name:"Firma digital",extensions:["p12","pfx"]}]}); if(f){S.p12=f;$("p12name").textContent=f;} };
  if ($("savecert")) $("savecert").onclick = ()=> inv("save_certificate",{p12Path:S.p12,password:$("p12pw").value})
     .then(()=>{$("certmsg").textContent="Guardada en este computador.";$("p12pw").value="";}).catch(gateErr);
  if ($("probar")) $("probar").onclick = ()=> inv("test_connection",{ambiente:$("amb").value}).then(m=>$("probmsg").textContent=m).catch(gateErr);
  if ($("exp")) $("exp").onclick = exportar;
}
function save(){ if($("rnc")){S.rnc=$("rnc").value.trim();S.razon=$("razon").value.trim();}
  const t=[...document.querySelectorAll(".tipo")]; if(t.length) S.tipos=t.filter(x=>x.checked).map(x=>x.value); }
async function exportar(){ const d = await window.__TAURI__.dialog.open({directory:true}); if(d) inv("export_issued",{dest:d}).then(n=>alert(`${n} factura(s) copiada(s).`)).catch(e=>alert(errText(e))); }
function errText(e){
  if (e == null) return "Algo salió mal.";
  if (typeof e === "string") return e;
  if (typeof e === "object") return e.message || e.error || JSON.stringify(e);
  return String(e);
}
function gateErr(e){ check(); alert(errText(e)); }
let entering = false;
function showApp(ok){
  const gate = $("gate"), app = $("app");
  gate.hidden = ok;
  app.hidden = !ok;
  gate.style.display = ok ? "none" : "flex";
  app.style.display = ok ? "block" : "none";
}
function showView(name){
  view = name;
  $("view-pos").hidden = name !== "pos";
  $("view-setup").hidden = name !== "setup";
  $("view-invoices").hidden = name !== "invoices";
  $("nav-pos").classList.toggle("on", name === "pos");
  $("nav-setup").classList.toggle("on", name === "setup");
  $("nav-invoices").classList.toggle("on", name === "invoices");
  if (name === "setup") render();
  if (name === "pos") { toggleRnc(); renderCart(); }
  if (name === "invoices") renderInvoices();
}
async function buscarActualizacion(){
  const msg = document.getElementById("upd-msg");
  try {
    const api = window.__TAURI__ && window.__TAURI__.updater;
    if (!api || !api.check) {
      if (msg) msg.textContent = "Esta copia no puede buscar actualizaciones.";
      return;
    }
    if (msg) msg.textContent = "Buscando…";
    const u = await api.check();
    if (!u) { if (msg) msg.textContent = "Ya tiene la versión más reciente."; return; }
    if (confirm("Hay una versión nueva (" + u.version + "). ¿Instalar ahora?")) {
      await u.downloadAndInstall();
      await window.__TAURI__.process.relaunch();
    } else if (msg) msg.textContent = "";
  } catch (e) {
    if (msg) msg.textContent = "No se pudo buscar actualizaciones: " + errText(e);
  }
}
function on(id, ev, fn){
  const n = document.getElementById(id);
  if (n) n.addEventListener(ev, fn);
}
async function check(){
  try {
    const s = await inv("license_status");
    const ok = String(s).trim() === "Allowed";
    showApp(ok);
    if (ok) {
      $("gate-msg").textContent = "";
      if (!homeShown) {
        homeShown = true;
        try { showView("pos"); } catch (e) { console.error(e); }
      }
    } else {
      homeShown = false;
      $("gate-msg").textContent = MSG[s] || ("No se pudo entrar (" + errText(s) + ")");
    }
  } catch (e) {
    if (!homeShown) {
      showApp(false);
      $("gate-msg").textContent = errText(e);
    }
  }
}
on("btn-login", "click", () => {
  entering = true;
  $("gate-msg").textContent = "Entrando…";
  inv("login", { email: $("email").value.trim(), password: $("pw").value })
    .then(check)
    .catch(e => { $("gate-msg").textContent = errText(e); })
    .finally(() => { entering = false; });
});
["email","pw"].forEach(id => on(id, "keydown", e => {
  if (e.key === "Enter") { const b = document.getElementById("btn-login"); if (b) b.click(); }
}));
try {
  on("btn-logout", "click", ()=> inv("logout").then(check));
  on("btn-upd", "click", buscarActualizacion);
  on("btn-export-gate", "click", exportar);
  on("nav-pos", "click", ()=> showView("pos"));
  on("nav-invoices", "click", ()=> showView("invoices"));
  on("nav-setup", "click", ()=> showView("setup"));
  on("inv-q", "input", renderInvoices);
  on("pos-add", "click", addItem);
  on("pos-cobrar", "click", cobrar);
  on("pos-tipo", "change", toggleRnc);
  ["pos-desc","pos-precio"].forEach(id => on(id, "keydown", e => {
    if (e.key === "Enter") { e.preventDefault(); addItem(); }
  }));
  on("next", "click", ()=>{ save(); paso++; render(); });
  on("prev", "click", ()=>{ save(); paso--; render(); });
} catch (e) { console.error(e); }
window.addEventListener("focus", () => { if (!entering) check(); });
check();

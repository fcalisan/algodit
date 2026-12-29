// Kilitli sitenin yerine gelen sayfa: sebep ve süre sorar.

const HINT = "Süreyi boş bırakırsan iş bitene kadar açık kalır.";
const byId = (id) => document.getElementById(id);
const [form, note] = [document.forms[0], byId("note")];

/** Sekmenin asıl adresi. Yalnızca web adresine dönülür. */
function target() {
  try {
    const url = new URL(decodeURIComponent(location.hash.slice(1)));
    return ["http:", "https:"].includes(url.protocol) ? url : null;
  } catch {
    return null;
  }
}

const url = target();
const host = url?.hostname.replace(/\.$/, "").replace(/^www\./, "");
/** Algodit'in listesindeki ad. */
let site = host;
let isOpen = false;

/** Arkadaki sekme öne gelince döner: hepsi birden yüklenip çalmaya başlamasın. */
function goBack() {
  if (isOpen && url && document.visibilityState === "visible") location.replace(url);
}

function show({ sites, theme }) {
  isOpen = !Object.hasOwn(sites, host);
  if (isOpen) return goBack();
  site = sites[host];
  byId("site").textContent = `${site} odak sürerken kilitli.`;
  document.title = `Kilitli: ${site}`;
  if (theme) {
    const root = document.documentElement;
    root.dataset.style = theme.style;
    for (const [name, value] of Object.entries(theme.values)) {
      root.style.setProperty(`--${name}`, value);
    }
  }
  if (document.body.hidden) {
    document.body.hidden = false;
    byId("reason").focus();
  }
}

function say(problem) {
  note.textContent = problem ?? HINT;
  note.classList.toggle("problem", Boolean(problem));
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  const [reason, length] = [byId("reason").value, byId("length").value];
  const answer = await chrome.runtime.sendMessage({ type: "unlock", site, reason, length });
  say(answer.problem);
  if (answer.field) byId(answer.field).focus();
});
form.addEventListener("input", () => say());
byId("close").addEventListener("click", async () => {
  const tab = await chrome.tabs.getCurrent();
  chrome.tabs.remove(tab.id);
});
document.addEventListener("visibilitychange", goBack);
chrome.runtime.onMessage.addListener((message) => {
  if (message.type === "state") show(message.state);
});

say();
show(await chrome.runtime.sendMessage({ type: "ask-state" }));

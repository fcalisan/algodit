// Algodit'e bağlanır ve kilitli sitelerin sekmelerini kilit sayfasına götürür.
// Kilit için Algodit'e yalnızca izin istenen sitenin adı gider; adres ve başlık
// yalnızca kaydedilen sayfada ve görselde gider (`save.js`).

import { bindSaving, onKept } from "./save.js";

const HOST = "com.algoriel.algodit";
const LOCK_PAGE = chrome.runtime.getURL("lock.html");
const RETRY_AFTER = 5000;
/** `sites`: tarayıcının yazdığı ad (`xn--mzik-0ra.com`) ve listedeki adı. */
const OPEN = { sites: {}, theme: null };

let port = null;
let state = OPEN;
let lastId = 0;
/** Yanıtı beklenen izin istekleri. */
const asked = new Map();
/** Kilitlenen sekmelerin başlıkları: kilit sayfasından kaydedilen sayfa adını korusun. */
const titles = new Map();
/** İlk durum gelince çözülür: açılıştaki kilit sayfası erken karar vermesin. */
let arrived;
const known = new Promise((resolve) => (arrived = resolve));

/** `https://www.youtube.com/a` için `youtube.com`. */
function siteOf(url) {
  if (!URL.canParse(url)) return null;
  const { protocol, hostname } = new URL(url);
  if (protocol !== "http:" && protocol !== "https:") return null;
  return hostname.replace(/\.$/, "").replace(/^www\./, "");
}

function isLocked(url) {
  return Object.hasOwn(state.sites, siteOf(url));
}

/** Yalnızca o ad: alt adı ve benzeri açık kalır. */
function rule(site, index) {
  const name = site.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return {
    id: index + 1,
    action: { type: "block" },
    condition: {
      regexFilter: `^https?://([^/@]*@)?(www\\.)?${name}\\.?(:[0-9]+)?/`,
      resourceTypes: ["main_frame"],
    },
  };
}

/** Kurallar sırayla kurulur: geç kalan eski durum yenisini ezmesin. */
let applying = Promise.resolve();
function apply(next) {
  state = next;
  applying = applying.then(applyState).catch(console.error);
  return applying;
}

async function applyState() {
  const old = await chrome.declarativeNetRequest.getSessionRules();
  await chrome.declarativeNetRequest.updateSessionRules({
    removeRuleIds: old.map((rule) => rule.id),
    addRules: Object.keys(state.sites).map(rule),
  });
  for (const tab of await chrome.tabs.query({})) lock(tab.id, tab.url, tab.title);
  // Açık kilit sayfası yoksa haberi alan olmaz.
  chrome.runtime.sendMessage({ type: "state", state }).catch(() => {});
}

function lock(tab, url, title = "") {
  if (url && isLocked(url)) {
    titles.set(tab, title);
    const page = `${LOCK_PAGE}#${encodeURIComponent(url)}`;
    // Sekme o arada kapanmış olabilir.
    chrome.tabs.update(tab, { url: page }).catch(() => {});
  }
}

/** Yenilenen eklentinin sayfaları kapanır: kilitli sekmeler önce adreslerine döner. */
async function reload() {
  // Klasördeki de aynı sürümse yenilemek bir şey değiştirmez.
  const files = await fetch(chrome.runtime.getURL("manifest.json"), { cache: "no-store" });
  const { version_name: build } = await files.json();
  if (build === chrome.runtime.getManifest().version_name) return;
  await apply(OPEN);
  for (let look = 0; look < 30; look++) {
    const tabs = await chrome.tabs.query({ url: `${LOCK_PAGE}*` });
    if (tabs.length === 0) break;
    if (look === 0) {
      for (const tab of tabs) chrome.tabs.update(tab.id, { url: lockedUrl(tab.url) }).catch(() => {});
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  chrome.runtime.reload();
}

function lockedUrl(page) {
  return decodeURIComponent(new URL(page).hash.slice(1));
}

/** Köprü Algodit kapalıyken de açıktır; o zaman tema göndermez. */
function isAlgoditOpen() {
  return port !== null && state.theme !== null;
}

/** Algodit kapalıysa `false` döner. */
function send(message) {
  if (!isAlgoditOpen()) return false;
  port.postMessage(message);
  return true;
}

/** Sekmedeki sayfa; kilit sayfasında onun yerine geçtiği sayfa. */
function pageOf(tab) {
  const { id, url = "", title = "" } = tab;
  if (!url.startsWith(LOCK_PAGE)) return { url, title };
  return { url: lockedUrl(url), title: titles.get(id) ?? "" };
}

function connect() {
  port = chrome.runtime.connectNative(HOST);
  port.onMessage.addListener(async (message) => {
    if (message.type === "state") {
      const sites = message.sites.map((name) => [siteOf(`https://${name}`), name]);
      await apply({ sites: Object.fromEntries(sites), theme: message.theme });
      arrived();
    } else if (message.type === "answer") {
      asked.get(message.id)?.(message);
      asked.delete(message.id);
    } else if (message.type === "kept") {
      onKept(message.problem);
    } else if (message.type === "reload") {
      await reload();
    }
  });
  port.onDisconnect.addListener(async () => {
    // Okunmayan hata tarayıcının kaydına yazılır.
    void chrome.runtime.lastError;
    port = null;
    for (const answer of asked.values()) answer({ problem: "Algodit kapalı." });
    asked.clear();
    await apply(OPEN);
    arrived();
    setTimeout(connect, RETRY_AFTER);
  });
  port.postMessage({ type: "hello", build: chrome.runtime.getManifest().version_name });
}

chrome.tabs.onUpdated.addListener((id, change) => lock(id, change.url));
chrome.tabs.onRemoved.addListener((id) => titles.delete(id));

chrome.runtime.onMessage.addListener((message, sender, answer) => {
  if (sender.id !== chrome.runtime.id) return false;
  if (message.type === "ask-state") {
    known.then(() => answer(state));
    return true;
  }
  if (message.type === "unlock") {
    if (!port) {
      answer({ problem: "Algodit kapalı." });
      return false;
    }
    const id = ++lastId;
    asked.set(id, answer);
    const { site, reason, length } = message;
    port.postMessage({ type: "unlock", id, site, reason, length });
    return true;
  }
  return false;
});

bindSaving({ known, send, pageOf });
connect();

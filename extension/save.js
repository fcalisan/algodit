// Sayfayı ve görseli Algodit'e kaydeder. Sayfanın yalnızca başlığı ve adresi
// gider; görselin nereye ekleneceğini Algodit sorar.

const SAVE_PAGE = "Sayfayı Algodit'e kaydet";
const CLOSED = "Algodit kapalı, kaydedilmedi.";
const LONG_URL = "Sayfanın adresi çok uzun, kaydedilmedi.";
const NO_IMAGE = "Site bu görseli vermiyor, ekrandan da alınamadı.";
/** Köprü 1 MB'den uzun mesajda kapanır, siteler de açılır: görsel parçalarla gider. */
const PART = 384 * 1024;
/** Aynı nedenle: `data:` ile başlayan bir adres tek başına 1 MB'yi aşabilir. */
const LONGEST_URL = 64 * 1024;
const LONGEST_TITLE = 1000;
/** `core/images.rs` içindekiyle aynı. */
const LARGEST = 50 * 1024 * 1024;
const LONGEST_WAIT = 20_000;

let clearing;
let lastImage = 0;

/** Sonucu simgenin üstünde gösterir; sorunun nedeni ipucunda yazar. */
export function onKept(problem) {
  clearTimeout(clearing);
  chrome.action.setBadgeBackgroundColor({ color: problem ? "#b3261e" : "#2a9d7f" });
  chrome.action.setBadgeTextColor({ color: "#ffffff" });
  chrome.action.setBadgeText({ text: problem ? "!" : "✓" });
  chrome.action.setTitle({ title: problem ?? "Kaydedildi" });
  clearing = setTimeout(
    () => {
      chrome.action.setBadgeText({ text: "" });
      chrome.action.setTitle({ title: SAVE_PAGE });
    },
    problem ? 8000 : 2000,
  );
}

export function bindSaving({ known, send, pageOf }) {
  function shortPage(tab) {
    const { url, title } = pageOf(tab);
    return url.length > LONGEST_URL ? null : { url, title: title.slice(0, LONGEST_TITLE) };
  }

  async function savePage(tab) {
    const page = shortPage(tab);
    if (!page) return onKept(LONG_URL);
    await known;
    if (!send({ type: "page", ...page })) onKept(CLOSED);
  }

  async function saveImage({ srcUrl, frameId }, tab) {
    // Sekme ve kaydırma değişmeden alınır; aslı gelirse kullanılmaz.
    const seen = cropFromScreen(srcUrl, frameId, tab);
    seen.catch(() => {});
    const page = shortPage(tab);
    if (!page) return onKept(LONG_URL);
    const id = ++lastImage;
    await known;
    if (!send({ type: "image", id, ...page })) return onKept(CLOSED);
    try {
      let image = await download(srcUrl).catch(async () => (await seen).image);
      // Çizimin (SVG) kendi boyu küçük olabilir; ekrana sığıyorsa oradaki hâli daha nettir.
      if (image.type.startsWith("image/svg")) {
        const screen = await seen.catch(() => null);
        if (screen?.isWhole) image = screen.image;
      }
      for (let start = 0; start < image.size; start += PART) {
        const end = start + PART;
        const data = await toBase64(image.slice(start, end));
        // Algodit o arada kapandı.
        if (!send({ type: "part", id, data, last: end >= image.size })) return onKept(CLOSED);
      }
    } catch (error) {
      console.error(error);
      send({ type: "lost", id, problem: NO_IMAGE });
    }
  }

  chrome.action.setTitle({ title: SAVE_PAGE });
  chrome.contextMenus.removeAll(() => {
    chrome.contextMenus.create({ id: "page", title: SAVE_PAGE, contexts: ["page"] });
    chrome.contextMenus.create({ id: "image", title: "Görseli Algodit'e ekle", contexts: ["image"] });
  });
  chrome.contextMenus.onClicked.addListener((info, tab) => {
    if (!tab) return;
    if (info.menuItemId === "image") saveImage(info, tab);
    else savePage(tab);
  });
  chrome.action.onClicked.addListener(savePage);
}

/** Görselin aslı. Site başka adreslere izin vermiyorsa hata verir. */
async function download(url) {
  const answer = await fetch(url, { signal: AbortSignal.timeout(LONGEST_WAIT) });
  const image = await answer.blob();
  const isImage = answer.ok && image.type.startsWith("image/");
  if (!isImage || image.size === 0 || image.size > LARGEST) throw new Error(NO_IMAGE);
  return image;
}

/** Görselin ekranda görünen kısmı. */
async function cropFromScreen(url, frameId, tab) {
  // Gömülü sayfadaki yer, sekmenin görüntüsündeki yere çevrilemez.
  if (frameId) throw new Error(NO_IMAGE);
  const [[{ result: part }], screen] = await Promise.all([
    chrome.scripting.executeScript({ target: { tabId: tab.id }, func: visiblePart, args: [url] }),
    chrome.tabs.captureVisibleTab(tab.windowId, { format: "png" }),
  ]);
  if (!part) throw new Error(NO_IMAGE);
  const whole = await createImageBitmap(await (await fetch(screen)).blob());
  const scale = whole.width / part.screen;
  const [x, y, width, height] = [part.x, part.y, part.width, part.height].map((side) => Math.round(side * scale));
  const canvas = new OffscreenCanvas(width, height);
  canvas.getContext("2d").drawImage(whole, x, y, width, height, 0, 0, width, height);
  return { image: await canvas.convertToBlob({ type: "image/png" }), isWhole: part.isWhole };
}

/** Sayfanın içinde çalışır: aynı görsel birkaç yerdeyse en çok görüneni. */
function visiblePart(url) {
  const parts = [...document.images]
    .filter((image) => image.currentSrc === url || image.src === url)
    .map((image) => {
      const box = image.getBoundingClientRect();
      const [x, y] = [Math.max(box.left, 0), Math.max(box.top, 0)];
      const width = Math.min(box.right, innerWidth) - x;
      const height = Math.min(box.bottom, innerHeight) - y;
      const isWhole = width > box.width - 1 && height > box.height - 1;
      return { x, y, width, height, isWhole, screen: innerWidth };
    })
    .filter(({ width, height }) => width >= 1 && height >= 1);
  parts.sort((a, b) => b.width * b.height - a.width * a.height);
  return parts[0] ?? null;
}

function toBase64(blob) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(reader.result.slice(reader.result.indexOf(",") + 1));
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(blob);
  });
}

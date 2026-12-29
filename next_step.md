# Sıradaki adım: Aşama 14 (Tarayıcı eklentisi ve site kilidi)

**Buradan başla:** Aşama 14'ün kodu, README'si ve denemeleri bitti; commit, gönderme ve paket Fatih'in iznini bekliyor ([Kapanış](#aşama-14-kapanış)).

**Durum (29 Aralık 2026):** Aşama 1-13 paketli ve GitHub'da (`7dc0486`). 1-12'nin paketini Fatih denedi ve onayladı, [13'ün paket denemesi bekliyor](#bekleyen-aşama-13-paket-denemesi). Depo herkese açık: `github.com/fcalisan/algodit`. Göndermeden önce sorulur. Önceki aşamaların kararları ve adımları: Aşama 7 `git show bc11890:next_step.md`, Aşama 8 `git show ada37a1:next_step.md`, Aşama 10 `git show b5b0f49:next_step.md`, Aşama 11 `git show d02ae0b:next_step.md`, Aşama 12 `git show 876233a:next_step.md`, Aşama 13 `git show 7dc0486:next_step.md`.

## Bekleyen: Aşama 13 paket denemesi

Fatih 29 Aralık'ta "sonra yapacağız" dedi. Paket hazır, `0010` gerçek veritabanına ilk açılışta uygulanır.

1. **Aktivite › Programlar**'da bir programı kilitle, bir iş başlat, Dock'tan o programa tıkla: gizlenmeli, soru gelmeli, yazdıkların kutuya gitmeli.
2. `Esc`: klavye önceki programa dönmeli.
3. Sebep ve `1dk` yaz: program öne gelmeli, 1 dakika sonra gizlenip yeniden sormalı.
4. Program tam ekranken ve kapalıyken Spotlight'tan açarak 1. adımı tekrarla.
5. 10 dakika başka programda çalıştıktan sonra bir daha dene.

Onaylayınca `a13_gercek2` deneme veritabanının silinmesi sorulur.

**Aşama 13'te plana ek olanlar:** odak sürerken listeden kilit kaldırılamaz, yalnızca eklenir. Finder ve Algodit kilitlenmez. Kilitli program kapatılıp yarım saniyede yeniden açılırsa arkada açılsa da soru gelir; zararsız, düzeltilmedi.

**Aşama 12'de plandan farklı ya da plana ek olanlar**
- Ortak bir `Overlay` görünümü yapılmadı. İş, fikir ve proje `ItemWindow`'dur (`screens/item/`), ana penceredeki kısa pencereler `Shell`'in `Overlay`'inde kaldı. Ortak olanlar: `SearchBox`, `window_frame::confirm_delete`, `screens/notes.rs`, `on_main_keys`.
- En küçük boyutlar: iş 760×500, fikir 560×420, proje 700×420.
- **Büyüt** ile kaplanmış boyut hatırlanmaz, yoksa sonraki her pencere ekranı kaplardı.
- Pencerenin yeri saf hesaptır (`platform/window.rs`, `place`), dört testi var. Sürücü pencerenin yerini söylemez; ekrandaki hâline Fatih bakar.
- Hızlı yakalamada `⌘7` artık arkadaki sekmeyi değiştirmiyor.
- Ana pencerede silinmesi sorulan iş kendi penceresinden silinirse soru kapanır; yoksa görünmeyen bir soru kısayolları tutardı.
- Başka pencere açıkken Dock simgesi kapalı ana pencereyi getirmez: macOS haberi yalnızca görünür pencere yokken verir. `⌘1` ve menü çubuğu simgesi getirir.
- **Ölçüm** (hızlandırılmamış derleme, arka plan sürücüsü): on pencere açıkken ve sayaç işlerken saniyede 0,10 sn işlemci, tek pencereyle boşta 0,14 sn; pencere sayısı fark yaratmıyor. 5 iş penceresini 40 kez yeniden boyutlandırmak pencere başına 8 ms'nin altında kaldı. Sürücü görünmeyen pencereleri çizmeyebilir, bu yüzden ekranda duran on pencerenin tam maliyeti ölçülmedi.
- `pencereler.png` üç gerçek pencere görüntüsünün düz zeminde birleştirilmiş hâlidir, ekran görüntüsü değildir.
- Sürücüde hedef pencere kapanınca `wait` hata verir ve beklemez; önce `target` ile başka pencere seçilir.

**Aşama 11'de plandan farklı ya da plana ek olanlar**
- Tur bitince öndeki programa hemen bakılmaz: sıradaki bakış (en çok 5 saniye) aralığı yazar (`Activity::save_soon`), karne yeniden okunur.
- Dakikalar birlikte yuvarlanır (`report::round_together`): hepsi aşağı yuvarlansaydı 25 dakikalık karne 23 görünürdü.
- **Sayılmayan** listenin dışında, en altta sabittir; program çoksa kaydırmanın altında kalıyordu.
- Karne en son başlayan oturuma bakar (`db::focus::last_report`): yeni tur başlayınca kendiliğinden boşalır.
- **Denenmedi:** tur sonunun gerçek takiple yazılması. Öndeki gerçek program deneme veritabanına kaydedilmesin diye atlandı, pakette bakılır.

**Aşama 10'da plandan farklı ya da plana ek olanlar**
- Günün hedefini `challenges::today` değil, `Snapshot::load` yazar (`db::farm::keep_goal`).
- Saat dilimi değişince bir oturum hedefi yazılmamış güne düşebilir; o gün şimdiki hedefle ölçülür.
- Görevler `2/3 görev tamam` diye yazılır: `3 görevden 2'si` her sayıda başka ek isterdi.
- **Başak artık önceden hesaplanıyor** (`pixel::EARS`): aynı renkli komşu pikseller birleşir, her başak tek katmanda çizilir. İlk hâlinde Tarla'da kaydırma takılıyordu. Görünüm piksel piksel aynı.
- Bir yıllık uydurma veriyle kaydırırken kare başına işlemci süresi: 900×600'de 13 ms, 1400×900'de 17 ms. 60 kare/saniye için sınır 16,7 ms.
- Arka plandaki pencerede geçen süre ölçülmez: macOS onu yavaşlatır, 133 ms gibi yanlış sayılar çıkar. İşlemci süresi ölçülür.
- Paket derlemesi sürücüyle ancak `--features driver,gpui-kit/driver-in-release` ile sürülür. Yalnızca `driver` verilirse program **normal pencere olarak ekrana açılır**.
- README görüntülerinden `bugun`, `tumu`, `arama`, `tarla` ve `karne` sekiz sekmelidir; ötekilerde Tarla sekmesi henüz yok.

**Aşama 9: Bütün işler**
- Fatih Aşama 8 paketinde `Rapor yaz her cuma` yazdı, işi bulamadı ve "geçmiş, bugün ve gelecek olarak tüm listeyi" istedi. Bu yüzden aşama yalnızca yaklaşan günler değil, bütün işlerdir.
- Bugün sekmesinde **Bugün | Tümü** düğmesi. Sıra `day::Place`'te: gecikmiş, bugün, ileri günler, günü yok, geçmiş. Program her açılışta Bugün ile başlar.
- Bütün işler yalnızca o liste açıkken okunur (`Change::ShowAll`), biten işlerin son 200'ü gelir (`PAST_DONE`).
- Hızlı ekleme günü adıyla anlar (`yarın`, `cuma`, `5 Ocak`); `5.1` orada gün değildir, `Sürüm 1.2` başlığı bozulmasın.
- Yeni migration yok.

**Aşama 8'de plandan farklı ya da plana ek olanlar**
- **Tekrar** bir yazı kutusudur, gün düğmeleri yoktur: **Gün** ve **Süre** kutuları gibi `her salı ve cuma` yazılır.
- Birden çok gün kısa yazılır (`her sal, cum`), uzunu kutuya ve Bugün'deki satıra sığmıyordu.
- **Tekrar yazarken kaydedilmez** (`Model::hold`): `her ayın 15'i` yazarken `her ayın 1` de geçerlidir ve karta yanlış gün veriyordu. Kutu bırakılınca, pencere kapanınca ya da çıkışta kaydedilir.
- `tasks.repeat_day` işin ait olduğu tekrarı tutar. İş erken başlatılınca günü bugüne çekilir; o sütun olmasa aynı cuma ikinci kez gelirdi.
- Nottaki işaretli yapılacaklar kopyada boşalır (`fresh_note`).
- Tekrar eden iş silinirken sorulur.
- Arka plan sürücüsünde kutudan `Tab` ile çıkmak kutuyu bırakmış sayılmaz; denemede `Enter` kullanılır.

## Aşamalar

Her aşama çalışan bir programla ve paketle biter. Sıradaki aşamanın ayrıntılı planı, ona gelince bu dosyaya yazılır.

| Aşama | Sonunda ne çalışır | Kimden |
|---|---|---|
| **8. Tekrar eden işler** | `Haftalık rapor 40dk her cuma` günü gelince Bugün'e kendisi düşer | Claude 1 |
| **9. Bütün işler** | Gecikmiş, bugün, gelecek ve geçmiş tek listede; `Rapor yaz 40dk yarın` günü anlar | Claude 2, Fatih |
| **10. Tarla** | Her gün bir başak, geçmiş günler kaybolmaz | Claude 3 |
| **11. Odak karnesi** | Tur bitince sürenin hangi programlarda geçtiği | Claude 4 |
| **12. Pencereler** | Açılan iş, fikir ve proje büyür, küçülür, birkaçı birlikte açık durur | Fatih |
| **13. Program kilidi** | Odak sürerken seçilen programlar kapalıdır; açmak için sebep ve süre yazılır | Fatih |
| **14. Tarayıcı eklentisi ve site kilidi** | Eklenti Algodit'e bağlanır, kara listedeki siteler odakta açılmaz | Fatih |
| **15. Sayfa ve görsel kaydetme** | Sayfa sonra bakmak için saklanır; görsele sağ tıklayınca işe ya da projeye eklenir | Fatih |
| **16. Hızlı notlar** | Her programdayken not; o programla ve projeyle ilişkili durur | Fatih |
| **17. İstatistikler** | Haftalık ve aylık odak, proje ve kategori dağılımı, tahmin ile gerçek süre | Fatih |
| **18. Odak sesleri** | Yağmur, kahverengi gürültü, lofi ve klasik; internetsiz çalar | Fatih |
| **19. Müzik bağlantıları** | YouTube, YouTube Music ve SoundCloud bağlantısı programın içinde çalar | Fatih |

**Sıra neden böyle**
- 8-11 Fatih'in seçtiği sıradadır ve başka bir aşamayı beklemez.
- **12, 13'ten önce:** 13, 15 ve 16 yeni pencereler getirir. Aşama 12'den önce aynı anda tek pencere açılabiliyordu; önce o değişmese aynı kod iki kez yazılırdı.
- **13, 14'ten önce:** program kilidi eklenti istemez. Sebep ve süre penceresi orada kurulur, 14 aynısını siteler için kullanır.
- **14, 15'ten önce:** ikisi aynı eklentiyi ve aynı bağlantıyı kullanır, bağlantı bir kez kurulur.
- **17 sonlarda:** Tarla, karne ve kilit sebepleri ona veri biriktirir. Algodit 28 Aralık'ta başladı, erken yapılırsa boş görünür.
- **19 en sonda:** `gpui-kit`'in yükseltilmesini ister ve çalışacağı kesin değildir.

## Fatih ne istemişti (29 Aralık)

| İstek | Aşama |
|---|---|
| Çalışırken kara listedeki programlar açılmasın | 13 |
| Çalışırken kara listedeki web adresleri açılmasın | 14 |
| Girmek için sebep ve süre yazılsın; süre yazılmazsa izin iş bitene kadar sürsün; sonraki iş başlayınca kendiliğinden yeniden kilitlensin | 13, 14 |
| Tarayıcı eklentisi (Firefox, Chrome vb.) | 14 |
| Eklentide "ilgili sayfayı kaydet" | 15 |
| Eklentide görsele sağ tıklayıp projeye, plana ya da işe ekle | 15 |
| Lofi, klasik ya da odağa yardımcı sesler; kodla üretilen ya da gömülü | 18 |
| YouTube Music, YouTube, SoundCloud bağlantısı ekleyip içeride çalmak | 19 |
| İstatistikler | 17 |
| Açılan pencereler büyüyüp küçülsün; sekme gibi ya da birden çok pencere | 12 |
| Hızlı not; o anki programla ya da projeyle ilişkili | 16 |

## Aşama 14: 3 karar

| Soru | Karar | Artısı | Eksisi |
|---|---|---|---|
| Sebep nerede sorulsun? | Kilitli sayfanın içinde | Yazı yanlış pencereye gidemez; arkada açılan sekme önüne pencere çıkarmaz | Algodit'in görünüşü eklentide bir daha çizilir |
| `youtube.com` kilitliyken `music.youtube.com`? | Açık: yalnızca yazılan ad kilitlenir | Müzik çalarken kilide takılmaz | Kapatılacak her alt ad ayrıca yazılır |
| Firefox? | Chrome ailesi bitince, ayrı iş | Aşama kısa kalır | O zamana kadar Firefox'ta site kilidi yok |

İkinci sorunun önerisi alt adların da kilitlenmesiydi, Fatih öbürünü seçti. `www.` ayrı ad sayılmaz: `youtube.com` yazınca `www.youtube.com` da kilitlidir, yoksa kilit işe yaramazdı.

**Sorulmadan böyle yapılacaklar**
- Kurallar Aşama 13 ile aynı: kilit turda ve duraklatınca sürer, molada açıktır; süre boşsa izin iş bitene kadardır; sonraki iş kilitli başlar; odak sürerken listeden site çıkarılamaz.
- Liste **Aktivite**'de, **Programlar**'ın yanındaki **Siteler** düğmesindedir. Site elle yazılır, adres yapıştırılırsa yalnızca site adı alınır. Başta boştur.
- **Başla**'ya basınca açık duran kilitli sekmeler de kilit sayfasına döner, izin çıkınca eski adresine gider. Yarım doldurulmuş form kaybolabilir; README söyler.
- Tarayıcılar: Chrome, Brave, Arc, Dia, Opera Air. Safari kapsam dışıdır. Eklentisiz tarayıcı Program kilidiyle bütünüyle kilitlenebilir.
- Eklenti mağazaya konmaz: Algodit klasöre yazar, Fatih her tarayıcıda bir kez **Paketlenmemiş öğe yükle** der. Geliştirici kipi açık kalmalıdır.
- Algodit'e yalnızca sorulan sitenin adı gider, adres gitmez. Eklenti internete bağlanmaz.

## Aşama 14 için ölçülenler

Chrome for Testing 156'da, görünmez pencereyle, geçici profil ve yerel sitelerle. Fatih'in tarayıcılarına dokunulmadı.

- **Bağlantı çalışıyor** (`native messaging`): tarayıcı açıldıktan 0,7-1,9 saniye sonra kuruldu. 35 saniye sessizlikten sonra da açıktı ve 21 ms'de yanıt verdi. Algodit kapanıp açılınca 1,7 saniyede yeniden kuruldu.
- **Kilit 22 ms'de geldi:** açık ve yeni sekmeler kilit sayfasına döndü. Kendini internetsiz de açabilen site (`service worker`) ve geri tuşu kilidi aşamadı. Kilitliyken siteye yalnızca simge isteği (`favicon.ico`) gitti.
- **Site izni istemeden oluyor:** `nativeMessaging`, `declarativeNetRequest` ve `tabs` yetti; "bütün sitelerdeki verileri oku" izni gerekmiyor.
- **Eklenti kendini yenileyebiliyor** (151 ms), ama yalnızca geliştirici kipi açıkken. Kip kapalıyken yenilenen eklenti geri gelmedi.
- Eklentinin kimliği `manifest.json`'daki açık anahtarla sabitlenir; tarayıcı köprüyü yalnızca o kimlik için çalıştırır.
- Arc ve Dia'nın köprü tarifini hangi klasörde aradığı belgelerinde yazmıyor.

## Aşama 14: nasıl çalışıyor

- `extension/` programa gömülüdür. **Kur** onu `~/Library/Application Support/Algodit/eklenti/` içine, köprüyü `Algodit/kopru` olarak, tarifi her tarayıcının `NativeMessagingHosts` klasörüne yazar. Algodit her açılışta kurulu eklentiyi ve köprüyü yeniler.
- **Köprü Algodit'in kopyasıdır** (`platform/extension/bridge.rs`): tarayıcı onu `chrome-extension://…` ile çalıştırır, o da `Algodit/tarayici.sock` üzerinden açık olan Algodit'e bağlanır. Algodit kapalıyken saniyede bir yeniden dener ve bütün siteleri açık bildirir.
- `model/sites.rs` kapalı siteleri ve temayı tarayıcılara gönderir, yalnızca değişince. İzinler `core/lock.rs` içinde programlarla ortaktır.
- `0011_siteler.sql`: `sites` tablosu; `unlocks` ya programa ya siteye bağlıdır.

**Denemelerin bulduğu ve düzeltilenler**
- **Köprü `Desktop` altından çalışamıyor:** köprü daha dosyası açılırken 90 saniye bekledi; macOS'un tarayıcıya klasör izni sorması böyle görünür. Paket de `Desktop` altında olduğu için köprü `Application Support` içine kopyalanıyor.
- `DATABASE_URL` ile ilk açılışta `Algodit` klasörü olmadığı için soket açılmıyordu.
- Kilit sayfaları birbirinin mesajını alıyordu; eklenti yenilenince kilitli sekmeler kapanıyordu.
- Türkçe harfli site (`müzik.com`) tarayıcıda `xn--…` olduğu için izin alamıyordu.

**Görünmez Chrome for Testing 156 ve gerçek köprüyle denendi:** iş başlayınca kilit 23 ms; yalnızca ad ve `www.`; sebepsiz ve yanlış süre; 1 dakikalık izin duraklatılmışken 60,9 saniyede doldu; süresiz izin; sonraki iş kilitli; "bitti mi?" sorusunda açık; Algodit çökünce 54 ms'de açıldı, yeniden açılınca kilitlendi; eklenti yenilenmesi; gizli pencere; siteyi listeden çıkarıp yeniden eklemek; **Sekmeyi kapat**; üç tema. `0011` gerçek verinin kopyasında denendi, 22 tablonun satırları aynı kaldı.

**Denenmedi:** gerçek Chrome, Brave, Arc, Dia ve Opera Air; Finder'dan sürükleyerek kurma; tarayıcının kapanan sekmeleri kendisinin geri yüklemesi; saatlerce açık kalan bağlantı; `Desktop` altındaki paketin kendini `Algodit/kopru` olarak kopyalaması (imzalı kopyanın çalıştığı ayrıca denendi).

## Aşama 14: Kapanış

1. Fatih'e sorulur: commit ve GitHub'a gönderme, [paketleme](#paketleme-her-yeni-pakette), `a14_*` deneme veritabanlarının silinmesi (`a14_gercek` gerçek verinin kopyasıdır).
   Paketlerken gerçek veritabanı hâlâ 9'daysa `0010` ve `0011` taze yedeğin kopyasında birlikte denenir.
2. **Fatih'in denemesi**, önce Chrome'da: **Ayarlar › Tarayıcı eklentisi › Kur**, açılan klasörü `chrome://extensions` sayfasına sürükle. Ayarlar'da **Bağlı: Google Chrome** yazmalı. macOS Masaüstü izni sorarsa Algodit için izin ver.
3. **Aktivite › Siteler**'e bir site yaz, bir iş başlat: açık sekme kilit sayfasına dönmeli. Sebep ve `1dk` yazınca açılmalı, 1 dakika sonra yeniden kilitlenmeli.
4. Aynısı Brave, Arc, Dia ve Opera Air'de. **Bağlı** yazmayan tarayıcı köprüyü başka klasörde arıyordur: `platform/extension/setup.rs` içindeki `BROWSERS`.
5. Odak sürerken kilit sayfası açıkken tarayıcıyı kapatıp aç: kilit sayfası yine sebep sormalı, boş kalmamalı.
6. Aşama 13'ün [bekleyen paket denemesi](#bekleyen-aşama-13-paket-denemesi) de bu pakette yapılabilir.

## Aşama 14'te yapılmayacaklar

- Safari, mağazaya yükleme, sitenin tek bölümünü kilitlemek (`youtube.com/shorts`), yalnızca izin verilen sitelerin açıldığı liste, sayfa ve görsel kaydetme (Aşama 15).

---

## Sonraki aşamalar: bilinenler ve sorulacaklar

Sorular o aşamaya gelince sorulur, şimdi yanıt gerekmez.

**15. Sayfa ve görsel kaydetme.** Algodit'te "plan" diye bir şey yok ve projenin notu yok. Sorulacak: "plan" ne demek? Öneri: iş ve fikir seçilir, proje seçilirse o projeye bağlı yeni bir fikir oluşur ve görsel onun notuna girer.

**16. Hızlı notlar.** `⌃⌥F` penceresi örnek alınır. Editörde proje adı pencere başlığından okunabiliyor (`editor_title.rs`). README "seçmediğin programların adı hiçbir yere yazılmaz" diyor; not alınca öndeki programın adı saklanacağı için bu cümle değişir. Sorulacak: notlar Fikirler'in içinde mi dursun, ayrı sekmede mi?

**17. İstatistikler.** İçeriği Fatih yazmadı, tablodaki liste Claude'un önerisi. Aşamaya gelince sorulur. Tarla ile aynı sekmede durması önerilir.

**18. Odak sesleri.** Yağmur, gürültü ve lofi kodla üretilir: lisans gerekmez, program büyümez. Klasik için lisansı doğrulanan kayıt Open Goldberg Variations (Bach, CC0). Başka kayıt eklenirse her birinin lisansına ayrıca bakılır.

**19. Müzik bağlantıları.**
- `gpui-webview` 1.2.0, `gpui-kit` 1.2.0 ister; program `=1.1.0`'a sabitli. Yükseltmeden sonra üç temanın görüntüleri karşılaştırılır.
- **İlk iş çalma denemesi:** YouTube, nereden açıldığını bildirmeyen oynatıcıya hata 153 veriyor. Mac'in tarayıcı bileşeninde çözümü denenmedi. Çalışmazsa bağlantı tarayıcıda açılır. Süre bu denemeden sonra yazılır.
- Oynatıcı üstüne gelen her şeyi örter, bu yüzden kendi penceresinde durur (Aşama 12).
- Bazı videolar dışarıda çalınmaya kapalıdır, reklam çıkabilir. Bu aşama internete bağlanır; README'deki "veriler bilgisayarından çıkmaz" sözüne bu ayrıntı eklenir.

## Paketleme (her yeni pakette)

1. `pgrep -fl Algodit.app` boş olmalı. Doluysa Fatih kapatır.
2. Gerçek veritabanı yedeklenir: `~/Library/Application Support/Algodit/yedek-<tarih>-<aşama>-oncesi.dump`. Araçlar: `/Users/Shared/DBngin/postgresql/19.0_arm/bin/`. Resimler yedeğe girmez, `resimler` klasörü ayrıca kopyalanır. Yeni migration varsa önce [Kurallar](#kurallar)'daki deneme yapılır.
3. `cd crates/app && cargo packager --release`. Paketleyici programı sürücüsüz yeniden derler. Fatih'in ayarı Claude'un `dist` klasörünü okumasını engeller: Claude `target/release/algodit`'e bakar, imzayı Fatih `codesign --verify --deep --strict dist/Algodit.app` ile doğrular.
4. Fatih açar, Erişilebilirlik ve Otomasyon izinlerini gerekirse yeniler.
5. Değişen ekranlara bakar. Görünüşte son söz Fatih'in.

## Kurallar

- **Gerçek veritabanı:** yeni migration varsa yedeğin kopyasında programın kendisiyle denenir, tablo özetleri karşılaştırılır, Fatih'e haber verilir. Program o sırada kendi Aktivite kaydını yazar: `activity_spans`'ta deneme saatinde başlayan yeni satır beklenir, eski satırlar aynı kalmalıdır.
- **Deneme** yalnızca geçici veritabanı ve geçici `HOME` ile yapılır. Fatih'in gerçek pencere başlıkları ve adresleri ekrana ya da dosyaya yazdırılmaz.
- Sürücüde `⌘C`, `⌘X`, `⌘V`, **Kopyala** düğmesi ve `foreground on` kullanılmaz: Fatih'in panosuna ve ekranına dokunur.
- **Yayımlanan migration değiştirilmez** (0001-0009). Hepsi gerçek veridedir; 0010 ve 0011 ilk açılışta uygulanır; 0010 GitHub'dadır, o da değişmez. `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- **Tarayıcı denemesi** Playwright'ın Chromium'uyla, görünmez, geçici `HOME` ve profille, `--use-mock-keychain` ile yapılır. Tarayıcının çalıştırdığı dosya `Desktop` altında olmaz, yoksa Fatih'in ekranına izin sorusu çıkar.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

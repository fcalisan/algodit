# Sıradaki adım: kullanırken çıkan iyileştirmeler

**Buradan başla:** işler README'nin [Yol haritası](README.md#yol-haritası) bölümünde, "İyileştirmeler, kullanırken çıkanlar" altında kart olarak durur. Biten kart `[x]` olur. Sıra (Fatih onayladı, 2 Ocak 2027):

1. Kasayı sıfırlama: yazıldı, denendi. Pakette bir kez daha bakılır; önce yedek.
2. Pencereye uyan yazı: yazıldı, denendi.
3. Mola bitiş sesi: yazıldı. Sürücü sessizdir, sesi Fatih pakette dinler.
4. Resim kopyalama: yazıldı. Başka programa yapıştırma pakette denenir.
5. Alt işi hızlı düzenleme: yazıldı, denendi. Boş bırakılan adın uyarısı görülmedi.
6. Sağ tık menüsü: yazıldı, üç temada denendi.
7. Dışa aktarma: yazıldı, denendi. Kaydetme penceresi ve Finder sürücüde açılmaz, pakette bakılır.
8. Tablolar: yazıldı, üç temada, dar pencerede, kasada ve PDF'te denendi. Gerçek notların hiçbirinin okunuşu değişmiyor (2 Ocak'ta sayıldı). Kopyalanan Markdown tablosunu yapıştırmayı Fatih pakette dener: sürücü panoya dokunmaz.
9. Şema çizimi: yazıldı, üç temada denendi. Fatih'in seçimi (2 Ocak 2027): kendi çizim ekranımız **ve** yazıdan şema birlikte, yazımı anlatan rehberle; Excalidraw gömülmez. Retina ekranda keskinliğine ve şemayı başka programa kopyalamaya pakette bakılır.

**Dokuz kart 2 Ocak 2027'de commit edildi (`9acd42f`-`02e9c51`) ve paketlendi, Fatih pakette onayladı; GitHub'da.** Sıradaki iş, kullanırken çıkacak yeni maddelerdir. Yedek: `yedek-2027-01-02-iyilestirmeler-oncesi.dump` ve `…-resimler`. Deneme veritabanları silindi, `algodit_test` duruyor. `0013` gerçek verinin kopyasında programın kendisiyle denendi: eski tablolar aynı, yalnızca göç kaydı ve programın yazdığı 1 Aktivite satırı eklendi.

**Denemeler ve paket en sonda** (Fatih'in kararı, 2 Ocak 2027): kartlar arada sorulmadan sırayla yazılır; commit, paket ve Fatih'in denemeleri liste bitince yapılır.

**İyileştirmeler için ölçülenler** (2 Ocak 2027, koda bakılarak)
- **Yazı:** `crates/editor/src/render.rs`, `build_list`: madde yazısının kutusu `flex_1` ama `min_w(0)` değil. Muhtemel neden budur, henüz denenmedi.
- **Ses:** GPUI'nin bildiriminde ses alanı yoktur, bildirim sessiz gider. Sesi program çalmalı (`platform/sound.rs`).
- **Resim:** `view/actions.rs`, `copy_selection` seçili resimde panoya Markdown yazısı koyar. Panoya resim de konabilir (`ClipboardItem::new_image`).
- **Alt iş:** alt iş de `tasks` satırıdır, `Edit::SetTitle` onda da çalışır. Eksik olan yalnızca ekrandaki kutudur.
- **Tablo:** hücre ayrı bir yazı bloğudur (`Kind::TableCell`), kuralları `document/edit/tables.rs`'de. `no_change_breaks_a_table` her düzenlemeyi her hücrede dener: tablo dikdörtgen kalır, yazıldığı gibi geri okunur. Eski bir hata da düzeldi: paragraf sonundaki `⇧Enter` yeniden açılınca `\` görünüyordu.
- **Şema:** kurallar `crates/core/src/drawing/`'de, kayıt `drawings` tablosunda (`0013_semalar.sql`, numarayı program verir). Okunamayan kayıt yazılmaz. Rastgele 2000 şemada 12.520 oktan hiçbiri kutunun üstünden geçmedi. Tuval tıklaması `prevent_default` ister, yoksa odak açılan yazı kutusundan geri alınır. Nottaki resim en çok 16 milyon pikseldir (`components/sketch.rs`). Çizilirken şema yeniden değişirse eski resim önbellekten çıkarılır (`Awaited`); yoksa dev şemada her değişiklik 50 MB tutuyordu.
- **Sürücü:** tıklamada gerçek klavyedeki `⇧` de sayılır, seçim yapar. Komuta `mods=none` yazılır.
- **PDF:** sayfayı `WKWebView` basar (`platform/pdf.rs`). `runOperation` takılır, pencereye bağlı yazdırma çalışır. Sistem yazı tipi Türkçe bilgisayarda "i" harfini PDF'e yanlış yazar, bu yüzden Helvetica Neue kullanılır.

**Durum (2 Ocak 2027):** Aşama 1-19 paketli ve GitHub'da (`f135266`). Fatih denemelerin bittiğini söyledi. Depo herkese açık: `github.com/fcalisan/algodit`. Göndermeden önce sorulur. Önceki aşamaların kararları ve adımları: Aşama 7 `git show bc11890:next_step.md`, Aşama 8 `git show ada37a1:next_step.md`, Aşama 10 `git show b5b0f49:next_step.md`, Aşama 11 `git show d02ae0b:next_step.md`, Aşama 12 `git show 876233a:next_step.md`, Aşama 13 `git show 7dc0486:next_step.md`.

## Biten aşamalardan notlar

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
- **18 ve 19, 17'den önce** (Fatih, 30 Aralık): istatistik için veri birikiyor.
- **17 sonlarda:** Tarla, karne ve kilit sebepleri ona veri biriktirir. Algodit 28 Aralık'ta başladı, erken yapılırsa boş görünür.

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

## Aşama 17: plan

**Fatih'in kararı (30 Aralık):** "Odak ve tahmin". Ayrı sekme yok, **Tarla** sekmesinde `Tarla | İstatistik` düğmesi.

**Durum (30 Aralık):** yazıldı, commit edildi ve paketlendi; README ve görüntüleri güncellendi. Migration yok. Yedek: `yedek-2026-12-30-asama17-oncesi.dump` ve `…-resimler`. Testler (10+104+29), clippy ve fmt temiz. Sürücüde 45 günlük deneme kaydıyla üç temada bakıldı; hafta, ay, fark ve tahmin toplamları SQL ile ayrıca hesaplandı, aynı çıktı.

**Kurallar**
- Kayıtlar Tarla ile birlikte bir kez okunur (`db/stats.rs`); hafta ve ay `core/stats.rs` içinde hesaplanır, geçişte sorgu yoktur.
- Gün ve süre Tarla ile aynı kurala uyar: biten turlar, başladıkları günde. Dakikalar önce günde yuvarlanır, bu yüzden günlerin, projelerin ve toplamın dakikaları birbirini tutar.
- Süren aralık öncekinin aynı günleriyle karşılaştırılır. Kayıt önceki aralığın ilk gününden sonra başladıysa fark yazmaz. Fatih'te ilk fark 4 Ocak haftasında görünür.
- Tahmin `first_estimate_secs`'tir: ek süre katılmaz, elle değiştirilen süre onun yerine geçer.
- Günlük hedef çubuklarda gösterilmez: hedef puandır, bir dakikanın puanı ayardan değişir.

**Paket denemesi (Fatih)**
1. **Tarla › İstatistik**: bu haftanın çubukları ve biten işlerin görünmeli.
2. **Ay**'a bas, bir çubuğun üstüne gel: gün ve süre yazmalı.
3. `←`: önceki aya ya da haftaya gitmeli; kaydın başladığı yerde durmalı.

## Aşama 19: plan

Fatih'in istediği: "YouTube Music, YouTube, SoundCloud bağlantısı ekleyip içeride çalmak".

**Deneme (30 Aralık): çalışıyor.** Geçici programla, ekran dışında ve susturulmuş olarak denendi. Anahtar ve hesap gerekmedi.

| Ne denendi | Sonuç |
|---|---|
| YouTube, kimlik vermeden | Hata 153, beklendiği gibi |
| YouTube videosu ve YouTube Music parçası, kimlikle | Çaldı, durdu, kaldığı yerden sürdü |
| YouTube listesi, karışık liste (`RD…`), canlı yayın | Çaldı |
| SoundCloud parçası ve albümü, düz adresle | Çaldı, durdu, sürdü |
| Olmayan ya da kaldırılmış YouTube videosu | Hata 150; dışarıda çalınması yasak olanla aynı kod, ayırt edilemez |
| Olmayan SoundCloud parçası | `ERROR` olayı geldi |
| Oynatıcıyı GPUI penceresine koymak | Yerleşti, pencereyle büyüdü; başlık çubuğu tıklamayı, klavye odağı geri aldı |
| Oynatıcının içindeki bağlantıya tıklamak | Yakalandı, sayfa değişmedi |

Denenmedi: YouTube Music albümü (`OLAK5uy_…`), `on.soundcloud.com` kısa adresi, sesli başlangıç, reklam.

**Bulunanlar**
- Kimlik, sayfanın `baseURL`'idir: `https://com.algoriel.algodit`. YouTube, paket kimliğini bu biçimde ister (Required Minimum Functionality).
- `gpui-kit` yükseltilmez, `gpui-webview` kullanılmaz: `WKWebView`, `objc2-web-kit` 0.3.2 ile pencerenin görünümüne eklenir. `objc2-core-foundation` özelliği açılmadan `initWithFrame` görünmez.
- Pakete ek yetki gerekmez, program sandbox'ta değildir.
- **YouTube kuralları** (Developer Policies, 30 Aralık'ta sayfadan okundu): kullanıcının baktığı ekranda görünmeyen oynatıcıyla çalmak, sesi görüntüden ayırmak ve reklamı engellemek yasaktır. Oynatıcı en az 200×200'dür, önerilen 480×270; üstüne hiçbir şey çizilmez; kendiliğinden başlaması için yarısından fazlası görünmelidir.

**Sorulmadan böyle yapılacaklar**
- Bağlantı, **Ses** listesinin başına, **Kapalı**'nın altına eklenir; sonda dursa her seferinde kaydırmak gerekirdi. Aynı anda biri çalar, düzey aynı kaydırıcıdandır.
- Bağlantılar ayarlarda durur (`settings`, adı ve adresi). Migration yok.
- Oynatıcı kendi penceresindedir. Pencere kapanınca ya da küçültülünce müzik durur.
- Oynatıcının içinden açılan her bağlantı varsayılan tarayıcıya gider; site kilidi orada geçerlidir. Eklenen bağlantı, `youtube.com` kilitli olsa da çalar: onu Fatih kendisi eklemiştir.
- Çalınamayan bağlantıda tek ileti ve **Tarayıcıda aç** düğmesi. Canlı yayında süre gösterilmez.
- Çerez saklanmaz (`nonPersistentDataStore`). YouTube reklam gösterebilir.
- Sayfaya yalnızca `[A-Za-z0-9_-]` kimlikler ve yüzde kodlu SoundCloud adresi yazılır; adresler `core`'da ayrılır ve testi yazılır.
- README'deki "veriler bilgisayarından çıkmaz" sözü aynı işte düzeltilir.

**Fatih'in kararı (30 Aralık):** oynatıcı sayacı izler. Odak başlayınca açılır ve çalar, duraklatmada ve molada durur.

**Durum (30 Aralık):** 1-6. adımlar bitti, commit edildi ve paketlendi; paket denemesi Fatih'te, sonra GitHub'a gönderilir. Yedek: `yedek-2026-12-30-asama19-oncesi.dump` ve `…-resimler`. Programın kendi oynatıcı koduyla, susturularak denendi: 1,5-2,5 saniyede başlıyor, duruyor, sürüyor, bitince başa dönüyor ya da sonraki parçaya geçiyor, hata bildiriyor. Sayaçla ilişkisi ve üç tema sürücüde denendi. Testler (10+99+29), clippy ve fmt temiz. Migration yok.

**Paket denemesi (Fatih)**
1. **Odak › Bağlantılar**: bir YouTube Music adresi yapıştır, **Ekle**. Oynatıcı sağ altta açılmalı, 6 saniye çalıp durmalı, adı listeye yazılmalı.
2. Bir iş başlat: müzik başlamalı. **Duraklat**, **Devam et**: durup sürmeli. Düzey kaydırıcısı oynatıcıyı da kısmalı.
3. Oynatıcıyı küçült: müzik durmalı. Dock'tan geri getir: sürmeli.
4. Oynatıcıya tıkla, sonra `⌘W`: yalnızca oynatıcı kapanmalı, müzik susmalı.
5. Oynatıcının üstünü editörle ört, sonra tam ekran bir programda çalış: müzik sürmeli.
6. `youtube.com` kilitliyken odakta yeni bir YouTube adresi ekle: eklenmemeli, eski bağlantı çalmalı.
7. Bir SoundCloud bağlantısı ve YouTube Music'ten bir **albüm** ekle. Albüm adresi hiç denenemedi.

**Plandan farklı ya da plana ek olanlar**
- Bağlantılar `sound` ayarının içindedir (`links`), seçim adresin kendisidir. Böylece eski ayar kopyası onları ezemez.
- Sayfa yüklenmeden söylenen **çal** kaybolur. Sayfa `loaded` der, program son isteneni yeniden söyler (`Page::catch_up`).
- Kullanıcı oynatıcıyı elle durdurursa program onu yeniden başlatmaz; yalnızca evre değişince ya da küçültülen pencere geri gelince konuşur.
- Ölçüldü: üstü örtülen oynatıcı YouTube'da da SoundCloud'da da kendiliğinden çalmayı sürdürür. Küçültmeyi sayfa her zaman bilmez, bu yüzden macOS'un pencere bildirimi dinlenir.
- Fatih'in kararı: kilit sürerken kilitli sitenin yeni bağlantısı eklenmez, yoksa o site oynatıcıda izlenirdi. Önceden eklenen çalar.
- Listede ok tuşuyla geçilen bağlantılar açılmaz; seçim çeyrek saniye durulunca açılır.
- Boştayken düzeyi değiştirmek oynatıcı penceresi açmaz.

**Adımlar**
1. `core/link.rs`: adresten kaynak ve kimlik. Testler: üç sitenin adres biçimleri, liste, yabancı site, bozuk kimlik.
2. `platform/player.rs`: `WKWebView`, sayfa, iletiler, bağlantı yakalama. Sürücüde sayfa hiç yüklenmez, ses çıkmaz.
3. Oynatıcı penceresi ve `platform/window.rs`'te açılması; odağı çalmadan.
4. `model/sound.rs`: seçim ses ya da bağlantı olur, evre ikisini de yönetir.
5. Ses listesine ekleme ve silme.
6. README, deneme, paket. Sürücünün görüntüsünde oynatıcı görünmez; gerçek ses ve görüntüyü Fatih pakette dener.

## Aşama 18: plan

Fatih'in istediği: "Lofi, klasik ya da odağa yardımcı sesler; kodla üretilen ya da gömülü".

**Sorulmadan böyle yapılacaklar**
- Sesler: **Yağmur**, **Kahverengi gürültü**, **Lofi**, **Klasik** (Fatih 30 Aralık'ta dinledi, "gayet iyi") ve **Kapalı**. Aynı anda biri çalar.
- Fatih çeşit istedi, altı ses eklendi: **Deniz dalgaları**, **Dere**, **Şömine**, **Yaz gecesi**, **Ağır lofi**, **Ambient**. Hepsi kodla üretilir. Fatih aynı gün dinledi: "gayet güzel".
- Fatih sonra daha karanlık, kilise havasında sesler ve frekansa göre üretim istedi, dört parça eklendi: **Katedral** (sakinlik), **Manastır** (açık zihin), **Derin org** (odak), **Yükseliş** (motivasyon). [Hangi frekans neden seçildi](#aşama-18-frekanslar) aşağıda. Fatih dinledi: "hepsi kalabilir, güzel". Derin org'un iki hâli de listede: **Derin org** (0,35) ve **Derin org (titreşimli)** (0,7). Toplam 15 ses.
- Odak sekmesinde sayacın altında bir satır: ses listesi ve ses düzeyi. Seçim hatırlanır.
- Ses yalnızca odak süresi işlerken çalar. Duraklatınca, "bitti mi?" sorusunda ve molada kısılarak susar; devam edince kaldığı yerden gelir.
- Sayaç dururken ses seçilir ya da düzeyi değiştirilirse birkaç saniye örnek çalar.
- Yağmur, gürültü ve lofi kodla üretilir, ek yeri duyulmadan döner. İnternet yok.
- **Klasik:** Open Goldberg Variations (Bach, Kimiko Ishizaka), CC0. 30 Aralık'ta `archive.org/details/OpenGoldbergVariations` kaydının lisans alanından doğrulandı. 80 dakikanın sakin yarım saati gömülür: Aria, 13, 15, 21, 25 ve Aria da capo. 14,3 MB; program 35 MB'den yaklaşık 50 MB'ye çıkar ve dosya herkese açık deponun geçmişinde kalıcı olur.
- Migration yok: seçim ayarlarda durur.

**Durum (30 Aralık):** 1-6. adımlar bitti, commit edildi, paketlendi ve GitHub'da. Migration yok. Yedek: `yedek-2026-12-30-asama18-oncesi.dump` ve `…-resimler`. Testler (10+94+29), clippy ve fmt temiz. Sürücüde üç temada sessizce denendi; gerçek ses hiç çalınmadı, onu Fatih pakette dener.

**Paket denemesi (Fatih)**
1. **Odak**'ta sayaç dururken **Yağmur**'u seç: birkaç saniye içinde ses gelmeli, 6 saniye sonra kısılıp susmalı.
2. Bir iş başlat, **Katedral**'i seç, 4 dakika dinle: başa dönerken (3. dakika) atlama duyulmamalı.
3. **Duraklat**, sonra **Devam et**: kısılıp susmalı, kaldığı yerden gelmeli.
4. Çalarken düzeyi değiştir, kulaklığı tak ya da çıkar: ses sürmeli.
5. Pencereyi `⌘W` ile kapat: ses menü çubuğunda sürmeli. `⌘Q`: susmalı.
6. Çalarken kapağı kapatıp aç: ses kendiliğinden sürmeli. Sürmezse **Duraklat**, **Devam et** ile geri gelir; bunu yapmak gerektiyse kodda düzeltilir.

**Plandan farklı ya da plana ek olanlar**
- Seçim `settings` tablosunda `sound` satırıdır: `{"id": "rain", "volume": 70}`. Tanınmayan ad "Kapalı" sayılır.
- Seçim açılışta bir kez okunur, sonra `Music::choice`'ta durur. Her ayar kaydı `Model::store_settings`'ten geçer ve şimdiki sesi yazar; eski kopya onu ezemez.
- Düzeyin karesi alınır (`sound::gain`), %70 yaklaşık -6 dB'dir.
- Listede ok tuşuyla hızla gezerken 0,25 saniye beklenir: aradaki sesler üretilmez ve çalmaz.
- Ne çaldığı durum çubuğunda yazar: "Yağmur hazırlanıyor", "Yağmur çalıyor".
- "İş bitti mi?" sorusunda ses satırı görünmez.

- Onaylanan sesler değiştirilmez. Program, Fatih'in dinlediği dosyaları bayt bayt aynı üretir; titreşimli orgun yalnızca düzeyi 0,3 dB açıldı.
- **Gözden geçirmeden çıkan kurallar (3-6. adımlar):**
  - Claude bilgisayarda hiç ses çalmaz. `is_driven()` denetimi `platform/sound.rs`'in içinde durur, örnek çalma da ona takılır.
  - Ses tek yerden bağlanır: `Model::update_ticker` (`update_lock`'un yanı). Moladaki, geri gelen oturumdaki ve çıkıştaki yolların oradan geçtiği doğrulanır. Oynatıcı `Model`'de durur, pencere kapanınca susmaz.
  - `SettingsState::read` ve `shown` eski kopyadan kaydedip ses seçimini ezmemeli (`windows` nasıl korunuyorsa). Düzey kaydırıcısı durunca kaydedilir, her adımda değil.
  - `screens/focus.rs` içindeki `CHROME_HEIGHT` (370) yeni satır kadar büyür. Satır boş Odak ekranında da olur. 900×600'de üç temada, karneyle birlikte görüntü alınır.
  - `AVAudioPlayer`: `initWithData`, `numberOfLoops = -1`, `setVolume:fadeDuration:`. `objc2-avf-audio` 0.3.2'de olduğu kaynağından doğrulanır.
- Bütün sesler -23 LUFS'tur (`ffmpeg`, `ebur128`).
- **Klasik dosyası nasıl hazırlandı:** archive.org'daki FLAC'ler (1, 14, 16, 22, 26 ve 31. parçalar), aralarında 2 saniye sessizlik, `volume=2.5dB`, `afconvert -f m4af -d aach -b 64000 -q 127`. Sonuç 30 dakika, 14,3 MB.

**Adımlar**
1. `core/sound.rs`: seslerin üretimi, saf hesap. Testler: ek yerinde sıçrama yok, tepe sınırı aşılmıyor, ses düzeyleri birbirine yakın, evreye göre çalma kuralı.
2. **Fatih dinler.** Claude ses duyamaz, yalnızca ölçer. Hepsi tamam.
3. `platform/sound.rs`: macOS'un `AVAudioPlayer`'ı (`objc2-avf-audio`), kısılma ve döngü onda hazır. Üretim arka planda yapılır.
4. `model/sound.rs` evreyi izler, `screens/focus.rs` satırı çizer.
5. README: Odak sesleri, Lisans, yol haritası.
6. Deneme: sürücüde **hiç ses çalınmaz**, ekranda yalnızca durumu yazar. Gerçek ses pakette denenir.

## Aşama 18: geç gelen ses

**Sorun (Fatih, 30 Aralık):** ses değiştirince yenisi yaklaşık 1 saniye sonra geliyordu. Düzeltilmiş paketten önceki yedek: `yedek-2026-12-30-asama18-gec-ses-oncesi.dump` ve `…-resimler`. Migration yok.

**Neden:** her seçişte 0,25 saniye bekleniyor, sonra ses baştan üretiliyordu. Üretim doğa ve gürültü seslerinde 0,05-0,35, lofi ve ambient'te 0,9-1,1, kilise parçalarında 1,5-2,5 saniye sürüyor. Eski ses hemen kısıldığı için arada sessizlik kalıyordu.

**Çözüm:** sesler bir kez üretilip `~/Library/Caches/Algodit/sesler-1` içinde WAV olarak saklanır (204 MB). Program açılınca eksik olanları arkada sırayla üretir (ilk açılışta 14 saniye). Saklanan ses beklemeden açılır, eskisi kısılırken yenisi açılır.

- **Ölçüm:** saklanan sesin okunup açılması 3-19 ms, Klasik 42 ms. 15 sesin özeti (sha256) önceki commit'le aynı.
- AAC'ye çevrilmedi: onaylanan sesi değiştirir ve ek yerinde boşluk bırakır.
- Bir sesin üretimi değişirse klasörün sonundaki sayı büyütülür (`platform/sound.rs`, `FOLDER`), yoksa eskisi çalar.
- 0,8 saniyelik yumuşak açılış (`FADE`) değiştirilmedi. Fatih yine yavaş bulursa kısaltılır.
- 0,25 saniyelik bekleme yalnızca peş peşe seçimde ve saklanmamış seste kaldı. Tek seçim beklemez.
- İlk açılışın ilk 15 saniyesinde seçilen ses hâlâ eskisi kadar bekletebilir.
- Gerçek sesin duyulma anı ölçülmedi, sürücüde ses çalmaz; onu Fatih dinler.

**Paket denemesi (Fatih)**
1. Yeni paketi aç, 20 saniye bekle: sesler bir kez hazırlanır.
2. Bir iş başlat, **Yağmur**'dan **Dere**'ye geç: yenisi hemen başlamalı, arada sessizlik olmamalı.
3. **Katedral**'den **Yükseliş**'e geç: en yavaş ikisi buydu, o da hemen başlamalı.
4. Ses kutusu seçiliyken ↓ tuşuna basılı tut: aradaki sesler karışmamalı, durduğun ses çalmalı.

## Aşama 18: frekanslar

Fatih 30 Aralık'ta frekansların beyne etkisine göre üretim istedi. Bulunan ve kullanılan:

| Ne | Bulgu | Nerede |
|---|---|---|
| Orta bandın (200-1000 Hz) saniyede 16 kez kısılması, vuruşa hizalı | Dikkat görevinde hata azaldı, etki 4-12. dakikalar arasında görüldü. İkinci deneyde yalnızca dikkati çabuk dağılanlara yaradı: onlarda 16 Hz en iyi, ötekilerde en kötü sonucu verdi. 32 Hz dikkati dağılanlarda kötüleştirdi. Çalışmadaki müziği, yöntemin patentini elinde tutan Brain.fm işledi (arXiv 1907.06909; Communications Biology 2024) | Derin org, Yükseliş |
| 10 saniyelik kabarma (0,1 Hz) | Kalp ve tansiyon ritmi müziğe uydu, 24 kişi (Bernardi, Circulation 2009). Ölçülen uyumdur, sakinlik değil: aynı çalışmada sert yükselişler tansiyonu artırdı, düz müzik düşürdü. Katedral'in kabarması bu yüzden yumuşaktır (6,5 dB). Tespih ve mantra da nefesi dakikada 6'ya indirir (BMJ 2001) | Katedral, Manastır |
| Beş sesli minör dizi, 5 saniyelik notalar (0,2 Hz) | Sessizliğe göre teta ve alfa arttı, 31 kişi (Frontiers in Psychology 2024, 1369485). Gevşeme göstergesidir ve sesler saf tondu; "açık zihin" için en yakın kanıt bu, doğrudan kanıt değil | Manastır |

**Kullanılmayanlar:** kulaklar arası vuru (binaural): 14 çalışmanın 5'i destekliyor, 8'i desteklemiyor, 16 Hz'lisi odakta sonuç vermedi. 432 Hz: nabızda 3'e karşı 1 vuruş, yazarları çoğu ölçümde fark bulmadı. 528 Hz: 9 kişilik tek çalışma. "Zihni açma" ve "motivasyon" için bir frekans bulunmadı; motivasyonda etkili olan hız ve canlılıktır.

Ekranda ve README'de etki vaat edilmez, yalnızca ne yapıldığı yazılır.

## Aşama 16: karar

Fatih'in istediği: "Hızlı not; o anki programla ya da projeyle ilişkili". 30 Aralık'ta öneriyi seçti.

| Seçenek | Artısı | Eksisi |
|---|---|---|
| **`⌃⌥F` büyür:** birden çok satır, program ve proje kendiliğinden, altta o programın eski notları. Fikirler'de durur, programa göre süzülür | Tek kısayol; arama, projeye bağlama ve işe çevirme hazır | Fikirler, sayfalar ve notlar aynı listede |
| Ayrı **Notlar** sekmesi ve `⌃⌥N` | Fikirlerle karışmaz | İkinci kısayol; arama ve çevirme ayrıca yapılır |
| Program başına tek defter | Bütün notlar tek yerde | Not uzar, tek satırı işe çevrilemez |

## Aşama 16: kapanış

Commit (`c0fdac4`), gönderme ve paket 30 Aralık'ta bitti. Yedek: `yedek-2026-12-30-asama16-oncesi.dump` ve `…-resimler`. Fatih aynı gün pakette denedi ve onayladı.

**Fatih'in paket denemesi** (gerçek kısayol sürücüde çalışmaz, yalnızca pakette görülür)
1. Editörde bir proje açıkken `⌃⌥F`: üstte `program · klasör` yazmalı. İki satır yazıp (`⇧Enter`) `Enter`'a bas: klavye editöre dönmeli.
2. Editör olmayan bir programda aynısı: yalnızca programın adı yazmalı. İkinci kez basınca az önceki not altta durmalı.
3. Algodit öndeyken: "Nota program adı yazılmayacak." demeli.
4. Fikirler'de **Alındığı yer** sütunu ve sağ üstteki süzme listesi.

**Plandan farklı ya da plana ek olanlar**
- Sütunun adı `app_id` değil `bundle_id`: `app_id` öteki tablolarda `tracked_apps`'in numarasıdır.
- `IdeaEdit::Add` değişmedi; not, sayfa ve görsel gibi `IdeaEdit::Keep` ile kaydedilir. `IdeaEdit::ForgetSource` fikir penceresindeki **✕** içindir.
- Öndeki program pencere açılmadan sorulur (`platform/noted_app.rs`), sonra klavyeyi not penceresi alır.
- Başlık en çok 1 saniyede okunur. O sürede `Enter`'a basılırsa pencere okumayı bekler, sonra kaydedip kapanır.
- Düz yazıyı nota `model/note.rs` çevirir: kaçışı editörün kendi yazıcısı yapar, `*`, `<`, `_` yazıldığı gibi kalır.
- Klasör ile proje adı büyük küçük harfe bakılmadan eşleşir. Aynı adlı iki proje varsa not hiçbirine bağlanmaz.
- **Süzgeç kendiliğinden kalkmaz:** süzülen son not silinince liste boş kalır. İlk hâlinde liste bütün notlara dönüyor, **Sil**'e fazladan bir tık ilgisiz bir notu siliyordu.
- Süzgeçten fareyle bir yer seçilince klavye listeye geçer. Yoksa ok tuşu süzgeci değiştiriyor, **Sil** başka yerin notunu siliyordu.
- Sürücüde gerçek programa bakılmaz: `ALGODIT_FRONT="kimlik|ad|pencere başlığı"` verilir, başlık 0,8 saniye gecikir.
- `0012`, paketten hemen önce alınan yedeğin kopyasında programın kendisiyle denendi: 24 tablonun 22'si aynı, yalnızca göç kaydı ve programın kendi yazdığı 1 yeni Aktivite satırı eklendi. Kopyalar silindi.
- `rtk`, `diff` çıktısını yanlış özetleyip farklı dosyalara "aynı" dedi. Tablo özetleri `/usr/bin/diff` ile karşılaştırılır.

## Aşama 15: 4 karar

Fatih'in istediği: eklentide "ilgili sayfayı kaydet"; görsele sağ tıklayıp "projeye, plana ya da işe ekle". Fatih dördünde de ilk seçeneği (öneriyi) seçti.

| Soru | Seçenek | Artısı | Eksisi |
|---|---|---|---|
| Görsel nereye eklenir, "plan" ne? | **İş, fikir ya da proje.** İşte ve fikirde notun sonuna; projede o projeye bağlı yeni bir fikre. "Plan" fikirdir | Migration yok, var olan notlar kullanılır | Görsel projenin kendi penceresinde değil, Fikirler'de durur |
| | Projeye de not kutusu gelir | Görsel projenin içinde durur | Yeni sütun ve editör, aşama uzar |
| Hedef nerede seçilir? | **Algodit'in küçük penceresinde**, `⌃⌥F` gibi. Çalışan iş seçili gelir, `Enter` yeter | Bütün işlerde arar, iş adları tarayıcıya gitmez | Her görselde pencere çıkar |
| | Sorulmaz: çalışan işe, iş yoksa yeni fikre | Tek tık | Başka işe koymak için sonradan taşınır |
| | Tarayıcının sağ tık menüsünde liste | Pencere çıkmaz | Arama yok, iş adları eklentiye gider |
| Görselin aslı nasıl alınır? | **Yeni site izni olmadan.** Site vermiyorsa görselin ekrandaki hâli kırpılır | Eklenti sitelerin içeriğini okuyamaz | O görseller ekrandaki boyutta kalır |
| | "Bütün siteler" izniyle | Her görselin aslı gelir | Eklenti girilen her sitedeki veriyi okuyabilir; Aşama 14 bundan kaçınmıştı |
| Kaydedilen sayfa nerede durur? | **Fikir olarak:** başlık sayfanın başlığı, notta bağlantısı | Migration yok; aranır, projeye bağlanır, işe çevrilir | Fikirler listesinde sayfalar da görünür |
| | Fikirler'de ayrı **Sayfalar** listesi, "baktım" işaretiyle | Fikirlerle karışmaz | Yeni tablo (`0012`) ve yeni liste |

**Sorulmadan böyle yapılacaklar**
- Sayfa araç çubuğundaki Algodit simgesiyle ya da sayfaya sağ tıklayınca **Sayfayı kaydet** ile saklanır, hedef sorulmaz. Yalnızca başlığı ve adresi saklanır, içeriği değil. Aynı adres ikinci kez eklenmez.
- **Kilit sayfasında** simge, kilitli olan asıl adresi kaydeder: siteyi açmadan sonraya bırakmak böyle olur.
- Sonuç simgenin üstünde görünür: kaydedildi ya da hata. Algodit kapalıysa kaydedilmez, sıraya da alınmaz.
- Görselin altına alt yazı olarak geldiği sitenin adı yazılır.

## Aşama 15 için ölçülenler

29 Aralık, görünmez Chrome for Testing, geçici profil ve `HOME`. Betik: `/private/tmp/claude-501/s/999247152643/scratchpad/izin/dene.mjs`.

- **Eklenti yeni izinleri kendiliğinden aldı:** `contextMenus`, `activeTab` ve `scripting` eklenip yenilenince açık kaldı, tarayıcının izin listesi değişmedi. Tarayıcılara yeniden kurmak gerekmez.
- **Görselin aslı:** 27 görsel sunucusundan 22'si izinsiz verdi. Örnek eksik: alışveriş ve tasarım sitelerinin çoğu denemeye sayfa vermedi, oradaki oran bilinmiyor. Vermeyen sunucuda istek `Failed to fetch` ile bitiyor.
- **Yedek yol çalışıyor:** simgeye tıklayınca `activeTab` ile sekmenin görüntüsü ve görselin yeri alındı. Tıklamadan alınamıyor.
- "Bütün siteler" izniyle vermeyen sunucunun görseli de geldi.
- `images::store`'un kullandığı `sips` AVIF'i ve SVG'yi çeviriyor.

## Aşama 15: nasıl çalışıyor

- **Eklenti** (`extension/save.js`): simge, sağ tık menüsü, görselin aslı, ekrandan kırpma. Köprü 1 MB'den uzun mesajda kapanır ve bütün siteler açılırdı; bu yüzden görsel 512 KB'lik parçalarla gider. Aynı nedenle 64 bin harften uzun adres (`data:`) gönderilmez; önce denendi, 1,2 MB'lik adres köprüyü gerçekten kapatıyordu. Kilit sayfasının kutularına da uzunluk sınırı kondu.
- **Algodit** (`model/clips.rs`): görsel gelirken yeri sorulur (`screens/image_place.rs`, `SearchBox` + `Purpose::PlaceImage`). Hem gelince hem yeri seçilince dosyası yazılır.
- **Açık not ezilmez:** iş ya da fikir penceresi notu bir kez okur. Pencere açıksa görsel oradaki editöre eklenir (`add_to_open_note`), kapalıysa notun sonuna SQL ile.
- **✓ ancak veritabanına yazılınca çıkar** (`tell_when_written`). 5 saniyede yazılamazsa nedeni söylenir, sonradan yazılınca ✓ olur. Bağlantı dışı bir hatayla reddedilen kayıtta yine ✓ çıkar, hata ana pencerede yazar; böyle bir kayıt bulunamadı.
- **SVG:** `sips` SVG'yi yalnızca uzantısından tanıyor, `images::convert` geçici dosyaya `.svg` ekler. SVG ekrana tam sığıyorsa ekrandaki hâli alınır, çünkü kendi boyu küçük olabilir; taşıyorsa aslı alınır.
- Çalışan iş yoksa bugünün ilk açık işi seçili gelir; `Enter` görseli ona ekler.
- Yeri sorulurken ikinci görsel gelirse ilki bırakılır. Ana pencerede `⌘O` açılırsa görsel penceresi kapanır, görsel eklenmez.

**Görünmez Chrome ve gerçek köprüyle denendi:** sayfa, aynı sayfa iki kez, parantezli adres, web olmayan sayfa, kilit sayfasından kaydetme, Algodit kapalıyken; görsel çalışan işe, fikre, projeye, yeni fikre; vermeyen site, bulunamayan görsel, SVG, vazgeçme; 21 MB görsel 0,4 saniyede eklendi ve odak sürerken kilit açılmadı; yarım yazılı açık not; 7 saniye tıkanan veritabanı; günü olmayan çalışan iş; 300 harfli başlık; 1,2 MB'lik adres; üç tema. Kilidin sürdüğü köprünün süreç numarasından ve tarayıcıdaki kuraldan ölçüldü; arkadaki sekmenin adresi kilit kalkınca değişmez, ölçü olmaz. Aşama 14'ün beş denemesi yeniden geçti. `907325d` eklentisi yüklü tarayıcı yeni eklentiye kendisi geçti, açık kaldı.

**Denenmedi:** gerçek sağ tık menüsü (görünmez tarayıcı o menüye tıklayamıyor; denemede olay elle verildi) ve menüyle gelen `activeTab` izni; gerçek siteler; Dia.

## Aşama 15: Kapanış

1. Commit (`86b620c`), gönderme ve paket 29 Aralık'ta bitti. Migration yok. Yedek: `yedek-2026-12-29-asama15-oncesi.dump` ve `…-resimler`.
2. Fatih pakette dener:
   1. Chrome'da herhangi bir sayfada Algodit simgesine bas: ✓ çıkmalı, sayfa Fikirler'de olmalı. **30 Aralık'ta denendi, sayfa geldi.** Notta yalnızca site adı yazıyordu ve bağlantı `⌘`'siz açılmıyordu; [düzeltildi](#aşama-15-bağlantı-düzeltmesi-30-aralık), yeni pakette yeniden bakılır.
   2. Bir görsele sağ tıkla, **Görseli Algodit'e ekle**: pencere tarayıcının üstünde açılmalı, `Enter` görseli çalışan işe eklemeli. **Onaylandı (30 Aralık).**
   3. Aynısını bir alışveriş sitesinde yap: aslı gelmezse ekrandaki hâli gelmeli. **Onaylandı (30 Aralık).**
3. `a15_*` deneme veritabanları silindi, 55433 kümesi durduruldu. `a13_gercek2` de artık yok.

### Aşama 15: bağlantı düzeltmesi (30 Aralık)

- Commit (`d5d7e60`), gönderme ve paket 30 Aralık'ta bitti. Migration yok. Yedek: `yedek-2026-12-30-asama15-baglanti-oncesi.dump` ve `…-resimler`.
- Kaydedilen sayfanın notunda adresin tamamı yazar. Yazıyı editörün kendisi üretir (`link_note`), bu yüzden `_`, `*` ve `[` adresi bozmaz. Aynı sayfa eskisi gibi `](adres)` ile bulunur; site adıyla kaydedilmiş eski notlar da tanınır ama yazıları değişmez.
- Bağlantı bütün notlarda (iş, fikir, kasa) düz tıklamayla açılır; `⌘` ile de açılır. Yalnızca yazının üstü sayılır (`link_under`): `hit_test` en yakın harfe yuvarladığı için boş yere tıklamak da açardı. Sürükleyip seçmek, `⇧` ve sağ tık açmaz. Çift tık bir kez açar, çünkü ilk tık yeter.
- Denendi: gerçek köprüyle kısa, uzun ve tekrar kaydedilen sayfa; tıklama, geçici bir programın sahte penceresinde. Tarayıcının gerçekten açıldığını Fatih pakette gördü.

**Yapılmayacaklar:** sayfanın içeriğini ya da kopyasını saklamak, seçili yazıyı kaydetmek, video, Safari ve Firefox, tarayıcıdan yeni iş açmak.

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

**Denenmedi:** Brave, Arc ve Opera Air; tarayıcının kapanan sekmeleri kendisinin geri yüklemesi; saatlerce açık kalan bağlantı.

## Aşama 14: Kapanış

1. Commit (`907325d`), gönderme ve paket 29 Aralık'ta bitti. Yedek: `yedek-2026-12-29-asama14-oncesi.dump` ve `…-resimler`. Gerçek veritabanı 9'daydı; `0010` ve `0011` taze yedeğin kopyasında birlikte denendi, eski satırlar aynı kaldı. `a14_*` veritabanları silindi.
2. **Chrome'da bitti (29 Aralık):** Fatih gerçek pakette kurdu, Ayarlar'da bağlandı, açık sekme kilitlendi, sebep ve `1dk` ile açıldı, 1 dakika sonra yeniden kilitlendi. Paketin kendini `Algodit/kopru` olarak kopyalaması da çalıştı.
3. **Dia bağlandı:** köprüsü çalışırken görüldü, yani `Dia/User Data` doğru klasör. Dia'da kilidin kendisi ayrıca denenmedi.
4. **Bekleyen:** Brave, Arc ve Opera Air. Üçünün de tarifi yazıldı. Arc, Dia ile aynı motoru kullanır (`ArcCore`). **Bağlı** yazmayan tarayıcı köprüyü başka klasörde arıyordur: `platform/extension/setup.rs` içindeki `BROWSERS`.
5. **Bekleyen:** odak sürerken kilit sayfası açıkken tarayıcıyı kapatıp aç: kilit sayfası yine sebep sormalı, boş kalmamalı.

## Aşama 14'te yapılmayacaklar

- Safari, mağazaya yükleme, sitenin tek bölümünü kilitlemek (`youtube.com/shorts`), yalnızca izin verilen sitelerin açıldığı liste, sayfa ve görsel kaydetme (Aşama 15).

---

## Sonraki aşamalar: bilinenler ve sorulacaklar

Sorular o aşamaya gelince sorulur, şimdi yanıt gerekmez.

**17. İstatistikler.** [Kararı ve planı](#aşama-17-plan) yukarıda.

**18. Odak sesleri.** Yağmur, gürültü ve lofi kodla üretilir: lisans gerekmez, program büyümez. Klasik için lisansı doğrulanan kayıt Open Goldberg Variations (Bach, CC0). Başka kayıt eklenirse her birinin lisansına ayrıca bakılır.

**19. Müzik bağlantıları.** [Planı ve denemenin sonucu](#aşama-19-plan) yukarıda.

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
- **Yayımlanan migration değiştirilmez** (0001-0012). Hepsi gerçek veridedir. `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- **Tarayıcı denemesi** Playwright'ın Chromium'uyla, görünmez, geçici `HOME` ve profille, `--use-mock-keychain` ile yapılır. Tarayıcının çalıştırdığı dosya `Desktop` altında olmaz, yoksa Fatih'in ekranına izin sorusu çıkar.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

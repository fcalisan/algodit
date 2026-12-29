# Sıradaki adım: Aşama 13 (Program kilidi)

**Buradan başla:** Aşama 13'ün [3 kararını](#aşama-13-3-karar) Fatih 29 Aralık'ta verdi, üçü de önerilen. Kod bitti, arka planda denendi ve GitHub'a gönderildi. Sırada Fatih'in [paket denemesi](#adım-4-kapanış) var.

**Durum (29 Aralık 2026):** Aşama 1-12 paketli ve GitHub'da (`876233a`), hepsinin paketini Fatih denedi ve onayladı. Depo herkese açık: `github.com/fcalisan/algodit`. Göndermeden önce sorulur. Önceki aşamaların kararları ve adımları: Aşama 7 `git show bc11890:next_step.md`, Aşama 8 `git show ada37a1:next_step.md`, Aşama 10 `git show b5b0f49:next_step.md`, Aşama 11 `git show d02ae0b:next_step.md`, Aşama 12 `git show 876233a:next_step.md`.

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

## Aşama 13: 3 karar

| Soru | Karar | Artısı | Eksisi |
|---|---|---|---|
| Süre yazılan izin sonraki işe geçer mi? | Geçmez, her iş kilitli başlar | Tek kural; Fatih'in "sonraki iş başlayınca kendiliğinden yeniden kilitlensin" sözüne uyar | İşin sonunda alınan 30 dakikalık izin yarıda biter |
| Kilit ne zaman açık? | Molada, "bitti mi?" sorusunda ve tur beklerken | Mola gerçekten moladır | Mola bitince **Devam** demeden oyalanılabilir |
| Duraklatınca ne olur? | Kilit sürer | Duraklatmak, sebep yazmadan geçmenin yolu olmaz | Gerçekten ara verince **Bitir** ya da izin gerekir |

Birinci sorunun önerisi eskiden tersiydi (yazılan süre geçerlidir). Fatih'in cümlesi yeniden okununca değişti.

**Sorulmadan böyle yapılacaklar**
- Kilitli program öne gelince Algodit onu **gizler**, kapatmaz: kaydedilmemiş iş durur. Ardından küçük bir pencere sorar: **Neden açıyorsun?** ve **Ne kadar?** Sebep yazılmadan izin çıkmaz, süre boş bırakılabilir.
- Süre boşsa izin o iş bitene kadar sürer: aynı işin sonraki turlarında ve iş bırakılıp yeniden başlatılınca da geçerlidir. Süre yazılırsa dolunca program yeniden gizlenir.
- `Esc` vazgeçer: program gizli kalır, klavye önceki programa döner.
- **Başla**'ya basınca açık duran kilitli programlar da gizlenir, yoksa editörün yanında görünmeye devam ederlerdi. Kilit bitince kendiliğinden geri açılmazlar.
- Liste **Aktivite › Programlar**'dadır: her programın yanında **Süre** ve **Kilit** olmak üzere iki kutu. Tek liste vardır, bütün işlerde geçerlidir. Başta hiçbir program kilitli değildir, Algodit listede yoktur.
- Sebep, süre ve saat veritabanına yazılır; Aşama 17 (İstatistikler) kullanır. Yedekte de şifresiz durur, README söyler.
- Program kapanıp açılınca izinler unutulur, yeniden sorulur.
- Odak sürerken listeden kilit kaldırılamaz, yalnızca eklenir; yoksa kutu, sebep yazmadan geçmenin yolu olurdu. (Kod yazılırken eklendi.)
- Finder kilitlenmez: masaüstünü de o gösterir. (Kod yazılırken eklendi.)

## Aşama 13 için ölçülenler

macOS 27.2'de, penceresi ekran dışında duran küçük bir deneme programıyla:

- **Gizleme çalışıyor ve izin istemiyor.** `NSRunningApplication.hide()` programı 13 ms'de gizledi, `unhide()` 14 ms'de geri getirdi. Öndeki program değişmedi.
- **İkisi de başarılı olduğu hâlde `false` döndürüyor.** Dönen değere bakılmaz, `isHidden` sorulur.
- **Öne gelen program yakalanıyor:** haber geldikten 60-72 ms sonra program gizliydi.
- **Gizlenince önceki program kendiliğinden öne gelmiyor**, başka bir program geliyor. Önceki programı `activate()` 12 ms'de getirdi; bu yüzden kilitli olmayan son program akılda tutulur ve gizledikten sonra öne getirilir.
- **Sebep penceresi klavyeyi alabiliyor:** `NSPanel` (`nonactivatingPanel`) açıkken önceki program önde kaldı, kapanınca da önde kaldı.
- **İzin çıkınca program açılabiliyor:** `unhide()` ve `activate()` 8-9 ms'de öne getirdi.
- **Açılmakta olan program gizlenemiyor**, açıldığı haberi gelince gizleniyor; kod iki haberi de dinler.
- **Denenmedi:** aynı çağrılar Algodit uzun süre arkadayken (0,5 saniyede olmazsa `open -b` ile açılır), tam ekran programı gizlemek ve sebep penceresinin gerçek kullanımda klavyeyi alması. Üçünü Fatih pakette dener.
- **Gizli programa tıklayınca** macOS önce "gösterildi" der. Program o anda gizlendiği için "öne geldi" haberi hiç gelmeyebilir; bu yüzden soru iki haberden de sorulur. Sebep penceresi, önceki program öne geldikten sonra açılır (en çok 0,5 saniye beklenir).

Koddan okunanlar:

- Öndeki programa bugün 5 saniyede bir bakılıyor (`LOOK_EVERY`); kilit için yavaştır, macOS'un haberi dinlenir.
- Kilit yalnızca `Phase::Focus` ve `Phase::Paused`'dadır. Evreyi değiştiren her yol `update_ticker`'dan geçer.
- `⌃⌥F` penceresi (`Capture`) Algodit'i öne getirmeden klavyeyi alıyor; sebep penceresi aynısını kullanır.
- Süre kutusu `parse_estimate` ile okunur: `15dk`, `1 sa`.
- `tracked_apps` satırı takip kapalıyken silinebiliyor (`db::activity::delete`); kilitli programın satırı kalmalıdır.

**Süre:** 25-40 dakika Claude çalışması; ilk tahmindir, Adım 1'den sonra kesinleşir.

| Adım | Sonunda ne çalışır | Süre |
|---|---|---|
| 1. Kalan denemeler | Öne gelen program yakalanır, izinle geri açılır | 5-8 dk |
| 2. Kural ve liste | Kilitli programlar seçilir, kural testlidir | 7-12 dk |
| 3. Kilit | Program gizlenir, sebep penceresi açılır | 8-12 dk |
| 4. Kapanış | README, ekran görüntüleri, paket | 5-8 dk |

## Adım 1: Kalan denemeler (bitti)

Sonuçlar [ölçülenlerde](#aşama-13-için-ölçülenler). Deneme programı iki kez Fatih'e haber verilmeden öne geldi; bundan sonra **başlamadan önce sorulur**.

## Adım 2: Kural ve liste (bitti)

- `crates/core/src/lock.rs`: kilitli programlar, izinler ve evreden "gizlensin mi?" sonucunu veren saf hesap. Testleri: süresi dolan izin, süresiz izin, yeni iş, mola, duraklatma.
- `0010_kilit.sql`: `tracked_apps`'a `locked` sütunu; `unlocks` tablosu (program, iş, sebep, başlangıç, süre).
- **Aktivite › Programlar** penceresine ikinci kutu.

## Adım 3: Kilit (bitti)

- `platform/locker.rs`: öne gelen programı dinleme, gizleme, geri açma. `model/lock.rs`: evreye, listeye ve izinlere göre kilidi kurma.
- **Sürücüde** yalnızca kimliği `com.algodit.deneme.` ile başlayan programa dokunulur ve hiçbir şey öne getirilmez; soru, gizli deneme programı gösterilerek denenir. Önceki programa dönüş sürücüde denenemez.
- `screens/unlock.rs`: sebep ve süre penceresi. Aşama 14 aynısını siteler için kullanacak, bu yüzden "program" yerine bir ad ve kimlik alır.
- Odak sekmesinde süren izinler görünür: program adı ve kalan süre.

**Tuzaklar**
- `tracked_apps.enabled` başta `true`: yalnızca kilit seçilince `false` yazılmalı, yoksa süre sayımı kendiliğinden başlar. Her kutu yalnızca kendi sütununu değiştirir.
- Kilit, takibi açık programlara bakan sayaca bağlanmaz; o yalnızca **Süre** seçiliyken çalışır.
- Tura her girişte uygulanır: **Başla**, moladan dönüş, **Devam et**, **Molayı atla**.
- İznin süresi kendi saatini ister: `update_ticker` duraklatınca durur, kilit ise sürer.
- **Gerçek programlar denemede gizlenmesin:** deneme veritabanında yalnızca deneme programı kilitlenir.
- Aynı program art arda öne gelirse ikinci pencere açılmaz, açık olan öne gelir.
- Pencere açıkken tur biterse ya da mola başlarsa pencere kapanır.
- Süresi dolan izin programı arkadayken de gizler; öndeyse yeniden sorulur.
- Gizlenmeyen program sonsuz döngüye sokmaz: bir kez denenir, sonra yalnızca sorulur.

## Adım 4: Kapanış

1. README, ekran görüntüsü, fmt, clippy ve testler: bitti.
2. `0010`, Aşama 12 öncesi yedeğin kopyasında (`a13_gercek`) programın kendisiyle denendi: eski satırların hepsi aynı. Bitti.
3. Commit ve [paketleme](#paketleme-her-yeni-pakette): Fatih 29 Aralık'ta onayladı.
4. Fatih pakette dener:
   - Bir programı kilitle, **Başla**, Dock'tan o programa tıkla: gizlenmeli, soru gelmeli, yazdıkların kutuya gitmeli.
   - `Esc`: klavye önceki programa dönmeli.
   - Sebep ve `1dk` yaz: program öne gelmeli, 1 dakika sonra gizlenmeli.
   - Bir de şunlar: programı kapatıp Spotlight'tan aç; program tam ekranken dene; 10 dakika başka programda çalıştıktan sonra dene.

**Tamam sayılır:** odakta kilitli programa tıklayınca program gizlenir ve sebep sorulur; `Esc` ile gizli kalır; `15dk` yazınca açılır, süre dolunca yeniden gizlenir; süresiz izin iş bitene kadar sürer; sonraki iş kilitli başlar; seçilmeyen programlara hiç dokunulmaz.

## Aşama 13'te yapılmayacaklar

- Siteler (Aşama 14), projeye ya da işe göre ayrı liste, programı kapatmak, açılmasını önceden engellemek, saatli kilit, süre dolmadan uyarı.

---

## Sonraki aşamalar: bilinenler ve sorulacaklar

Sorular o aşamaya gelince sorulur, şimdi yanıt gerekmez.

**14. Tarayıcı eklentisi ve site kilidi.**
- **İlk iş bağlantı denemesi:** Chrome'un belgelediği yol `native messaging`'dir, önce o denenir. Süre bu denemeden sonra yazılır.
- Site kilidi yalnızca eklentinin kurulu olduğu tarayıcıda çalışır. Gizli pencerede çalışması için tarayıcıda ayrıca izin verilir.
- Bu Mac'te Chrome, Brave, Arc, Dia, Opera Air ve Safari var. Öneri: önce Chrome ve Brave, sonra Arc, Dia ve Opera Air denenir. Safari ayrı bir eklenti türü ister, kapsam dışı. Eklentisiz tarayıcı Aşama 13 ile bütünüyle kilitlenebilir.
- **Firefox bu Mac'te kurulu değil** ve eklentinin Mozilla'ya yüklenip imzalatılmasını ister. Sorulacak: isteniyor mu? Öneri: Chrome ailesi bitince.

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
- **Yayımlanan migration değiştirilmez** (0001-0009). Hepsi gerçek veridedir; 0010 yeni paketle uygulanır. `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

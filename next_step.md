# Sıradaki adım: Aşama 9'u paketlemek

**Buradan başla:** [Paketleme](#paketleme-her-yeni-pakette). Sonra Aşama 10'un (Tarla) ayrıntılı planı bu dosyaya yazılır. Fatih [aşama sırasını](#aşamalar) ve [Aşama 8'in 4 kararını](#aşama-8-4-karar) 29 Aralık 2026'da onayladı.

**Durum (29 Aralık 2026):** Aşama 1-8 bitti ve paketli (`2768002`). Aşama 9'un kodu, README'si ve denemesi bitti; paketi yok. Depo herkese açık: `github.com/fcalisan/algodit`. Göndermeden önce sorulur. Aşama 7'den öğrenilenler: `git show bc11890:next_step.md`.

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
- **12, 13'ten önce:** 13, 15 ve 16 yeni pencereler getirir. Şimdi aynı anda tek pencere açılabiliyor (`Shell.overlay`, `model.show`); önce o değişmezse aynı kod iki kez yazılır.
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

## Aşama 8: 4 karar

Claude önerdi, Fatih 29 Aralık'ta onayladı.

| Soru | Seçilen | Artısı | Eksisi |
|---|---|---|---|
| Kaçırılan günler ne olur? | Tek iş kalır, birikmez | Liste şişmez | Kaç kez kaçırıldığı görünmez |
| Yenisi ne zaman gelir? | Bitirince, sıradaki günüyle oluşur | Program kapalıyken de doğru çalışır | Bitirmediğin iş yenilenmez, gecikmiş görünür |
| Yeni kopyaya ne geçer? | Not, alt işler (açık olarak), süre, ritim, kategori, proje, özel alanlar | Rutin işin kontrol listesi hazır gelir | Notta o güne özel yazdığın da geçer |
| Hangi tekrarlar? | Her gün, hafta içi, haftanın seçilen günleri, ayın bir günü | Rutinlerin çoğunu karşılar | "3 günde bir" yok, istenirse sonra |

## 29 Aralık'ta ölçülenler

Koda bakıldı, kod değiştirilmedi.

- İşi bitiren tek yer `db/tasks.rs` içindeki `set_done`. Yeniden açan iki yer var: `set_done` ve `move_to`.
- **Aynı satır yeniden açılamaz:** çalışılan süre işin bütün oturumlarından toplanır (`select_tasks!`), ikinci hafta "0 dk kaldı" ile başlardı. Her tekrar yeni bir satırdır.
- **İlk tahmin saklanmıyor:** ek süre `estimate_secs`'in üstüne eklenir (`extend`). Kopya uzamış süreyle gelirdi.
- Hızlı ekleme süreyi ve ritmi yalnızca satırın sonunda arar (`parse_quick_add`). Tekrar da orada aranır, başlığın ortasındaki `her gün`'e dokunulmaz.
- Bağlantı kopunca aynı değişiklik yeniden denenir. `set_done` iki kez çalışırsa iki kopya oluşmamalı.

**Süre:** 40-65 dakika Claude çalışması. Sohbette söylenen 20-25 dakika yalnızca koddu; deneme, README ve paket de sayılınca bu olur. Önceki aşamaların adımları 14-30 dakika sürdü.

| Adım | Sonunda ne çalışır | Süre |
|---|---|---|
| 1. Kural ve kayıt | Tekrar eden iş bitince sıradaki oluşur | 15-20 dk |
| 2. Ekranlar | Hızlı ekleme ve iş detayından tekrar verilir | 15-25 dk |
| 3. Kapanış | README, ekran görüntüsü, paket | 10-20 dk |

Her adım ayrı commit olur, README aynı commit'te güncellenir.

## Adım 1: Kural ve kayıt

- `crates/core/src/repeat.rs`: tekrarın yazılıp okunması ve sıradaki gün. Sıradaki gün, işin günü ile bugünden geç olanın sonrasındaki ilk uygun gündür. Ayın 31'i olmayan ayda ayın son günü alınır.
- `0007_tekrar.sql`: `tasks`'a tekrar kuralı, hangi işin devamı olduğu ve ilk tahmin eklenir. İlk tahmin Aşama 17'deki "tahmin ile gerçek süre" için de gerekir; şimdi saklanmazsa o güne kadarki veri kaybolur.
- İlk tahmini iş eklenirken `add` ve `to_task` yazar. Süreyi iş detayından elle düzeltmek (`SetEstimate`) onu da değiştirir, ek süre (`extend`) değiştirmez.
- `set_done` bitirme ile kopyayı tek işlemde yapar. Bir işin tek devamı olabilir, veritabanı da bunu zorlar.
- Biten iş yeniden açılırsa devamı silinir, ama yalnızca devamı bitmemişse, üstünde hiç çalışılmamışsa ve başlığı, notu, alt işleri aslıyla aynıysa. Yoksa kalır: yazdığın kaybolmaz.

**Tuzaklar**
- `move_to` da işi yeniden açar, aynı kural orada da geçerlidir.
- Devamı kalan iş ikinci kez bitirilirse yeni kopya **atlanır, hata vermez**. Hata verirse değişiklik kayıp sayılır ve iş hiç bitirilemez.
- Projedeki işin kopyası projenin ilk sütununa düşer ve Board'da hemen görünür, kartında günü yazar. Fikir bağları kopyalanmaz.
- Eski işlerin ilk tahmini bilinmez, migration şimdiki süreyi yazar.
- Projedeki işin günü olmayabilir. Tekrar verilince gün de verilir.

**Test:** sıradaki gün (ay sonu, 29 Şubat, hafta sonu, geç bitirme, erken bitirme) ve yazının okunması.

## Adım 2: Ekranlar

- Hızlı ekleme: `her gün`, `hafta içi`, `her cuma`, `her ayın 5'i`. Bugün'deki satırda, Board'un ekleme satırında ve fikri işe çevirirken aynı çalışır. Süre kutusu (`parse_estimate`) tekrarı kabul etmez. Durum çubuğu `Eklenecek: 40 dk, her cuma, ilk gün 1 Ocak` der.
- İş detayında **Tekrar** kutusu; haftanın birkaç günü oradan seçilir. Alt işlerde yoktur.
- Bugün ve Board'da tekrar eden işin yanında küçük bir işaret.

**Tuzak:** Salı günü yazılan `her cuma` işi cumaya kadar listede görünmez, "kayboldu" sanılabilir. Aşama 9 bunu çözer; o zamana kadar durum çubuğu ilk günü söyler.

**Tamam sayılır:** iş bitince sıradaki doğru günle oluşur, geri alınca iki kopya kalmaz, üç temada taşma olmaz.

## Adım 3: Kapanış

1. README: tekrar eden işler, hızlı ekleme tablosu, yol haritasında işaret.
2. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
3. [Kurallar](#kurallar)'daki migration aralığı 0001-0007 olur.
4. **Yeni migration var:** önce yedeğin kopyasında denenir, sonra [Paketleme](#paketleme-her-yeni-pakette).

## Aşama 8'de yapılmayacaklar

- "3 günde bir", bitiş tarihi, saatli hatırlatma, tekrar geçmişi.

---

## Sonraki aşamalar: bilinenler ve sorulacaklar

Sorular o aşamaya gelince sorulur, şimdi yanıt gerekmez.

**10. Tarla.** Puanlar zaten saklanıyor, yalnızca bugünün toplamı okunuyor. Günlük hedefin geçmişi saklanmıyor: eski günler şimdiki hedefle ölçülür, yenileri kendi hedefiyle saklanır.

**11. Odak karnesi.** `focus_sessions` ile `activity_spans` birleştirilir. Duraklatılan aralıklar saklanmıyor, önce onlar yazılmalı. Yalnızca Aktivite'de seçilen programları görür.

**12. Pencereler.** Sorulacak: sekme mi, birden çok pencere mi? Öneri pencere: büyütme, küçültme ve yan yana durma macOS'tan hazır gelir. Sekme daha derli topludur ama iki işi yan yana göstermez. Silme onayı ve arama ana pencerede kalır.

**13. Program kilidi.**
- Bildiğimiz kadarıyla macOS, başka bir programın açılmasını önceden engellemek için Apple'dan özel izin ister (denenmedi). Bu yüzden Algodit kilitli program öne gelince onu **gizler**, kapatmaz: kaydedilmemiş iş kaybolmaz ama program bir an görünebilir. İlk iş bunu denemektir.
- Süre yazılmazsa izin o iş boyunca sürer, sonraki iş başlayınca kendiliğinden kilitlenir. Süre yazılırsa süresi dolunca kilitlenir.
- Sorulacak: süreli izin sonraki işe sarkabilir mi (öneri: evet, yazılan süre geçerlidir), molada kilit açık mı (öneri: açık), duraklatınca kilit sürsün mü (öneri: sürsün, yoksa duraklatmak sebep yazmadan geçmenin yolu olur).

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
3. `cd crates/app && cargo packager --release`
4. Fatih açar, Erişilebilirlik ve Otomasyon izinlerini gerekirse yeniler.
5. Değişen ekranlara bakar. Görünüşte son söz Fatih'in.

## Kurallar

- **Gerçek veritabanı:** yeni migration varsa yedeğin kopyasında programın kendisiyle denenir, tablo özetleri karşılaştırılır, Fatih'e haber verilir.
- **Deneme** yalnızca geçici veritabanı ve geçici `HOME` ile yapılır. Fatih'in gerçek pencere başlıkları ve adresleri ekrana ya da dosyaya yazdırılmaz.
- Sürücüde `⌘C`, `⌘X`, `⌘V`, **Kopyala** düğmesi ve `foreground on` kullanılmaz: Fatih'in panosuna ve ekranına dokunur.
- **Uygulanan migration değiştirilmez** (0001-0007; hepsi gerçek veride). `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

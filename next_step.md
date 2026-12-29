# Sıradaki adım: Aşama 10'u (Tarla) paketlemek

**Buradan başla:** Aşama 10'un kodu ve README'si bitti, denemeleri geçti. Kalan: [Adım 3](#adım-3-kapanış)'ün 3. ve 4. maddesi, yani paket. Sonra Aşama 11'in (Odak karnesi) planı bu dosyaya yazılır ve Fatih'e sorulur. [Aşama sırası](#aşamalar) ve [Aşama 10'un 4 kararı](#aşama-10-4-karar) 29 Aralık 2026'da onaylandı.

**Durum (29 Aralık 2026):** Aşama 1-9 bitti ve paketli (`1cd8edc`). Fatih pakete baktı ve onayladı. Depo herkese açık: `github.com/fcalisan/algodit`. Göndermeden önce sorulur. Aşama 7'den öğrenilenler: `git show bc11890:next_step.md`. Aşama 8'in kararları ve adımları: `git show ada37a1:next_step.md`.

**Aşama 10'da plandan farklı ya da plana ek olanlar**
- Günün hedefini `challenges::today` değil, `Snapshot::load` yazar (`db::farm::keep_goal`).
- Saat dilimi değişince bir oturum hedefi yazılmamış güne düşebilir; o gün şimdiki hedefle ölçülür.
- Görevler `2/3 görev tamam` diye yazılır: `3 görevden 2'si` her sayıda başka ek isterdi.
- **Başak artık önceden hesaplanıyor** (`pixel::EARS`): aynı renkli komşu pikseller birleşir, her başak tek katmanda çizilir. İlk hâlinde Tarla'da kaydırma takılıyordu. Görünüm piksel piksel aynı.
- Bir yıllık uydurma veriyle kaydırırken kare başına işlemci süresi: 900×600'de 13 ms, 1400×900'de 17 ms. 60 kare/saniye için sınır 16,7 ms.
- Arka plandaki pencerede geçen süre ölçülmez: macOS onu yavaşlatır, 133 ms gibi yanlış sayılar çıkar. İşlemci süresi ölçülür.
- Paket derlemesi sürücüyle ancak `--features driver,gpui-kit/driver-in-release` ile sürülür. Yalnızca `driver` verilirse program **normal pencere olarak ekrana açılır**.
- README görüntülerinden `bugun`, `tumu`, `arama` ve `tarla` sekiz sekmelidir; ötekilerde Tarla sekmesi henüz yok.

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

## Aşama 10: 4 karar

Claude önerdi, Fatih 29 Aralık'ta onayladı.

| Soru | Seçilen | Artısı | Eksisi |
|---|---|---|---|
| Başaklar nasıl dizilir? | Her ay bir sıra, bu ay en üstte | Dört ay birden görünür, tarlaya benzer | Aynı haftanın günleri takvimdeki gibi alt alta gelmez |
| Nerede durur? | Aktivite'den sonra yeni sekme, `⌘7` | Aşama 17 (İstatistikler) de buraya gelir | Ayarlar `⌘8` olur |
| Puansız gün nasıl görünür? | Boş toprak; bugün hep başaktır | Tek kural, boş günler göze batmaz | Açılıp çalışılmayan gün ile hiç açılmayan gün ayırt edilmez |
| Güne tıklayınca ne yazar? | Puan ve o günün hedefi, odak süresi, tamamlanan görevler | Bunlar sonradan değişmez | Hangi işlerin bittiği yazmaz, o **Bugün › Tümü**'nde durur |

Yerleşimin öteki yolu ay takvimidir: haftanın günleri alt alta gelir ve yanda büyük başak durur, ama tek ay görünür.

## Aşama 10 için ölçülenler

Koda bakıldı, kod değiştirilmedi. Yerleşim, programdaki piksel deseni ve uydurma verilerle çizilip denendi.

- Puan `focus_sessions.points` ile `challenges.bonus`'ta günüyle durur. Oturumlar ve görevler hiçbir yerde silinmez, yani geçmiş gün değişmez.
- Hedef tek bir ayardır (`settings.daily_goal`), geçmişi yoktur. Görev bonusundan geri hesaplanamaz: 91 ile 100 arasındaki her hedef 10 bonus verir.
- Başak 17×58 pikseldir. En küçük pencerede (900×600) bir ayın 31 başağı yan yana, 4 ay alt alta sığar ve taneler okunur.
- Sekizinci sekme sığar: Windows 95'te sekmeler 900 pikselin yaklaşık 614'ünü kaplar.
- Taslakta seçili günün koyu zemini yeşil sapı gizledi. Seçili gün dolguyla değil çerçeveyle gösterilir.

**Süre:** 25-40 dakika Claude çalışması. Aşama 8'in kodu 27, Aşama 9'unki 18 dakika sürdü; burada yeni migration'ın denemesi de var.

| Adım | Sonunda ne çalışır | Süre |
|---|---|---|
| 1. Kayıt | Her günün hedefi saklanır, günler okunur | 8-12 dk |
| 2. Ekran | Tarla sekmesi | 10-16 dk |
| 3. Kapanış | README, ekran görüntüsü, paket | 7-12 dk |

## Adım 1: Kayıt

- `0008_tarla.sql`: `days` tablosu, her satırda gün ve o günün hedefi. Migration, oturumu ya da görevi olan eski günlere şimdiki hedefi yazar.
- **Hedefin kuralı:** bugün ayarı izler, biten gün son hedefiyle kalır. `Snapshot::load` bugünün satırını yazar ya da günceller. O, her değişiklikten sonra yeniden okunduğu için ayar değişince de çalışır; Bugün ile Tarla aynı başağı gösterir.
- `db/farm.rs`: gün gün puan, hedef, odak süresi ve görevler. Puan `points_today` ile aynı iki toplamdır. Yalnızca sekme açıkken okunur (`Change::ShowFarm`, `ShowAll` gibi). `field` adı kullanılmaz, o özel alanlarındır.
- `farm.rs`: günlerin aylara dizilmesi. İlk sıra bu ay, son sıra verinin başladığı aydır.

**Tuzaklar**
- `daily_goal` ayarda hiç yazılı olmayabilir; migration o zaman 100 alır.
- Ayara elle 0 yazılmışsa `days`'in denetimi bütün okumayı durdurur. `challenge::pick` gibi en az 1 alınır.
- Gece yarısını aşan tur başladığı günündür: dünün başağı gece 00.10'da da büyüyebilir ve dünün hedefiyle ölçülür.

**Test:** günlerin aylara dizilmesi (tek gün, ay sonu, 29 Şubat, yıl geçişi).

## Adım 2: Ekran

- `screens/farm.rs`: solda ayın adı, yanında toprak üstünde başaklar, altında gün sayıları. Gelecek günler ve verinin başladığı günden öncesi yalnızca sayıdır.
- Altta seçili gün: `14 Nisan Çarşamba`, `84 puan, hedef 100`, `1 sa 24 dk odak`, `2/3 görev tamam`. Sekme bugün seçili açılır.
- `←` `→` günü, `↑` `↓` ayı değiştirir.
- Durum çubuğu: `Bu ay 5 dolu başak`, `Toplam 41 dolu başak`.

**Tuzaklar**
- Bir başak 278 küçük karedir, bir yıl 100 bini geçer. Yalnızca görünen aylar çizilir (`uniform_list`) ve bir yıllık uydurma veriyle akıcılığına bakılır.
- `Shell::status` tanımadığı ekranda Bugün'ün durumunu yazar, Tarla'nınki eklenmelidir.
- Fosfor'un görünümü beğenildi: var olan ekranlar değişmez, yeni ekran `theme::Roles` ile çizilir.

**Tamam sayılır:** tur bitince ve görev tamamlanınca Tarla'daki bugün ile Bugün'deki başak aynıdır; hedef değişince geçmiş günler aynı kalır; üç temada taşma olmaz.

## Adım 3: Kapanış

1. README: Tarla bölümü ve ekran görüntüsü, kısayol tablosunda `⌘7` ve `⌘8`, yol haritasında işaret.
2. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
3. **Yeni migration var:** önce yedeğin kopyasında programın kendisiyle denenir, tablo özetleri karşılaştırılır, sonra [Paketleme](#paketleme-her-yeni-pakette).
4. Paketten sonra [Kurallar](#kurallar)'daki migration aralığı 0001-0008 olur.

## Aşama 10'da yapılmayacaklar

- Üst üste gün sayacı, grafik ve haftalık toplam (Aşama 17), günü sonradan düzeltme.

---

## Sonraki aşamalar: bilinenler ve sorulacaklar

Sorular o aşamaya gelince sorulur, şimdi yanıt gerekmez.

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

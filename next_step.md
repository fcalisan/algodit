# Sıradaki adım: Aşama 11'i (Odak karnesi) paketlemek

**Buradan başla:** Aşama 11'in kodu ve README'si bitti, denemeleri geçti. Kalan: [Adım 3](#adım-3-kapanış)'ün 3. ve 4. maddesi, yani paket. Sonra Aşama 12'nin (Pencereler) planı bu dosyaya yazılır ve Fatih'e sorulur. [Aşama sırası](#aşamalar) ve [Aşama 11'in 4 kararı](#aşama-11-4-karar) 29 Aralık 2026'da onaylandı.

**Durum (29 Aralık 2026):** Aşama 1-10 bitti ve paketli (`b5b0f49`). Fatih pakete baktı ve onayladı. Depo herkese açık: `github.com/fcalisan/algodit`. Göndermeden önce sorulur. Aşama 7'den öğrenilenler: `git show bc11890:next_step.md`. Aşama 8'in kararları ve adımları: `git show ada37a1:next_step.md`, Aşama 10'unkiler: `git show b5b0f49:next_step.md`.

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

## Aşama 11: 4 karar

Claude önerdi, Fatih 29 Aralık'ta onayladı.

| Soru | Seçilen | Artısı | Eksisi |
|---|---|---|---|
| Karne nerede durur? | Odak sekmesinde, molada dakika alanının yerinde | Tur bitince zaten oraya bakılır, yeni pencere açılmaz | Mola boyunca dakika alanı görünmez, kalan süreyi yalnızca sayaç gösterir |
| Ne kadar kalır? | Sonraki tur başlayana ya da gün dönene kadar; iş bitip sayaç boşa düşse de | Molada bilgisayar başında olmayan da görür | Boş Odak ekranındaki başağın yerine geçer |
| Hangi süreyi gösterir? | Yalnızca biten turu | Kısa ve net: "bu 25 dakika nereye gitti" | İşin bugünkü toplamını göstermez, o Aşama 17'ye kalır |
| Site ve proje görünür mü? | Programa tıklayınca, Aktivite'deki ayrıntı penceresinde | Karne kısa kalır, pencere hazır | Hangi sitede olduğun bir tık uzaktadır |

Yerleşimin öteki yolu Aktivite'de **Son tur** düğmesidir: Odak hiç değişmez, ama karneyi görmek için sekme değiştirmek gerekir.

Molada Odak sekmesi (süreler uydurma):

```text
Giriş ekranını düzelt                          Mola
┌──────────────────────────────────────────────────┐
│  045              [başak]                 04:12   │
│  25 dk odağın 21 dakikası seçtiğin programlarda   │
│  Kod Editörü   16 dk  ████████████████            │
│  Tarayıcı       5 dk  █████                       │
│  Sayılmayan     4 dk  ████                        │
└──────────────────────────────────────────────────┘
        [Şimdilik bırak] [-5 dk] [+5 dk] [Molayı atla]
```

## Aşama 11 için ölçülenler

Koda bakıldı, kod değiştirilmedi.

- Oturumun yalnızca başlangıcı, bitişi ve toplam süresi var. Duraklatma ve programın kapalı kaldığı süre de `started_at` ile `ended_at` arasında kalır; araları bilinmeden karne yanlış çıkar.
- Aralıklar (`activity_spans`) yalnızca seçilen programları tutar. Gerisi üç şeydir ve birbirinden ayrılamaz: seçilmeyen program, Algodit'in kendisi, 5 dakikayı aşan boşluk. Bu yüzden satırın adı "öteki programlar" değil **Sayılmayan**'dır.
- Süren aralık 5 saniyede bir bakılıp 15 saniyede bir yazılır ve oturumdan ayrı yoldan gider. Tur biter bitmez okunan karne son 20 saniyeye kadar eksik kalabilir.
- Tur üç yolla biter: mola başlar, "İş bitti mi?" sorulur ya da iş bırakılır. Son ikisinden sonra `Model::active` boşalabilir. Karne `active`'e bağlı olamaz; faz değişince pencereler kapandığı için pencere de olamaz.
- Yer: en küçük pencerede (900×600) dakika alanına 230 piksel kalır. Bir özet satırı ile 36 piksellik 5 satır 216 piksel tutar; fazlası kaydırılır.

**Süre:** 25-40 dakika Claude çalışması. Aşama 8'in kodu 27, Aşama 9'unki 18 dakika sürdü; burada yeni migration'ın denemesi de var.

| Adım | Sonunda ne çalışır | Süre |
|---|---|---|
| 1. Kayıt | Turda gerçekten çalışılan aralıklar saklanır, karne hesaplanır | 9-14 dk |
| 2. Ekran | Molada karne görünür | 9-14 dk |
| 3. Kapanış | README, ekran görüntüsü, paket | 7-12 dk |

## Adım 1: Kayıt

- `0009_karne.sql`: `focus_runs` tablosu; oturum, başlangıç, bitiş. Duraklatmadan duraklatmaya kadar olan her çalışma bir satırdır. `activity_spans` gibi oturum ve başlangıç tektir, süren satır yazıldıkça uzar.
- Saati program verir, veritabanı değil: aralıklar da öyle yazılır, bağlantı gecikse de ikisi aynı saattedir. `Active` süren çalışmanın başını tutar; `SaveSession` ve `FinishSession` onu taşır.
- `report.rs` (`core`): çalışmalar ile aralıkların kesişimi, program program toplam ve **Sayılmayan**. Kesme SQL'de değil burada yapılır, çünkü test yalnızca saf hesaba yazılır.
- `db/focus.rs`: bugün biten son oturumun çalışmaları ve onlara değen aralıklar okunur. 1 dakikadan kısa tur atlanır.
- **Karne saklanmaz, her seferinde hesaplanır.** Saklansaydı Aktivite'deki **Kayıtları sil** programın süresini karnede bırakırdı.

**Tuzaklar**
- Duraklatılmışken **Bitir**'e basılırsa son çalışma uzamamalıdır.
- Program çökerse son çalışma en son kayıtta (15 saniye) biter; geri gelince yeni satır başlar.
- Uyku çalışmanın içinde kalır ama iki yerde de sayılmaz: odak süresi uykuda ilerlemez, aralık uykuda bölünür. Toplam her zaman `elapsed_secs`'tir, çalışmaların boyu değildir.
- Saat farkı yüzünden programların toplamı odak süresini birkaç saniye geçebilir; **Sayılmayan** eksiye düşmez.
- Eski turların duraklatması saklanmadığı için karneleri olmaz. Karne yalnızca bugünün son turunu gösterdiğinden ekranda ayrıca yazılmaz.

**Test:** duraklatmanın aralığı bölmesi, turun başını ve sonunu aşan aralık, gece yarısında bölünen aralık, hiç kayıt olmaması, toplamın odak süresini geçmemesi.

## Adım 2: Ekran

- Karne molada ve mola bitip beklerken dakika alanının yerinde, sayaç boştayken başağın yerinde durur. Tur sürerken Odak ekranı bugünkü gibidir.
- Satırlar Aktivite'deki `time_row` ile çizilir. **Sayılmayan** en alttadır, soluk yazılır ve tıklanmaz.
- Tur bitince öndeki programa hemen bakılır ve aralık yazılır. Karne hem oturum hem aralık yazılınca yeniden okunur; ilk anda eksikse kendiliğinden düzelir.

**Boş durumlar**
- Hiç program seçili değilse: `Karne için Aktivite sekmesindeki Programlar düğmesiyle program seç.`
- Seçili programların hiçbiri öne gelmediyse: `Bu turda seçtiğin programlardan hiçbiri öne gelmedi.`

**Tuzaklar**
- Ayrıntı penceresi (`Kind::AppTime`) süreyi Aktivite'nin seçili gününden okur; karneden açılınca turun süresini göstermelidir. **Kayıtları sil** orada da bütün günleri siler, düğme karnede görünmez.
- Son 5 dakikada boşta kalındıysa takip süreyi geri alır, karne sonradan kısalabilir. Doğrusu budur.
- Fosfor'un görünümü beğenildi: tur sürerken hiçbir şey değişmez.
- Sürücüyle denemede öndeki gerçek program da kaydedilir. Uydurma program kimlikleri ve uydurma aralıklar kullanılır, görüntüler depoda herkese açıktır.

**Tamam sayılır:** duraklatılan sürede açılan program karnede yoktur; programlar ile **Sayılmayan**'ın toplamı odak süresine eşittir; iş bitince, bırakılınca ve program kapanıp açılınca karne durur; üç temada taşma olmaz.

## Adım 3: Kapanış

1. README: Odak karnesi bölümü ve ekran görüntüsü, **Ne kaydedilir** cümlesine tur aralıkları, yol haritasında işaret.
2. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
3. **Yeni migration var:** önce yedeğin kopyasında programın kendisiyle denenir, tablo özetleri karşılaştırılır, sonra [Paketleme](#paketleme-her-yeni-pakette).
4. Paketten sonra [Kurallar](#kurallar)'daki migration aralığı 0001-0009 olur.

## Aşama 11'de yapılmayacaklar

- Turlara not ya da puan vermek, geçmiş turların listesi, günlük ve haftalık odak dağılımı (Aşama 17), bildirimde karne.

---

## Sonraki aşamalar: bilinenler ve sorulacaklar

Sorular o aşamaya gelince sorulur, şimdi yanıt gerekmez.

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
3. `cd crates/app && cargo packager --release`. Paketleyici programı sürücüsüz yeniden derler. Fatih'in ayarı Claude'un `dist` klasörünü okumasını engeller: Claude `target/release/algodit`'e bakar, imzayı Fatih `codesign --verify --deep --strict dist/Algodit.app` ile doğrular.
4. Fatih açar, Erişilebilirlik ve Otomasyon izinlerini gerekirse yeniler.
5. Değişen ekranlara bakar. Görünüşte son söz Fatih'in.

## Kurallar

- **Gerçek veritabanı:** yeni migration varsa yedeğin kopyasında programın kendisiyle denenir, tablo özetleri karşılaştırılır, Fatih'e haber verilir. Program o sırada kendi Aktivite kaydını yazar: `activity_spans`'ta deneme saatinde başlayan yeni satır beklenir, eski satırlar aynı kalmalıdır.
- **Deneme** yalnızca geçici veritabanı ve geçici `HOME` ile yapılır. Fatih'in gerçek pencere başlıkları ve adresleri ekrana ya da dosyaya yazdırılmaz.
- Sürücüde `⌘C`, `⌘X`, `⌘V`, **Kopyala** düğmesi ve `foreground on` kullanılmaz: Fatih'in panosuna ve ekranına dokunur.
- **Uygulanan migration değiştirilmez** (0001-0008; hepsi gerçek veride). `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

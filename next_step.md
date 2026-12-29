# Sıradaki adım: Aşama 12 (Pencereler)

**Buradan başla:** Aşama 12'nin kodu, denemesi ve README'si 29 Aralık 2026'da bitti (Adım 1-3 ve Adım 4'ün 1-3. maddeleri). Sıradaki iş: [Paketleme](#paketleme-her-yeni-pakette), sonra Fatih'in [paket denemesi](#aşama-12-paket-denemesi-fatih).

**Durum (29 Aralık 2026):** Aşama 1-11 paketli ve GitHub'da (`d02ae0b`). Aşama 1-10'un paketini Fatih gördü ve onayladı, **Aşama 11'in paket denemesi bekliyor**. Depo herkese açık: `github.com/fcalisan/algodit`. Göndermeden önce sorulur. Önceki aşamaların kararları ve adımları: Aşama 7 `git show bc11890:next_step.md`, Aşama 8 `git show ada37a1:next_step.md`, Aşama 10 `git show b5b0f49:next_step.md`, Aşama 11 `git show d02ae0b:next_step.md`.

**Aşama 11'den açık kalan: paket denemesi (Fatih, 4 dakika)**
1. Aktivite → **Programlar**'da seçili iki program kullanılır (A ve B). `Deneme 2dk` işi başlatılır, 1 dakika A'da kalınır.
2. Tur duraklatılır, B açılır, 30 saniye beklenir. Tur sürdürülür, bitene kadar A'da kalınır.
3. Doğruysa karnede A 1-2 dakika görünür, B hiç görünmez, sayılar en geç 5 saniyede oturur.
4. Doğru çıkınca deneme kümesindeki (port 55433) `k11`, `k11_*` ve `paket11` veritabanları silinir. Silme onayı bu şartla verildi; o zamana kadar dururlar.
5. Aşama 12 önce paketlenirse deneme onun paketinde yapılır.

## Aşama 12 paket denemesi (Fatih)

Sürücüde denenemeyenler, 5 dakika:
1. İki iş aç. Birinin **Süre** kutusuna yaz, `Enter`'a basmadan öteki pencereye tıkla: yazdığın düzelip kaydedilmeli.
2. İş penceresini küçült (Dock'a iner), sonra Board'da aynı işe çift tıkla: geri gelmeli.
3. macOS'un pencere değiştirme kısayoluyla pencereler arasında geç.
4. Varsa ikinci ekranda bir iş aç: açtığın pencerenin ekranında çıkmalı.
5. İş penceresinin notunda `⌘C` ve `⌘V` dene.
6. Birkaç pencere daha aç: her biri öncekinin biraz sağ altında çıkmalı. Sayaç işlerken nota yaz: takılma olmamalı.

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

## Aşama 12: 4 karar

Claude önerdi, Fatih 29 Aralık'ta onayladı.

| Soru | Seçilen | Artısı | Eksisi |
|---|---|---|---|
| Sekme mi, ayrı pencere mi? | Ayrı pencere | İki iş yan yana, ya da iş notu tarayıcının yanında durur | Çok açılınca ekran dağılır, her biri ayrı kapatılır |
| Hangileri ayrılır? | İş, fikir ve proje özellikleri | Kasa'nın 5 dakikalık kilidine ve korumalı kopyalamasına dokunulmaz | Kasa kaydı büyüyüp küçülmez |
| Ana pencere kapanınca ne olur? | Açık kalırlar | Yalnızca bir işin notu ekranda tutulabilir | Ana pencereyi kapatmak ekranı boşaltmaz |
| **Başla**'ya basınca iş penceresi ne olur? | Açık kalır, ana pencere Odak'a geçer | Not, sayacın yanında durur | Bugün kendisi kapanıyor, artık elle kapatılır |

Birinci sorunun öteki yolu sekmedir: ana pencerenin içinde kalır, derli topludur, ama iki işi yan yana göstermez.

**Sorulmadan böyle yapılacaklar**
- Zaten açık olan iş yeniden açılırsa penceresi öne gelir, ikincisi açılmaz.
- Pencerenin boyutu iş, fikir ve proje için ayrı ayrı hatırlanır, yeri hatırlanmaz: yeni pencere öncekinin biraz sağ altında açılır. Program açılınca eski pencereler geri gelmez.
- `Esc` ve `⌘W` yalnızca öndeki pencereyi kapatır. `⌘1`-`⌘8`, `⌘N` ve `⌘O` iş penceresindeyken ana pencereyi öne getirir ve orada çalışır.
- Silme onayı sorulduğu pencerede çıkar. Eski not "ana pencerede kalır" diyordu; iş penceresinde **Sil**'e basınca başka pencereye bakmak gerekirdi.
- **İşe bağla** araması fikrin kendi penceresinde açılır. Aynı anda tek arama vardır: biri açılınca öteki kapanır.
- Kasa kaydı, `⌘O` araması, yeni proje ve Aktivite'nin pencereleri bugünkü gibi ana pencerenin içindedir.

## Aşama 12 için ölçülenler

Koda bakıldı, kod değiştirilmedi.

- **Tek ayrıntı okunuyor:** `Extra.shown`, `Snapshot.detail` ve `Snapshot.idea` birer tanedir. Proje özellikleri de Board'da açık olan projeyi (`Snapshot.board`) gösterir; Board'da başka projeye geçilince içi boş kalırdı.
- **Bütün pencereler `Shell`'in içinde:** `overlay.rs`, `detail.rs`, `project.rs`, `note_images.rs` ve `ideas.rs`'in pencere kısmı, toplam 2100 satır kadar. İşin çoğu bunları kendi görünümüne taşımaktır.
- **Kısayollar geneldir** ve ana pencerede çalışır. Hızlı yakalama penceresi onları tek tek yutuyor ve listesinde `ShowFarm` yok: yakalama açıkken `⌘7` arkadaki ana pencerenin sekmesini değiştirir (koddan okundu, denenmedi). İki pencere de ortak bir çözüm kullanır, bu da düzelir.
- **Yeni migration yok.** Ayarlar anahtar-değer olarak durur, boyutlar oraya yazılır.
- `square_corners` ana pencereyi zaten kenarlıksız, boyutlanabilir ve küçültülebilir yapıyor; iş penceresi aynısını kullanır. İkinci pencerede de çalıştığı denenmedi.
- Pencere arkaya geçince kutu bırakılmış sayılır (`gpui` 0.3.0, `window.rs`). Arka plan sürücüsünde bu olmaz.
- Sürücü birden çok pencereyi `windows` ve `target` komutlarıyla sürer. Aynı adlı iki pencere numarasıyla seçilir.
- Sayaç işlerken model her saniye haber verir, açık her pencere yeniden çizilir. Her değişiklikte açık her işin ayrıntısı da yeniden okunur.

**Süre:** Adım 1 için 5-10 dakika Claude çalışması. Gerisi için ilk tahmin 35-55 dakika, Adım 1'den sonra kesinleşir. Karşılaştırma: Aşama 8'in kodu 27, Aşama 9'unki 18 dakika sürdü; ikisinde de bu kadar kod taşınmadı.

| Adım | Sonunda ne çalışır | Süre |
|---|---|---|
| 1. Pencere denemesi | Tek iş gerçek bir pencerede açılır | 5-10 dk |
| 2. Ayırma | Görünüş aynı; birden çok ayrıntı birlikte okunur | 15-20 dk |
| 3. Pencereler | İş, fikir ve proje kendi penceresinde, birkaçı birlikte | 12-20 dk |
| 4. Kapanış | README, ekran görüntüleri, paket | 8-15 dk |

## Adım 1: Pencere denemesi (bitti)

En küçük hâliyle bir iş ikinci bir pencerede açılır. Kod atılabilir.

- Büyütme, küçültme, kenardan boyutlandırma, Dock'a inip geri gelme.
- Açılan listeler (`dropdown`) küçük pencerede kesiliyor mu?
- İki pencere açıkken klavye doğru pencereye gidiyor mu?
- macOS'un pencereler arası geçiş kısayolu yalnızca Fatih'in elle denemesiyle kesinleşir.

Çalışmayan bir şey çıkarsa burada durulur ve Fatih'e sorulur; öteki yol sekmedir.

## Adım 2: Ayırma (bitti)

- `Overlay` ve pencere çizimleri `Shell`'den çıkıp kendi görünümü (`Entity`) olur. Ana pencere kısa pencereler ve Kasa için aynı türü içinde taşır, iş penceresi onu tek başına taşır.
- `Change::Show` tek ayrıntı yerine açık olanların listesini alır, `Snapshot` hepsini getirir. Proje özellikleri Board'dan bağımsız okunur.
- `Model::held` tek yazı tutar; iki işin **Tekrar** kutusu birbirinin yazdığını silmesin diye kutunun anahtarıyla tutulur.
- Bu adımın sonunda program bugünkü gibi görünür ve davranır. Üç temanın görüntüleri öncekilerle karşılaştırılır.

## Adım 3: Pencereler (bitti)

- `platform/window.rs`: açık pencerelerin listesi; aynı iş için öne getirme, yeni pencereyi kaydırarak açma, en küçük boyut.
- Başlık çubuğu ana pencereninkiyle aynıdır (küçült, büyüt, kapat, sürükle), yalnızca ad işin adıdır.
- Kapanırken yazılmakta olan her şey kaydedilir: kapatma düğmesi, `Esc`, `⌘W` ve programdan çıkış aynı yoldan geçer.

**Tuzaklar**
- **Başka yerde silinen ya da işe çevrilen:** iş, fikir ya da projesi silinince penceresi kapanır. "Henüz okunmadı" ile "silindi" ayrılmalıdır, yoksa pencere açılırken kapanır.
- **Tema değişimi:** not editörünün renkleri yalnızca açılırken veriliyor. Bugün Ayarlar'a geçince pencere kapandığı için görünmüyor; açık kalınca eski renkte kalır. `EditorView::set_theme` çağrılır.
- **"İş bitti mi?"** iş penceresinin arkasında kalabilir. Bildirim gelir, ana pencere kendiliğinden öne atlamaz: yazı yazarken klavyeyi alırdı.
- **Ana pencere kapanınca** Kasa kilitlenir (`on_window_closed`). Öteki pencereler kapanınca kilitlenmez.
- **Süren iş** penceresinden de silinemez; **Başla** başka iş sürerken kapalıdır.

## Adım 4: Kapanış (paket kaldı)

1. README: pencereler, kısayol tablosu, yol haritasında işaret. `detay.png` yenilenir, yan yana duran pencereler için bir görüntü eklenir.
2. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
3. On iş penceresi açıkken, sayaç işlerken kare başına işlemci süresi ölçülür. Sınır 16,7 ms.
4. [Paketleme](#paketleme-her-yeni-pakette).

**Fatih'in elle deneyecekleri** (sürücüde olmaz): kutuya yazıp başka pencereye tıklayınca kaydediliyor mu, macOS kısayoluyla pencere değiştirme, iki ekranda açılma, `⌘C` ve `⌘V`.

**Tamam sayılır:** iki iş ve bir fikir yan yana açık durur, üçüne de yazılan kaydedilir; biri büyütülüp küçültülür ve program yeniden açılınca boyutu aynıdır; açık işi Board'dan silince penceresi kapanır; açık pencere varken tema değişince not yeni renge geçer; üç temada en küçük boyutta taşma olmaz.

## Aşama 12'de yapılmayacaklar

- Sekmeler, pencerelerin yerini hatırlamak, program açılınca pencereleri geri getirmek, pencere listesi menüsü, Kasa kaydını ayrı pencerede açmak.

---

## Sonraki aşamalar: bilinenler ve sorulacaklar

Sorular o aşamaya gelince sorulur, şimdi yanıt gerekmez.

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
- **Yayımlanan migration değiştirilmez** (0001-0009). 0001-0008 gerçek veridedir; 0009 pakettedir, Fatih yeni paketi ilk açtığında uygulanır. `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

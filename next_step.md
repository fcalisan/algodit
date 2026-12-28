# Sıradaki adım: Aşama 7, Temalar

**Buradan başla:** Fatih önce [3 kararı](#3-karar) onaylar ya da değiştirir. Sonra [Adım 1](#adım-1-tema-seçimi).

**Durum (28 Aralık 2026):** Aşama 1-6 bitti. `dist/Algodit.app` `7bbc7ed` koduyla paketlendi, sonrasında kod değişmedi. Aşama 7 için kod yazılmadı. Hiçbir şey push edilmedi. Aşama 6'nın planı ve ölçümleri: `git show 3b5faaf:next_step.md`.

**Süre:** toplam 55-95 dakika Claude çalışması. Önceki aşamaların adımları 14-30 dakika sürdü, tahmin ona göre. Fatih'in bakıp beğenme zamanı buna dahil değil.

| Adım | Sonunda ne çalışır | Süre |
|---|---|---|
| 1. Tema seçimi | Ayarlar'da tema seçilir, program kapanmadan değişir; Klasik Mac yalnızca renkleriyle gelir | 15-25 dk |
| 2. Klasik Mac biçimi | Çizgili başlık çubuğu, ince siyah kenarlar | 15-25 dk |
| 3. Fosfor terminal | Koyu zemin, altın ve zümrüt, eş aralıklı yazı | 15-25 dk |
| 4. Kapanış | README, ekran görüntüleri, paket | 10-20 dk |

Her adım çalışan bir programla biter ve ayrı commit olur. README aynı commit'te güncellenir. **Adım 2'den sonra durulabilir.**

## Fatih ne istemişti

README'deki yol haritasından:

> - **Klasik Mac:** ince siyah çizgiler, çizgili başlık çubuğu, kâğıt beyazı
> - **Fosfor terminal:** koyu zemin, altın ve zümrüt, eş aralıklı yazı

## 3 karar

Fatih bilgisayar başında değilken Claude seçti. **Fatih henüz onaylamadı**, kod yazılmadan önce sorulur.

| Soru | Seçilen | Artısı | Eksisi |
|---|---|---|---|
| Hangisi önce? | Klasik Mac | Açık zeminli, şimdiki ekranlara yakın; tema altyapısı daha az riskle kurulur | Asıl istenen koyu temaysa o sona kalır |
| Yazı tipi? | Klasik Mac'te Arimo, Fosfor'da Menlo | İkisi de programda kullanılıyor, yeni lisans ve dosya gerekmez | Klasik Mac'in özgün yazısına (Chicago) benzemez |
| Ne zaman değişsin? | Seçince hemen | Denemesi kolay | Açık not editörü eski renkte kalabilir, aşağıda |

Chicago Apple'ındır, programa konamaz ve bu Mac'te kurulu değil. Benzeri istenirse lisansına ve `ğ ş ı İ` harflerine önce bakılır.

## 28 Aralık'ta ölçülenler

Koda bakıldı, hiçbir şey değiştirilmedi.

- Tek tema var ve koda gömülü: `theme/mod.rs` içinde `WIN95`. `install` onu açılışta bir kez yükler.
- Ekranlar rengi `cx.skin()` ile okur, ham renk yok. Renk değişimi için ekranlara dokunmak gerekmez.
- Kabartmanın bütün biçimleri `components/bevel.rs` içinde. 11 ekran ve 6 bileşen dosyası onları çağırır; hepsi yalnızca `&Roles` verir. Biçim ayrımı `Bevel`'in içinde yapılırsa çağıranlar değişmez.
- Ayarlar tabloda anahtar-değer durur (`db/settings.rs`) ve eksik alan varsayılanı alır. **Tema için migration gerekmez.**
- Ayarlar ekranının altında 900×600 pencerede yaklaşık 80 piksel boş: tek satırlık bir kutu sığar.

## Adım 1: Tema seçimi

- `Settings`'e `theme` alanı eklenir. Bilinmeyen ad Windows 95 sayılır, program açılmazlık etmez.
- `themes/mac.json` yazılır. Her tema dosyası biçimini de söyler (`"style"`), `Bevel` ona bakar.
- `install` ikiye ayrılır: yazı tipleri bir kez, tema her değişimde yüklenir. Değişince bütün pencereler yeniden çizilir, hızlı fikir penceresi de.
- Ayarlar'ın altına **Tema** kutusu.

**Tuzaklar**
- **Başlık rengi başka işlerde de kullanılıyor.** `title_from` ve `title_to` şunları da boyar: hedef sütunun başlığı (`board.rs`), odak ekranındaki simgenin sapı (`focus.rs`), notlardaki bağlantı, seçili yazı, odak çerçevesi ve sürükleme çizgisi. Klasik Mac'in başlığı beyazdır; bunlar da beyaz olup kaybolur. Önce ayrı bir vurgu rolü açılır, Windows 95'te aynı değerleri alır.
- Kit'in giriş kutusu renklerini kendi temasından alır; `install` bunların yalnızca birkaçını yazar. Kalanları koyu zeminde ayrıca bakılır.
- Not editörü renklerini açılırken alır (`overlay.rs`, `note_view`). Ayarlar'dayken açık not olmadığı için sorun beklenmiyor, denenir.

**Tamam sayılır:** Windows 95'in 10 ekran görüntüsü öncekilerle aynı kalır. Tema değişince program kapanmadan renkler değişir ve yeniden açılınca seçim durur.

**Test:** her tema dosyası okunur (şimdiki `tema_dosyasi_okunur` testi genişler). Ekran için test yazılmaz.

**README:** temanın nereden seçildiği, yeni temanın nasıl eklendiği.

## Adım 2: Klasik Mac biçimi

- Başlık çubuğu: beyaz zemin, yatay siyah çizgiler, ortada başlık, solda kapatma kutusu.
- Düğme ve kutular: tek piksel siyah kenar. Varsayılan düğmenin çevresinde kalın ikinci çerçeve.
- Sekmeler, durum çubuğu ve dakika kareleri aynı çizgiyle.
- Kırmızı gösterge kâğıt beyazı zeminde siyah rakama döner; renk zaten rolden gelir.

**Tamam sayılır:** 10 ekran 900×600'de taşma olmadan görünür. Seçili satır, kapalı düğme ve klavye odağı ayırt edilir. Son sözü Fatih görüntülere bakıp söyler.

## Adım 3: Fosfor terminal

- `themes/fosfor.json`: koyu zemin, altın yazı, zümrüt vurgu, Menlo.
- Kabartma yok, tek renk ince çerçeve.
- Eş aralıklı yazı daha geniştir. Dar yerler taşabilir: sekmeler, Board kartları, iş detayının sağ sütunu.
- Sekiz kategori rengi ve başaktaki boş taneler koyu zeminde ayrıca seçilir.
- Yazı ile zemin arasındaki karşıtlık hesaplanır: normal yazıda en az 4,5.

**Tamam sayılır:** Adım 2'dekiyle aynı, artı karşıtlık sayıları.

## Adım 4: Kapanış

1. README: her temadan bir ekran görüntüsü (uydurma verilerle), yol haritasında işaret. README'deki "başlığı lacivert olan sütun" sözü temaya bağlı, düzeltilir.
2. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
3. Gerçek veritabanının yedeği. Bu aşamada yeni migration beklenmiyor.
4. Paket: `pgrep -fl Algodit.app` boşsa `cd crates/app && cargo packager --release`. **İzinler düşebilir**, Fatih Erişilebilirlik ve Otomasyon'u yeniler.
5. Yol haritasında madde kalmıyor. Sonrası Fatih'e sorulur.

---

## Değişmeyen kurallar

- **Gerçek veritabanı:** paketten önce yedek alınır. Yeni migration varsa yedeğin kopyasında programın kendisiyle denenir, tablo özetleri karşılaştırılır, Fatih'e haber verilir. Araçlar: `/Users/Shared/DBngin/postgresql/19.0_arm/bin/`. Yer: `~/Library/Application Support/Algodit/yedek-<tarih>-asama7-oncesi.dump`. Resimler yedeğe girmez, `resimler` klasörü ayrıca kopyalanır.
- **Uygulanan migration değiştirilmez** (0001-0006, hepsi gerçek veride). `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- **Deneme** yalnızca geçici veritabanı ve geçici `HOME` ile yapılır. Fatih'in gerçek pencere başlıkları ve adresleri ekrana ya da dosyaya yazdırılmaz.
- Sürücüde `⌘C`, `⌘X`, `⌘V`, **Kopyala** düğmesi ve `foreground on` kullanılmaz: Fatih'in panosuna ve ekranına dokunur.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

## Bu aşamada yapılmayacaklar

- Fatih'in kendi temasını yazacağı ekran, tema dosyasını dışarıdan okumak, sisteme göre kendiliğinden koyu tema.
- Yeni simge ya da menü çubuğu simgesi.

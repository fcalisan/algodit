# Sıradaki adım: Aşama 7'yi paketlemek

**Buradan başla:** Fatih açık olan Algodit'i kapatır (`⌘Q`), sonra [Paketleme](#paketleme) yapılır.

**Durum (29 Aralık 2026):** Aşama 7'nin kodu bitti ve commit edildi. Klasik Mac 29 Aralık'ta baştan çizildi, çünkü Fatih ilk halini beğenmedi; Fosfor'a dokunulmadı. `dist/Algodit.app` hâlâ `7bbc7ed` kodunda, temalar içinde yok. Hiçbir şey push edilmedi. Aşama 7'nin planı: `git show 1371213:next_step.md`.

| Adım | Durum |
|---|---|
| 1. Tema seçimi | Bitti |
| 2. Klasik Mac biçimi | Bitti, 29 Aralık'ta yenilendi |
| 3. Fosfor terminal | Bitti |
| 4. Kapanış | README bitti, **paket bekliyor** |

## Paketleme

1. `pgrep -fl Algodit.app` boş olmalı. Doluysa Fatih kapatır.
2. Gerçek veritabanı yedeklenir: `~/Library/Application Support/Algodit/yedek-<tarih>-asama7-oncesi.dump`. Araçlar: `/Users/Shared/DBngin/postgresql/19.0_arm/bin/`. Resimler yedeğe girmez, `resimler` klasörü ayrıca kopyalanır. Yeni migration yok.
3. `cd crates/app && cargo packager --release`
4. Fatih açar, Erişilebilirlik ve Otomasyon izinlerini gerekirse yeniler.
5. Ayarlar'dan üç temaya da bakar. Görünüşte son söz Fatih'in.

## Aşama 7'de öğrenilenler

- **Biçim ayrımı `theme::Style`'dadır** ve yalnızca `components/` okur. Ekranlar `Bevel`, `list_heading` ve `title_bar` çağırır, temayı bilmez.
- **Klasik Mac'in çizimleri `components/mac.rs` içindedir.** İlk hali Windows 95 düzeninin siyah çizgiyle yeniden çizilmişiydi ve tel taslak gibi duruyordu. Farkı yaratan yazı tipi, menü çubuğu ve gri ayırıcı çizgiler oldu.
- **Krungthep, Chicago'dur:** macOS'un içindedir, Türkçe harfleri tamdır, tek kalınlığı vardır. Bu yüzden kalın yazı `font_weight` ile değil `strong(skin)` ile istenir. Notlar Helvetica'dır, çünkü Geneva'nın kalını ve eğiği yoktur.
- **Geneva `fi`'yi birleştirir** ve `i`'nin noktası kaybolur; `plain(skin)` bunu Klasik Mac'te kapatır.
- **Başlık rengi vurgu rengi değildir.** Hedef sütun, sürükleme çizgisi ve odak çerçevesi `accent` rollerini kullanır; yoksa Klasik Mac'te beyaz üstüne beyaz kalırlar.
- **Kit'in kipi renklerden önce değişir** (`Theme::change`), çünkü kip değişince kit bütün renklerini baştan yükler. Kip, zeminin parlaklığından seçilir.
- **Tema `Report::Loaded` ile uygulanmaz.** Eski bir okuma yeni seçimi bir an geri alabilir; yalnızca bağlanınca ve kaydedince uygulanır.
- **Karşıtlık (Fosfor):** normal yazıda en düşük 5,0, notta seçili yazıda 5,4, sekiz kategori renginde en düşük 5,4.
- **Bilinen sınır:** tema veritabanında durur. Bağlanana kadar ve "Veritabanına ulaşılamıyor" ekranında pencere Windows 95 görünür.
- **Sürücünün `appearance` komutu sistemi taklit etmez**, kit'in renklerini doğrudan değiştirir. Program Mac'in açık/koyu görünümünü izlemez.
- **Çok sayıda deneme aynı anda sürülünce** bazıları veritabanına bağlanamadı (`os error 57`). Üçlü dörtlü gruplarda da bir kez oldu; tek açılan programda görülmedi, nedeni bulunmadı.

## Sonrası

Yol haritasında madde kalmadı. Yeni aşama Fatih'e sorulur.

## Kurallar

- **Gerçek veritabanı:** yeni migration varsa yedeğin kopyasında programın kendisiyle denenir, tablo özetleri karşılaştırılır, Fatih'e haber verilir.
- **Deneme** yalnızca geçici veritabanı ve geçici `HOME` ile yapılır. Fatih'in gerçek pencere başlıkları ve adresleri ekrana ya da dosyaya yazdırılmaz.
- Sürücüde `⌘C`, `⌘X`, `⌘V`, **Kopyala** düğmesi ve `foreground on` kullanılmaz: Fatih'in panosuna ve ekranına dokunur.
- **Uygulanan migration değiştirilmez** (0001-0006, hepsi gerçek veride). `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

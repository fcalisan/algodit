# Sıradaki adım: Aşama 7'yi paketlemek

**Buradan başla:** Fatih açık olan Algodit'i kapatır (`⌘Q`), sonra [Paketleme](#paketleme) yapılır.

**Durum (28 Aralık 2026):** Aşama 7'nin kodu bitti ve commit edildi. `dist/Algodit.app` hâlâ `7bbc7ed` kodunda, temalar içinde yok. Hiçbir şey push edilmedi. Aşama 7'nin planı: `git show 1371213:next_step.md`.

| Adım | Durum |
|---|---|
| 1. Tema seçimi | Bitti |
| 2. Klasik Mac biçimi | Bitti |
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
- **Başlık rengi vurgu rengi değildir.** Hedef sütun, sürükleme çizgisi ve odak çerçevesi `accent` rollerini kullanır; yoksa Klasik Mac'te beyaz üstüne beyaz kalırlar.
- **Kit'in kipi renklerden önce değişir** (`Theme::change`), çünkü kip değişince kit bütün renklerini baştan yükler. Kip, zeminin parlaklığından seçilir.
- **Tema `Report::Loaded` ile uygulanmaz.** Eski bir okuma yeni seçimi bir an geri alabilir; yalnızca bağlanınca ve kaydedince uygulanır.
- **Karşıtlık (Fosfor):** normal yazıda en düşük 5,0, sekiz kategori renginde en düşük 5,4.

## Sonrası

Yol haritasında madde kalmadı. Yeni aşama Fatih'e sorulur.

## Kurallar

- **Gerçek veritabanı:** yeni migration varsa yedeğin kopyasında programın kendisiyle denenir, tablo özetleri karşılaştırılır, Fatih'e haber verilir.
- **Deneme** yalnızca geçici veritabanı ve geçici `HOME` ile yapılır. Fatih'in gerçek pencere başlıkları ve adresleri ekrana ya da dosyaya yazdırılmaz.
- Sürücüde `⌘C`, `⌘X`, `⌘V`, **Kopyala** düğmesi ve `foreground on` kullanılmaz: Fatih'in panosuna ve ekranına dokunur.
- **Uygulanan migration değiştirilmez** (0001-0006, hepsi gerçek veride).
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

# Sıradaki adım: Aşama 4, Fikir bulutu ve challenge

**Buradan başla:** Aşama 4 bitti. Sırada Aşama 5 (Kasa: şifreli gizli alan) var, planı henüz yok. Önce Fatih'e kararları sor, sonra bu dosyayı o planla değiştir.

**Durum (28 Aralık 2026):** Aşama 1, 2 ve 3 bitti. Aşama 4'te Adım 1 (Fikirler, `fcf4824`), Adım 2 (Hızlı yakalama, `d2dc73a`), Adım 3 (Günün görevleri, `21a29d4`), Adım 4 (Arama, `d9ecdf7`) ve Adım 5 (Kapanış) bitti. Paket yapıldı (`dist/Algodit.app`). Hiçbir şey push edilmedi.

**Süre:** toplam 45-75 dakika Claude çalışması, kaba tahmin. Fatih'in deneme ve karar zamanı buna dahil değil.

| Adım | Sonunda ne çalışır | Süre |
|---|---|---|
| 1. Fikirler ✓ | Fikir yazılır, notu tutulur, projeye bağlanır, işe çevrilir | 15-25 dk |
| 2. Hızlı yakalama ✓ | Başka programdayken kısayolla fikir yazılır | 10-15 dk |
| 3. Günün görevleri ✓ | Her gün 3 küçük görev, bitince bonus puan | 10-15 dk |
| 4. `⌘O` arama ✓ | İş, fikir ve proje tek kutudan bulunur | 5-10 dk |
| 5. Kapanış ✓ | README, ekran görüntüleri, paket | 5-10 dk |

Her adım çalışan bir programla biter ve ayrı commit olur. İstenirse Adım 2'den sonra durulabilir.

Aşağıdaki iki SQL parçası test veritabanında bir transaction içinde denendi ve geri alındı: tablolar kuruluyor, kurallar tutuyor, fikir işe çevriliyor.

## Fatih ne istemişti

İlk proje tarifinden:

> Fikir bulutu adında bir alanımız olabilir bu alana aklımıza gelen ve sonradan detaylandırılacak işlerimizi veya fikirlerimizi yazabilir, bu fikirleri proje veya yaptığımız işlerle ilişkilendirebiliriz

> Günlük puan hedefi koyulabilir. Örneğin 100 puan hedefi koyulduysa bunu tamamlamak için ufak challenge'lar yapabiliriz

İlk yol haritasındaki karar: `ideas` ve `idea_links` tabloları, her yerden açılan kısayol, tek tıkla işe çevirme, `⌘O` arama, bonus puan.

## 3 karar

Fatih 28 Aralık 2026'da üç öneriyi de seçti.

| Soru | Seçilen | Neden | Başka seçenek |
|---|---|---|---|
| Fikir yazma kısayolu ne olsun? | `⌃⌥F` | Sık kullanılan bir kısayol değil. `⌃⌥Boşluk` macOS'ta klavye dilini değiştirir | Fatih'in seçeceği başka tuş |
| İşe çevrilen fikre ne olsun? | Listeden kalkar; başlığı ve notu işe geçer | Aynı not iki yerde durup ayrışmaz | Fikir "işe çevrildi" diye soluk kalır (ek kolon ister) |
| Görevler nasıl gelsin? | Günde sabit 3 görev, her biri hedefin onda biri kadar bonus | Bir görev başakta bir tane doldurur, gün içinde değişmez | Tek tek gelir: biri bitince, kalan puana göre yenisi çıkar |

İkinci öneride fikrin **işlerle** olan bağları silinir, çünkü iş ile iş arasında bağ yok. Proje bağı kaybolmaz.

Bir de alışkanlık değişti: Fikirler sekmesi `⌘4` oldu, Ayarlar `⌘4`'ten `⌘5`'e kaydı. Fatih istemezse Fikirler `⌘5` olur, Ayarlar `⌘4`'e döner.

---

## Adım 1: Fikirler

**Tablolar:** `crates/core/migrations/0003_fikirler.sql`

```sql
CREATE TABLE ideas (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title      text NOT NULL CHECK (title <> ''),
    body_md    text NOT NULL DEFAULT '',
    created_at timestamptz NOT NULL DEFAULT now()
);

-- Fikrin bağlı olduğu proje ya da iş.
CREATE TABLE idea_links (
    idea_id    bigint NOT NULL REFERENCES ideas ON DELETE CASCADE,
    project_id bigint REFERENCES projects ON DELETE CASCADE,
    task_id    bigint REFERENCES tasks ON DELETE CASCADE,
    CHECK (num_nonnulls(project_id, task_id) = 1),
    UNIQUE NULLS NOT DISTINCT (idea_id, project_id, task_id)
);
CREATE INDEX idea_links_project ON idea_links (project_id);
CREATE INDEX idea_links_task ON idea_links (task_id);
```

**Çekirdek**
- `db/ideas.rs`: liste (yeni üstte, bağlarıyla tek sorguda), ekleme, silme, bağlama, işe çevirme.
- `Edit`'e fikir değişiklikleri, `Snapshot`'a `ideas` eklenir. Notun gövdesi listede değil, yalnızca açık fikirde okunur. Bunun için `Recorder.detail` ve `Change::ShowTask` işin yanında fikri de gösterebilmeli.
- İşe çevirme tek transaction'dır: iş eklenir, sonra fikir silinir. Başlık `Model::parse` içinden geçer, böylece `Rapor yaz 40dk` süresiyle iş olur.
- Fikir tek projeye bağlıysa iş o projenin ilk sütununa, değilse Bugün'e gider. `tasks_visible` kuralı projesiz işte gün ister.

**Ekran**
- Yeni sekme **Fikirler**: üstte tek satır ekleme, altta liste. Sıra: Bugün, Board, Odak, Fikirler, Ayarlar. `⌘4` Fikirler, `⌘5` Ayarlar olur.
- Çift tıklayınca iş detayı gibi bir pencere açılır (`Kind::Idea(id)`): başlık, not, bağlı projeler, **Sil**, **İşe çevir**.
- Not editörü `overlay.rs` içindeki `sync_task`'ta kuruluyor. Ortak bir yönteme çıkar, iki pencere de onu kullansın. Resimler, araç çubuğu ve önizleme `note_editor()` üzerinden çalıştığı için bedavaya gelir.
- `close_overlay` yalnızca `Kind::Task` için detayı kapatıyor, fikri de kapsamalı.
- `overlay.rs` 676 satır. Fikir kodu `screens/ideas.rs` içine yazılır.

**Tamam sayılır:** fikir eklenir, notuna resim konur, projeye bağlanır, işe çevrilir. İşin başlığı, süresi, notu ve projesi veritabanında doğru, fikir silinmiş. Açıp kapatmak nota hiçbir şey yazmaz.

## Adım 2: Hızlı yakalama

**Durum:** bitti. Fatih 28 Aralık 2026'da elle denedi, çalışıyor. Sürücüde pencere panel değil normal açılır ve sistem kısayolu kaydedilmez (`platform::is_driven`), Fatih'in klavyesini almasın diye; orada `key ctrl-alt-f` ile açılır.

Kısayol → ekranın ortasında tek satırlık küçük pencere → `Enter` kaydeder ve kapanır, `Esc` vazgeçer. Ana pencere kapalıyken de çalışır.

**Yazmadan önceki riskler** (Fatih'in denemesinde sorun çıkmadı; paketlenmiş programda henüz denenmedi):
- `global-hotkey = "0.11"` (`tray-icon` ile aynı ekip). Kaynağında normal tuşlar `RegisterEventHotKey` ile kaydediliyor. Bunun Erişilebilirlik izni istememesi bekleniyor. Ana iş parçacığında, `Tray::install` gibi kurulmalı.
- Pencere `WindowKind::PopUp`. GPUI bunu programı öne getirmeyen panel olarak açıyor. Klavyeyi alıp almadığı ve kapanınca önceki programa dönüp dönmediği denenmeli. Olmazsa pencere normal açılır, program öne gelir.
- Kısayol harfe değil tuşun klavyedeki yerine bağlanıyor. Fatih'in Türkçe klavyesinde doğru tuşta çalıştığı denenmeli.

**Yer:** `platform/hotkey.rs` ve `screens/capture.rs`. Pencere `Shell`'e değil doğrudan `Model`'e bağlanır.

**Tuzaklar**
- `Esc` ve `⌘W` uygulama genelinde ana pencereye gider (`screens/mod.rs`, `bind_keys`). Küçük pencere bunları kendi kökünde yakalamalı.
- Veritabanı bağlı değilken `Model::send` değişikliği sessizce atar. Bu durumda pencere kapanmaz, yazı durur, hata görünür.
- Kısayol başka programdaysa kayıt `AlreadyRegistered` döner. Program yine açılır, Ayarlar'da tek satır uyarı çıkar.

**Tamam sayılır:** Fatih başka bir programdayken kısayola basar, yazar, `Enter`'a basar ve aynı programda yazmaya devam eder. Sürücü bunu deneyemez, Fatih elle dener.

## Adım 3: Günün görevleri

**Durum:** bitti, test veritabanında denendi. Plandan farkı:
- Görevler `Snapshot::load` içinde kurulur ve denetlenir; ilk açılış da sonraki okumalar da oradan geçer.
- Yazılar panele tek satırda sığsın diye kısaldı: `40 dakika odaklan`, `25 dakikalık turu tamamla`, `Dünden kalan bir iş bitir`.
- **Saat dilimi hatası bulundu ve düzeldi** (`db/mod.rs`, `use_local_time`): `sqlx` bağlantıyı UTC ile açtığı için veritabanında gün 00:00 yerine 03:00'te dönüyordu. Gece yarısından sonra kazanılan puan ve eklenen iş önceki güne yazılıyordu.

**Tablo:** `crates/core/migrations/0004_gorevler.sql`

```sql
CREATE TABLE challenges (
    id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    day          date     NOT NULL DEFAULT current_date,
    kind         text     NOT NULL CHECK (kind IN ('finish', 'morning', 'minutes', 'round', 'overdue')),
    target       integer  NOT NULL CHECK (target > 0),
    -- Gün başında yazılır; hedef sonradan değişse de aynı kalır.
    bonus        integer  NOT NULL CHECK (bonus > 0),
    completed_at timestamptz,
    UNIQUE (day, kind)
);
```

**Görevler** (hedef 100 puanken)

| Sıra | Görev | Ne zaman |
|---|---|---|
| 1 | Öğleden önce 1 iş bitir | Program 11:00'den önce açıldıysa |
| 1 | 2 iş bitir | 11:00'den sonra açıldıysa |
| 2 | Bugün 40 dakika odaklan | Her gün. Süre, hedef puanın %40'ını kazandıran dakikadır |
| 3 | Dünden kalan bir işi bitir | Günü geçmiş açık iş varsa |
| 3 | 25 dakikalık bir turu sonuna kadar götür | Yoksa |

**Kurallar**
- Seçim ve "tamam mı" hesabı `core/src/challenge.rs` içinde saf fonksiyondur, testi yazılır.
- Bonus = günlük hedefin onda biri, yukarı yuvarlanır. `points_today` oturum puanlarına bugün tamamlanan görevlerin bonusunu ekler.
- Tamamlanan görev geri alınmaz: iş yeniden açılsa ya da silinse de bonus kalır.
- Alt işler sayılmaz (`parent_id IS NULL`).
- Görevler `Recorder::snapshot` başında kurulur ve denetlenir. `open_database` ilk okumayı ayrı yapıyor, orada da çağrılmalı. Gün değişince `reload_if_day_changed` zaten yeniden okutuyor.

**Ekran:** Bugün'ün sağ panelinde başak ile puanın arasında üç satır: kutu, yazı, `+10`. Kutular tıklanmaz, kendiliğinden dolar. Sağ panel 226 piksel; 900×600'de sığdığı ekran görüntüsüyle kontrol edilir.

**Tuzaklar**
- Duraklatma kaydı tutulmuyor, bu yüzden "hiç ara vermeden" diye bir görev ölçülemez.
- Bildirimlerin hepsi aynı etiketi kullanıyor (`platform/notify.rs`). Görev bildirimi "Süre doldu" bildiriminin yerine geçerdi, o yüzden ilk sürümde görev bildirimi yok.

**Tamam sayılır:** testler geçer. Test veritabanında bir iş bitirilince görev dolar ve puan bonus kadar artar. İş yeniden açılınca puan düşmez, program kapanıp açılınca görevler aynı kalır.

## Adım 4: `⌘O` arama

**Durum:** bitti, test veritabanında denendi. Plandan farkı:
- Önce başlığında, sonra yalnızca notunda geçenler sıralanır; yoksa notunda geçen işler, adı tutan projeyi 20 sonucun dışına iterdi.
- `LIKE` yerine `strpos` kullanıldı, `%` ve `_` kaçırmak gerekmedi. Türkçe büyük harflerin hepsi elle çevrilir, sonuç veritabanının diline bağlı değildir.
- Fikirdeki iş bağı, yanındaki çarpıyla kaldırılır.
- İşe bağlı fikirler çoksa alt satıra geçer; tek satırda adları okunmuyordu.

Tek kutu, altında en çok 20 sonuç: açık işler, fikirler, projeler, biten işler. Ok tuşlarıyla seçilir, `Enter` açar. İş ve fikir penceresi, proje Board'da açılır.

- `Change::Search` ile sorulur, sonuç `Snapshot` ile döner. `ShowTask` da böyle çalışıyor.
- Başlık ve notta aranır. **`pg_trgm` kullanılmaz:** tek kişinin verisinde düz arama yeter.
- **Türkçe harf tuzağı:** `ILIKE '%ışık%'` test veritabanında `IŞIK` yazısını bulmadı. İki taraf da `lower(translate(yazı, 'Iİı', 'iii'))` ile karşılaştırılır. Bu, `ışık → IŞIK` ve `api → API` ile denendi, çalışıyor. Aranan yazıdaki `%` ve `_` kaçırılmalı.
- Aynı arama kutusu fikir penceresinde **İşe bağla** için de kullanılır. İş detayında, varsa, bağlı fikirler tek satırda görünür.

**Tamam sayılır:** `ışık`, `IŞIK` ve notun içinden bir kelime doğru kaydı açar. Fikir bir işe bağlanır, işin detayında görünür.

## Adım 5: Kapanış

**Durum:** 1, 2 ve 3 bitti. Yedek: `yedek-2026-12-28-asama4-oncesi.dump` ve `yedek-2026-12-28-asama4-oncesi-resimler`. 0003 ve 0004 yedeğin kopyasında denendi, işler ve oturumlar değişmedi.

1. README: Fikirler, hızlı yakalama, günün görevleri, `⌘O`, değişen `⌘4` ve `⌘5`, yol haritasında işaret, ekran görüntüleri.
2. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
3. Paket: `pgrep -fl Algodit.app` boşsa `cd crates/app && cargo packager --release`.
4. Bu dosya Aşama 5'in (Kasa) planıyla değiştirilir.

---

## Değişmeyen kurallar

- **Gerçek veritabanı:** yeni paket ilk açılışta migration'ları Fatih'in verisine uygular. Paketten önce yedek alınır, migration yedeğin kopyasında denenir, Fatih'e haber verilir. Araç: `/Users/Shared/DBngin/postgresql/19.0_arm/bin/pg_dump`. Yer: `~/Library/Application Support/Algodit/yedek-<tarih>-asama4-oncesi.dump`. Resimler yedeğe girmez, `resimler` klasörü ayrıca kopyalanır.
- **Uygulanan migration değiştirilmez.** `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır. Fikir ve görev tabloları bu yüzden ayrı dosyada.
- **Deneme** yalnızca `algodit_test` veritabanı ve geçici `HOME` ile yapılır. Notlar ve başlıklar önce yedeklenir, sonra geri konur.
- Resimler sürücüde kimlikle bulunmaz, koordinatla tıklanır.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

## Bu aşamada yapılmayacaklar

Fikirlere etiket ve kategori, fikirler arası bağ, görev geçmişi ve seri sayacı, kendi görevini yazma, kısayolu Ayarlar'dan değiştirme. İhtiyaç çıkarsa sonra eklenir.

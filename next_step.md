# Sıradaki adım: Aşama 5, Kasa

**Buradan başla:** [Adım 3](#adım-3-kendini-koruma). Fatih planı ve aşağıdaki seçimleri 28 Aralık 2026'da onayladı.

**Durum (28 Aralık 2026):** Aşama 1, 2, 3 ve 4 bitti (`a9b498e`). Aşama 5'te Adım 1 (kasa kurulur ve açılır) ve Adım 2 (kayıtlar) bitti. Hiçbir şey push edilmedi.

**Süre:** toplam 55-80 dakika Claude çalışması. Aşama 4'te her adım 13-15 dakika sürdü, tahmin ona göre. Fatih'in deneme zamanı buna dahil değil.

| Adım | Sonunda ne çalışır | Süre |
|---|---|---|
| 1. Kasa kurulur ve açılır ✓ | Ana parola, kurtarma kodu, elle kilitleme | 15-20 dk |
| 2. Kayıtlar ✓ | Giriş, Kişi ve Not kayıtları; gizli satır; süzme | 15-20 dk |
| 3. Kendini koruma | Kendiliğinden kilit, panodan silme | 10-15 dk |
| 4. Yedek düğmesi | Tek tıkla veritabanı ve resim yedeği | 5-10 dk |
| 5. Kapanış | README, ekran görüntüleri, paket | 10-15 dk |

Her adım çalışan bir programla biter ve ayrı commit olur. README aynı commit'te güncellenir: her adımın altında ne yazılacağı var. Adım 4 atlanabilir. **Paket Adım 3 bitmeden yapılmaz:** kilitsiz kasaya gerçek parola girmesin.

## Fatih ne istemişti

İlk proje tarifinden:

> Gizli notlarımız, şifrelerimiz, giriş bilgilerimiz veya adres, telefon vb şeyleri sakladığımız secret bir alana ihtiyacımız var. Bu alana sadece şifreyle girilir.

İlk yol haritasındaki karar: Argon2id ile anahtar, XChaCha20-Poly1305 ile şifre, başlık dahil her şey şifreli. Anahtar yalnızca bellekte. 5 dakika hareketsizlikte ve uykuda kilit, kopyalanan parola 30 saniyede panodan silinir, `pg_dump` ile yedek düğmesi.

## 3 karar

Fatih 28 Aralık 2026'da seçti.

| Soru | Seçilen | Sonucu |
|---|---|---|
| Kayıt nasıl görünsün? | Alanlar **ve blok editör** | Satırların altındaki not, iş detayındaki editörle yazılır. Editörün resim ve kopyalama yolları kasada ayrıca kapatılır |
| Parola unutulursa? | Kurtarma kodu | Kurulurken bir kez gösterilir. Kod da kasayı açar |
| Resim ya da dosya? | Şimdilik hayır | Kasa yalnızca yazı tutar. Sonra eklenirse eski kayıtlar bozulmaz |

**Claude'un seçtikleri** (Fatih onayladı):
- Kasa sekmesi `⌘5` olur, Ayarlar `⌘5`'ten `⌘6`'ya kayar.
- Ana parola en az 10 karakter.
- 5 dakika, **kasaya son dokunuştan** sayılır. Bilgisayarda başka işle uğraşmak süreyi uzatmaz.
- Pencere kapanınca da kilitlenir, çünkü program menü çubuğunda açık kalır.

---

## Adım 1: Kasa kurulur ve açılır

**Durum:** bitti, geçici veritabanında denendi. Plana eklenenler:
- Kurulum, yeni parola ve yeni kod ancak veritabanından geri okununca "oldu" sayılır (`Writing`, `on_vault_loaded`). Yazılamazsa `Report::Lost` değişikliğin kendisini getirir ve ekran eskisinin geçerli olduğunu söyler. Adım 2'de `Save` ve `Delete` eklenince `on_vault_lost` onları da ele almalı.
- Parola kutuları her denemeden sonra yeniden kurulur; yazılan parola kutunun geri alma geçmişinde kalmaz. Yalnızca yanlış kurtarma kodunda kutular durur, 32 karakter yeniden yazılmasın diye.
- `vault_items` tablosu kuruldu ama henüz okunmuyor ve yazılmıyor.

**Tablolar:** `crates/core/migrations/0005_kasa.sql`. Test veritabanında bir transaction içinde denendi ve geri alındı.

```sql
-- Kasanın anahtarı iki kez kilitli durur: ana parolayla ve kurtarma koduyla.
CREATE TABLE vault_keys (
    kind       text    PRIMARY KEY CHECK (kind IN ('password', 'recovery')),
    salt       bytea   NOT NULL CHECK (octet_length(salt) = 16),
    memory_kib integer NOT NULL CHECK (memory_kib > 0),
    passes     integer NOT NULL CHECK (passes > 0),
    sealed_key bytea   NOT NULL CHECK (octet_length(sealed_key) = 72)
);

-- Başlığı ve türü dahil bütün kayıt `sealed` içindedir. Numarayı program verir,
-- çünkü şifre o numaraya bağlıdır.
CREATE TABLE vault_items (
    id     bigint PRIMARY KEY CHECK (id > 0),
    sealed bytea  NOT NULL CHECK (octet_length(sealed) > 40)
);
```

**Neden iki kat anahtar:** kayıtları rastgele bir **kasa anahtarı** şifreler. Parola yalnızca o anahtarı açar. Böylece yanlış parola hemen anlaşılır, parola değişince kayıtlar yeniden şifrelenmez ve kurtarma kodu ikinci bir kapı olur.

**Çekirdek:** `crates/core/src/vault.rs`, veritabanını ve ekranı bilmez.
- Bağımlılıklar: `argon2 = "0.6.0"` (varsayılanlar kapalı; `alloc`, `zeroize`), `chacha20poly1305 = "0.11.0"` (`zeroize`), `zeroize = "1.9.2"` (`derive`), `unicode-normalization = "0.1"` (editörde zaten var).
- `derive`, `seal`, `open` yazılıp denendi. `seal` çıktısı: 24 bayt nonce, sonra şifreli yazı. Kayıt numarası şifreye bağlanır; başka satıra taşınan kayıt açılmaz.
- Argon2id: 256 MB, 3 tur. Bu Mac'te 0,43-0,46 saniye. Ayar satırda yazılıdır, sonra yükseltilebilir.
- Parola, şifrelemeden önce Unicode NFC'ye çevrilir: `ş` iki farklı biçimde yazılabilir ve ikisi aynı parola sayılmalı.
- Kurtarma kodu 20 rastgele bayttır, 32 karakter ve 8 grup olarak yazılır (Crockford: `I`, `L`, `O`, `U` harfleri yok). Okurken boşluk, tire ve büyük küçük harf ayrılmaz; `O` sıfır, `I`, `İ`, `ı`, `L` bir sayılır.

**Ekran:** `screens/vault.rs` ve `model/vault.rs`. `overlay.rs` 742 satır, kasa kodu oraya yazılmaz.
1. Kasa yoksa: parola iki kez yazılır. Sonra kod gösterilir. **Yazdım, kasayı aç** düğmesine basılana kadar veritabanına hiçbir şey yazılmaz.
2. Kilitliyse: tek parola kutusu ve **Parolamı unuttum**. Orada kod ve yeni parola istenir.
3. Açıksa: **Kilitle**, **Parolayı değiştir**, **Yeni kurtarma kodu**. Son ikisi eski parolayı sorar.

**Tuzaklar**
- Argon2 `background_spawn` içinde çalışır; yoksa pencere yarım saniye donar.
- `vault_keys` her okumada `Snapshot` ile gelir (en çok 2 satır). `vault_items` yalnızca kasa açılırken **bir kez** okunur, sebebi Adım 2'de.
- `screens/capture.rs` bütün `Show*` kısayollarını tek tek susturuyor. `ShowVault` oraya da eklenir.

**Testler:** kapat ve aç aynı yazıyı verir; yanlış parola, değişmiş bayt, başka satır ve çok kısa veri açılmaz; NFC ve NFD parola aynıdır; kod farklı yazımlarla okunur. Testte Argon2 en küçük ayarla çalışır.

**Tamam sayılır:** kasa kurulur, kilitlenir, parolayla ve kodla açılır, yanlış parola uyarı verir. Kod ile parola yenilenince eski parola açmaz. Kurulum yarıda bırakılınca tablo boş kalır.

**README:** Kasa bölümü açılır; `⌘5` ve `⌘6`; parola **ve** kod kaybolursa kasanın bir daha açılmayacağı.

## Adım 2: Kayıtlar

**Durum:** bitti, geçici veritabanlarında denendi. Plana eklenenler ve değişenler:
- Kayıt numarası rastgeledir (`vault::new_id`). Sıradaki numara verilseydi `ON CONFLICT DO UPDATE`, açılamayan bir kaydın ya da başka pencerede eklenenin üstüne yazabilirdi.
- Açılamayan kayıt atılmaz: veritabanında kalır, sayısı durum çubuğunda yazar.
- Hiçbir şey yazılmayan yeni kayıt pencere kapanınca unutulur (`drop_draft`).
- Satırın gizliliği sonradan değişmez; onun yerine iki düğme var: **Satır ekle** ve **Gizli satır ekle**.
- Kilitlenince süzme kutusu silinir (`sync_vault`), açık kayıt penceresi de kapanmalı (`sync_record`). Pencere açıkken kilitleyen bir yol henüz olmadığı için ikincisi **denenmedi**, Adım 3'te denenir.
- Kod: `vault/record.rs` (çekirdek), `model/records.rs`, `screens/records.rs`.

**Denenmeyen, Fatih elle dener:** nota resim yapıştırma ve sürükleme ("Kasaya resim eklenemez" yazmalı), **Kopyala** düğmesi. Sürücü bunları yapamaz.

**Kayıt** (şifrenin içinde JSON): başlık, satırlar (ad, değer, gizli mi), not (Markdown). Yeni alan `#[serde(default)]` ile eklenir, migration gerekmez.

| Şablon | Hazır satırlar |
|---|---|
| Giriş | Site, Kullanıcı adı, Parola (gizli) |
| Kişi | Telefon, E-posta, Adres |
| Not | Yok |

Şablon yalnızca satırları doldurur; her kayda satır eklenir, satır silinir.

**Ekran**
- Üstte süzme kutusu ve üç **Yeni** düğmesi, altta ada göre sıralı liste. `⌘N` yeni Giriş, `⌘I` ya da çift tık kaydı açar.
- Kayıt penceresi `Kind::Secret(id)`: başlık, satırlar, not. Gizli satır `InputState::masked` ile noktalı durur, **Göster** açar. Her satırda **Kopyala**.
- Silmeden önce sorulur.
- Süzme bellekte yapılır, `ı` ile `i` aramadaki gibi aynı sayılır. Gizli satırların değerinde aranmaz.

**Editör kasada resimsiz çalışır.** Resim beş yoldan giriyor, beşi de kapanmalı:
1. Araç çubuğundaki düğme: `note_toolbar` düğmesiz çizilir.
2. `/resim`: `slash_items` içinden kalkar. Bunun için editöre küçük bir ayar eklenir ve farkı `crates/editor/src/lib.rs` başına yazılır.
3. Yapıştırma ve 4. sürükleme: ikisi de `ImagesGiven` olayı gönderir, kasada "Kasaya resim eklenemez" yazar. `images::store` çağrılmaz, yoksa resim şifresiz klasöre yazılır.
5. `![](...)` yapıştırma: resim çözücü her zaman `None` döner. Çözücü hiç verilmezse editör diskteki dosyaları açıyor.

**Tuzaklar**
- **Yazılan kaybolabilir:** `Snapshot` her değişiklikte yeniden okunuyor. Kayıtlar da oradan gelseydi, yazarken dönen eski hâl yenisinin üstüne geçerdi. Bu yüzden kasa açıkken doğru olan bellektekidir. Okuma isteği aynı sıradan geçer, böylece kilitlemeden önceki son kayıt da okunmuş olur.
- Yazarken kayıt **hemen** şifrelenir, 600 ms bekleyen `typed` kutusuna şifreli hâli girer. Düz yazı `Change`, `Recorder` ve hata iletilerine hiç girmez. `Record` türüne `Debug` eklenmez.
- Kayıt `ON CONFLICT DO UPDATE` ile yazılır. Silmeden önce `flush_typed` çağrılır, yoksa bekleyen yazı silinen kaydı geri getirir.
- `⌘O` kasada aramaz. Bu doğru davranıştır, README'de yazar.

**Tamam sayılır:** üç şablondan kayıt eklenir, değiştirilir, kilitlenip açılınca aynı gelir. Test veritabanında `position(convert_to('<yazı>', 'UTF8') in sealed) > 0` başlık, değer ve not için sorulur, **üçü de 0 satır** verir. (`pg_dump` çıktısında aramak kanıt değildir: sıkıştırılmıştır ya da `bytea` onaltılık yazılır.) Geçici `HOME` içindeki `resimler` klasörü boş kalır. Açıp kapatmak hiçbir şey yazmaz.

**README:** kayıtlar ve şablonlar; `⌘O`'nun kasada aramadığı; kayıt sayısı ile yaklaşık boyutların veritabanında göründüğü, içlerinin görünmediği.

## Adım 3: Kendini koruma

**Kilit:** tek yer `Model::lock_vault`. Önce bekleyen yazılar kaydedilir, sonra anahtar ve kayıtlar bellekten silinir (`zeroize`). Editörün ve kutuların kendi belleği bırakılır ama üstüne yazılmaz, bunu değiştiremiyoruz. `Shell` kilidi görünce açık kayıt penceresini ve süzme kutusunu kapatır.

5 dakikanın dolup dolmadığını çekirdekte saf bir fonksiyon söyler, testi yazılır.

Kilitleyenler: **Kilitle** düğmesi, 5 dakika, uyku (`cx.on_system_sleep`), pencerenin kapanması, çıkış.

**Pano:** `platform/clipboard.rs`, `NSPasteboard` ile (`objc2-app-kit`'in `NSPasteboard` özelliği).
- `prepareForNewContentsWithOptions(CurrentHostOnly)`: yazı iPhone'a gitmez.
- `org.nspasteboard.ConcealedType` işareti: pano geçmişi tutan programların çoğu bunu kaydetmez.
- 30 saniye sonra `changeCount` hâlâ bizimkiyse pano boşaltılır. Panonun içi okunmaz; araya başka bir şey kopyalandıysa ona dokunulmaz.
- Yazı panoya **ilk seferde** korumalı yazılmalı. Önce düz yazıp sonra düzeltmek işe yaramaz, pano geçmişi tutan program ilkini görmüş olur.
- **Not:** editör panoya üç yerde yazıyor: `copy_selection` içinde iki, `copy_code_block` içinde bir. Üçü de programın verdiği yazıcıdan geçer; kasa korumalı olanı, iş ve fikir şimdikini verir. Fark `crates/editor/src/lib.rs` başına yazılır.
- **Kopyala düğmesi:** şimdilik düz yazıyor (`copy_record_line`), korumalı yazıcıya bağlanır. Basınca kopyalandığını ve 30 saniyede silineceğini söylemeli; şu an hiçbir şey söylemiyor.
- **Satırlar:** noktalı satır zaten kopyalanmıyor. Açık satırda kutunun `Copy` ve `Cut` eylemleri kasa penceresinde önce yakalanır (`capture_action`), seçili yazı korumalı yazılır. **Denenmedi.**

**Tuzak:** arka plandaki programın zamanlayıcısını macOS geciktirebilir (App Nap). Parola tam da başka programa geçerken kopyalanır. Kasa açıkken ve pano beklerken `KeepAwake` tutulur; açıklama yazısı parametre olur. Uyku sonrası için süre `SystemTime` ile ölçülür, `Instant` uykuda ilerlemiyor.

**Tamam sayılır:** test geçer; sürücü arka planda 5 dakika gerçekten bekler ve kasa kilitlenir; yazarken kilitlenirse son yazı kayıtlıdır.

**Fatih elle dener:** Kopyala ve 30 saniye, `⌘C`, bilgisayarı uyutma, pencereyi kapatma. Sürücü bunları yapamaz.

**README:** ne zaman kilitlendiği, panonun 30 saniyede boşaldığı, kasa açıkken bilgisayarı ele geçiren bir programa karşı korumadığı.

## Adım 4: Yedek düğmesi

Ayarlar'da **Yedek al**: `~/Library/Application Support/Algodit/yedekler/<tarih-saat>/` içine `algodit.dump` ve `resimler` kopyası yazar, sonunda yeri söyler.

- `pg_dump` yeri sunucuya sorulur: `SELECT setting FROM pg_config WHERE name = 'BINDIR'`. Test sunucusunda denendi, doğru klasörü verdi. Böylece sürüm de sunucuyla aynı olur.
- Sunucu Docker'daysa o klasör Mac'te yoktur. O zaman düğme "pg_dump bulunamadı" der; sessizce yarım yedek bırakmaz.
- Önce `yarim` adlı klasöre yazılır, bitince adı değişir.
- Kasa yedeğe **şifreli** girer. Eski yedek, o günkü parola ve kodla açılır.

**Tamam sayılır:** test veritabanının yedeği boş bir veritabanına `pg_restore` ile yüklenir, iş ve kayıt sayıları aynı çıkar.

**README:** düğme ve klasörün yeri; parolayı değiştirmenin eski yedekleri korumadığı.

## Adım 5: Kapanış

1. README: ekran görüntüleri (uydurma verilerle), İngilizce özet, yol haritasında işaret.
2. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
3. Gerçek veritabanının yedeği, 0005'in yedeğin kopyasında denenmesi. Fatih Aşama 4'ü yalnızca `dene.sh` ile (deneme veritabanında) açtı; paketi arada açmazsa 0003 ve 0004 de gerçek veriye bu paketle uygulanır.
4. Paket: `pgrep -fl Algodit.app` boşsa `cd crates/app && cargo packager --release`.
5. Bu dosya Aşama 6'nın (Aktivite takibi) planıyla değiştirilir.

---

## Değişmeyen kurallar

- **Gerçek veritabanı:** yeni paket ilk açılışta migration'ları Fatih'in verisine uygular. Paketten önce yedek alınır, migration yedeğin kopyasında denenir, Fatih'e haber verilir. Araç: `/Users/Shared/DBngin/postgresql/19.0_arm/bin/pg_dump`. Yer: `~/Library/Application Support/Algodit/yedek-<tarih>-asama5-oncesi.dump`. Resimler yedeğe girmez, `resimler` klasörü ayrıca kopyalanır.
- **Uygulanan migration değiştirilmez.** `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- **Deneme** yalnızca `algodit_test` veritabanı ve geçici `HOME` ile yapılır. Kasaya denemede gerçek parola yazılmaz.
- Sürücüde `⌘C`, `⌘X`, `⌘V`, **Kopyala** düğmesi ve `foreground on` kullanılmaz: Fatih'in panosuna ve ekranına dokunur.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır, şifreleme buna dahildir. Ekran kodu ham renk kullanmaz (`theme::Roles`).

## Bu aşamada yapılmayacaklar

- **Touch ID:** tarif "sadece şifreyle" diyor. Ayrıca anahtarı Anahtar Zinciri'ne koymayı gerektirir.
- Kasada resim ve dosya, parola üretici, tarayıcıya otomatik doldurma, başka programdan içe aktarma, kayıt geçmişi, satır sıralama. İhtiyaç çıkarsa sonra eklenir.

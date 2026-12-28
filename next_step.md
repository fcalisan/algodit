# Sıradaki adım: Aşama 6, Aktivite takibi

**Buradan başla:** [Adım 1](#adım-1-süre-toplanır). Fatih planı ve aşağıdaki seçimleri 28 Aralık 2026'da onayladı.

**Durum (28 Aralık 2026):** Aşama 1-5 bitti ve paketlendi (`30aacfa`). Aşama 6 için kod yazılmadı. Hiçbir şey push edilmedi.

**Süre:** toplam 60-110 dakika Claude çalışması. Aşama 5'in adımları 14-30 dakika sürdü, tahmin ona göre. Fatih'in deneme zamanı buna dahil değil.

| Adım | Sonunda ne çalışır | İzin | Süre |
|---|---|---|---|
| 1. Süre toplanır | Seçilen programların süresi kaydedilir | Yok | 15-25 dk |
| 2. Aktivite sekmesi | Günün ve son 7 günün dökümü | Yok | 15-25 dk |
| 3. Editör | Proje, dosya ve dil | Erişilebilirlik | 10-20 dk |
| 4. Tarayıcı | Site ve sekme başlığı | Otomasyon, tarayıcı başına | 10-20 dk |
| 5. Kapanış | README, ekran görüntüleri, paket | | 10-20 dk |

Her adım çalışan bir programla biter ve ayrı commit olur. README aynı commit'te güncellenir. **Adım 2'den sonra durulabilir:** oraya kadar hiçbir izin gerekmez.

## Fatih ne istemişti

İlk proje tarifinden:

> Wakatime gibi seçtiğimiz programlar için;
> - Ne kadar süre harcadığımız
> - eğer takip edebiliyorsak hangi sekme, editör ise dil vb şeyleri kapsamlı şekilde toplayabildiğimiz bir yapı

İlk yol haritasındaki karar: önce izin denemesi, sonra ekran. Yalnızca seçilen programlar kaydedilir, veri bilgisayardan çıkmaz. `~/.wakatime.cfg` okunmaz, içinde API anahtarı var.

## 3 karar

Fatih 28 Aralık 2026'da seçti.

| Soru | Seçilen | Sonucu |
|---|---|---|
| Sekmeden ne saklansın? | Site **ve sekme başlığı** | Açılan sayfaların adı veritabanında ve yedekte şifresiz durur. README bunu açıkça yazar |
| Editörden ne saklansın? | Proje, dil **ve dosya adı** | Döküm uzar; ayrıntı programa tıklayınca açılır |
| İzinler nasıl kalıcı olsun? | Paket **imza kimliğiyle** imzalanır | İzin her pakette sıfırlanmamalı. Kimliğin adı programın içinde görünür |

**İmza nasıl yapılacak:** şimdiki paket kimliksiz imzalı, macOS onu `cdhash` ile tanıyor (`codesign -d -r-`) ve bu özet her derlemede değişiyor.
- Bu Mac'te iki kimlik var. Kendi bilgisayarında kullanım için olanı `Apple Development`; `Apple Distribution` mağaza içindir, kullanılmaz.
- `Cargo.toml` içinde `signing-identity = "-"` kalır. Repo herkese açılabilir, oraya ad ve takım numarası yazılmaz.
- Paketten sonra yeniden imzalanır: `codesign --force -s "Apple Development" dist/Algodit.app`. Denenmedi. Anahtar Zinciri izin sorabilir, o an Fatih başında olmalı.
- Kontrol: iki ayrı derlemede `codesign -d -r-` aynı satırı vermeli ve içinde `cdhash` geçmemeli.
- `cargo-packager` kendi imzasında `runtime` seçeneğini açıyor. Yukarıdaki komut açmaz; açılırsa Otomasyon için ayrıca yetki dosyası gerekir.

**Claude'un seçtikleri** (Fatih onayladı):
- Aktivite sekmesi `⌘6` olur, Ayarlar `⌘6`'dan `⌘7`'ye kayar.
- Programlar Aktivite sekmesinde seçilir. Ayarlar 900×600 pencerede dolu.
- 5 dakika tuşa ya da fareye dokunulmazsa süre durur ve son dokunuşa geri alınır. Video izlerken de durur.
- Aktivite puan kazandırmaz; puan yalnızca odak süresinden gelir.

---

## 28 Aralık'ta ölçülenler

Denemeler izni olan terminalden yapıldı. **Algodit'in kendi paketinden denenmedi**, Adım 1'in ilk işi budur.

| Ne | Sonuç |
|---|---|
| Öndeki program | `NSWorkspace.frontmostApplication` verdi: kimlik ve ad |
| Son dokunuştan beri geçen süre | `CGEventSource.secondsSinceLastEventType` verdi |
| Antigravity penceresi | Başlık ` — ` ile ayrılmış iki parça, ikincisinde nokta var. Hangisinin proje olduğu doğrulanmadı. `AXDocument` boş |
| Dia penceresi | Tek pencerede bakıldı: `AXDocument` yok, gezilen 92 öğenin hiçbiri adres vermedi |
| Dia, AppleScript tanımı | `active tab` ve `URL` var. Çağrılmadı, izin penceresi açardı |
| Pencere bilgisini okuma süresi | 22-92 milisaniye |

**Sonuç:** editör için Erişilebilirlik izni yeterli görünüyor. Dia'da site için bu denemede AppleScript'ten başka yol bulunamadı; o da Otomasyon izni ister. Adım 4'te yeniden bakılır.

## Adım 1: Süre toplanır

**Önce izin denemesi:** öndeki programı ve boşta geçen süreyi yazan küçük bir deneme, izinsiz ve ayrı kimlikli bir `.app` içinden açılır. macOS izin isterse dur ve Fatih'e söyle: "izinsiz" varsayımı düşmüştür.

**Tablolar:** `crates/core/migrations/0006_aktivite.sql`. Deneme veritabanında bir transaction içinde denendi ve geri alındı.

```sql
-- Aktivite takibi: seçilen programlar ve kesintisiz çalışılan aralıklar.

CREATE TABLE tracked_apps (
    id        bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    -- macOS'un program kimliği, örneğin com.apple.Safari.
    bundle_id text    NOT NULL UNIQUE CHECK (bundle_id <> ''),
    name      text    NOT NULL CHECK (name <> ''),
    -- Takibi kapatmak eski süreleri silmez.
    enabled   boolean NOT NULL DEFAULT true
);

-- Aynı programda ve aynı ayrıntıda geçen kesintisiz süre. Gece yarısını aşmaz.
CREATE TABLE activity_spans (
    id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    app_id     bigint NOT NULL REFERENCES tracked_apps ON DELETE CASCADE,
    started_at timestamptz NOT NULL,
    ended_at   timestamptz NOT NULL,
    -- Editörde proje, dosya ve dil; tarayıcıda site ve sekme başlığı.
    -- Okunamadıysa boştur. Şifrelenmez.
    project    text CHECK (project <> ''),
    file       text CHECK (file <> ''),
    language   text CHECK (language <> ''),
    site       text CHECK (site <> ''),
    title      text CHECK (title <> ''),
    CHECK (ended_at >= started_at)
);

CREATE INDEX activity_spans_started ON activity_spans (started_at);
CREATE INDEX activity_spans_app ON activity_spans (app_id);
```

Uygulandıktan sonra dosya değişmez.

**Çekirdek:** `crates/core/src/activity.rs`, saf hesap. Girdi: şimdiki an, öndeki program ve ayrıntısı, boşta geçen süre. Çıktı: aralığı başlat, uzat ya da kapat.
- Program ya da ayrıntı değişince eski aralık kapanır, yenisi başlar.
- 5 dakika boşta kalınınca aralık son dokunuşta biter.
- İki bakış arası 30 saniyeyi geçtiyse aralık son bakışta biter. Bu, uykuyu ve gecikmiş zamanlayıcıyı da kapsar.
- Gece yarısında aralık ikiye bölünür; günün toplamı düz bir toplamdır.

**Uygulama:** `platform/front_app.rs` (`platform/activity.rs` adı dolu, `KeepAwake` orada) ve `model/activity.rs`. 5 saniyede bir bakılır, süren aralık 15 saniyede bir yazılır. Program seçimi için `NSWorkspace.runningApplications` listelenir.

**Tuzaklar**
- `write_loop` her değişiklikten sonra bütün `Snapshot`'ı yeniden okur. Aralığı uzatmak `SaveSession` gibi bu okumayı atlamalı.
- Bağlantı koparsa yazıcı aynı değişikliği dener ve sıra büyür. Bekleyen uzatmalardan yalnızca sonuncusu tutulur.
- Arka planda App Nap zamanlayıcıyı geciktirir. Takip açıkken `KeepAwake` tutulur.
- Seçilmeyen programın adı da yazılmaz, hata iletisinde bile.

**Testler:** program değişimi, boşta kalma, uyku boşluğu, gece yarısı, kısa gidip gelme.

**Tamam sayılır:** iki program arasında geçilen 2 dakikalık denemede toplam, gerçek süreden en çok 10 saniye sapar. Seçilmeyen program veritabanında hiç görünmez.

**README:** neyin kaydedildiği, neyin kaydedilmediği, nasıl kapatılacağı.

## Adım 2: Aktivite sekmesi

`screens/activity.rs`. `overlay.rs` 767 satır, buraya kod eklenmez.
- Üstte gün seçimi: önceki, bugün, sonraki; yanında **Son 7 gün**.
- Listede program, süre ve süreyle orantılı çubuk. Programa tıklayınca ayrıntısı açılır: editörde proje, altında dosyalar; tarayıcıda site, altında başlıklar.
- **Programlar** düğmesi takip edilecekleri seçtirir. Hiç program seçilmediyse ekran bunu söyler ve düğmeyi gösterir.
- Bir programın kayıtlarını silmek ayrı bir düğmedir ve önce sorar.
- Özet yalnızca sekme açıkken okunur, `Snapshot`'a girmez.
- `screens/capture.rs` bütün `Show*` kısayollarını tek tek susturuyor. `ShowActivity` oraya da eklenir.

**Tamam sayılır:** ekrandaki toplam, aynı günün SQL toplamıyla aynıdır. Boş gün, tek program ve 12 program düzgün görünür.

**README:** sekme, `⌘6` ve `⌘7`.

## Adım 3: Editör

Erişilebilirlik izniyle öndeki pencerenin başlığı okunur (`objc2-application-services`, 0.3.2 crates.io'da var). Çekirdekte saf bir fonksiyon başlıktan projeyi ve dosyayı, uzantıdan dili çıkarır.

**Bu adımda ilk imzalı paket yapılır:** izin ancak onunla denenebilir. `cargo run` ile açılan program terminalin iznini kullanır, sonucu yanıltır.

- Parçaların sırası editöre ve ayara göre değişebilir. Sıraya değil, uzantısı olan parçaya bakılır.
- İzin program açılınca değil, ilk editör seçilince istenir. İzin yoksa süre yine sayılır, ayrıntı boş kalır ve ekran bunu söyler.
- Okuma arka planda yapılır, en çok 1 saniye beklenir. Donmuş program Algodit'i dondurmamalı.

**Testler:** başlık ayıklama: iki sıra, uzantısız dosya, kaydedilmemiş dosya, içinde ` — ` geçen ad, kaydedilmemiş işareti (`●`).

**Tamam sayılır:** Fatih izni verir; iki dilde birer dakika çalışınca iki dosya da dökümde görünür. Yeniden paketleyince izin durur. İzin geri alınınca program çalışmayı sürdürür.

**README:** hangi iznin neden istendiği ve nasıl geri alınacağı.

## Adım 4: Tarayıcı

Dia, Chrome ve Safari'den açık sekmenin adresi ve başlığı AppleScript ile istenir. Adresten yalnızca site adı alınır, gerisi hemen bırakılır.

- `Info.plist` içine izin açıklaması gerekir (`NSAppleEventsUsageDescription`). `cargo-packager`'da bunun için `info-plist-path` ayarı var, denenmedi.
- macOS izni her tarayıcı için ayrı sorar. İzin verilmezse yalnızca süre sayılır.
- **Gizli pencerenin başlığı ve sitesi kaydedilmez.** Tarayıcının bunu bildirip bildirmediği önce denenir. Dia'nın AppleScript tanımında gizli pencereyi anlatan bir özellik görünmedi. Ayırt edilemeyen tarayıcı için ne yapılacağı Fatih'e sorulur; sorulana kadar o tarayıcıda yalnızca süre sayılır.
- **Durmadan değişen başlık** (`(3) Gelen kutusu`, sayaçlı sayfalar) her seferinde yeni satır açar. Baştaki `(3)` atılır ve başlık 300 karakterde kesilir. Bir saatlik kullanımda kaç satır oluştuğu ölçülür.
- Yanıt vermeyen tarayıcı beklenmez; süre sınırı konur.
- Firefox adresini vermez, yalnızca süresi sayılır.

**Testler:** adresten site: `www.`, port, yerel dosya, boş sekme, tarayıcının kendi sayfaları. Başlıktan: baştaki sayı, uzun başlık.

**Tamam sayılır:** iki sitede birer dakika kalınca ikisi de başlığıyla dökümde görünür. Veritabanında tam adres hiçbir satırda yoktur.

**README:** hangi tarayıcıların desteklendiği; site ve sayfa adlarının veritabanında ve yedekte **şifresiz** durduğu; kayıtların nasıl silineceği.

## Adım 5: Kapanış

1. README: ekran görüntüleri (uydurma verilerle), İngilizce özet, yol haritasında işaret.
2. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
3. Gerçek veritabanının yedeği, 0006'nın yedeğin kopyasında programla denenmesi.
4. Paket: `pgrep -fl Algodit.app` boşsa `cd crates/app && cargo packager --release`, ardından yeniden imzalama.
5. Yol haritasında aşama kalmıyor. Bu dosyanın yerine ne geleceği Fatih'e sorulur; README'de iki tema bekliyor.

---

## Değişmeyen kurallar

- **Gerçek veritabanı:** yeni paket ilk açılışta migration'ları Fatih'in verisine uygular. Paketten önce yedek alınır, migration yedeğin kopyasında programın kendisiyle denenir, tablo özetleri karşılaştırılır, Fatih'e haber verilir. Araçlar: `/Users/Shared/DBngin/postgresql/19.0_arm/bin/`. Yer: `~/Library/Application Support/Algodit/yedek-<tarih>-asama6-oncesi.dump`. Resimler yedeğe girmez, `resimler` klasörü ayrıca kopyalanır.
- **Aşama 5 paketi** 0003, 0004 ve 0005'i ilk açılışta uygular. 28 Aralık'ta gerçek veride yalnızca 0001 ve 0002 vardı; üçü yedeğin kopyasında denendi, eski tablolar birebir aynı kaldı.
- **Uygulanan migration değiştirilmez.** `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- **Deneme** yalnızca geçici veritabanı ve geçici `HOME` ile yapılır. Denemede Fatih'in gerçek pencere başlıkları ve adresleri ekrana ya da dosyaya yazdırılmaz.
- Sürücüde `⌘C`, `⌘X`, `⌘V`, **Kopyala** düğmesi ve `foreground on` kullanılmaz: Fatih'in panosuna ve ekranına dokunur.
- Commit, push ve silme için önce sorulur. İmza kimliği Aşama 6 paketleri için onaylandı, başka iş için yine sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

## Bu aşamada yapılmayacaklar

- WakaTime'a veri göndermek ya da oradan almak, editör eklentisi, git dalı, klavye ve fare sayımı, ekran görüntüsü.
- Aktiviteyi işlere bağlamak. Aralıkların saati odak oturumlarıyla karşılaştırılabildiği için sonradan yeni tablo olmadan eklenebilir.

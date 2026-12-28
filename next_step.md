# Sıradaki adım: Aşama 6, Aktivite takibi

**Aşama 6 bitti.** Fatih planı ve aşağıdaki seçimleri 28 Aralık 2026'da onayladı.

**Durum (28 Aralık 2026):** Aşama 1-6 bitti. `dist/Algodit.app` `7bbc7ed` koduyla paketlendi, sonrasında kod değişmedi. Hiçbir şey push edilmedi.

**Süre:** toplam 60-110 dakika Claude çalışması. Aşama 5'in adımları 14-30 dakika sürdü, tahmin ona göre. Fatih'in deneme zamanı buna dahil değil.

| Adım | Sonunda ne çalışır | İzin | Süre |
|---|---|---|---|
| 1. Süre toplanır ✓ | Seçilen programların süresi kaydedilir | Yok | 15-25 dk |
| 2. Aktivite sekmesi ✓ | Günün ve son 7 günün dökümü | Yok | 15-25 dk |
| 3. Editör ✓ | Proje ve dil | Erişilebilirlik | 10-20 dk |
| 4. Tarayıcı ✓ | Site | Otomasyon, tarayıcı başına | 10-20 dk |
| 5. Kapanış ✓ | README, ekran görüntüleri, paket | | 10-20 dk |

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
| Sekmeden ne saklansın? | Yalnızca site (`github.com`) | Sayfa adı ve tam adres hiçbir yere yazılmaz |
| Editörden ne saklansın? | Proje ve dil | Dosya adı yalnızca dili bulmak için okunur, saklanmaz |
| İzinler nasıl kalıcı olsun? | Her paketten sonra elle yenilenir, 1-2 dakika | İmza kimliği kullanılmaz, paket şimdiki gibi kimliksiz kalır |

Üçüncü sorunun sebebi: paket kimliksiz imzalı ve macOS onu `cdhash` ile tanıyor (`codesign -d -r-`). Bu özet her derlemede değişir, bu yüzden iznin her pakette düşmesi beklenir. Adım 3'te denenecek.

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

**Durum:** bitti, geçici veritabanında denendi. Plana eklenenler ve değişenler:
- İzin denemesi geçti: ayrı kimlikli, izinsiz bir `.app` öndeki programı, açık programları ve boşta geçen süreyi okudu; macOS izin sormadı.
- Sekme bu adımda geldi (`⌘6`, Ayarlar `⌘7`): program seçimi ve bugünün düz listesi. Gün seçimi, çubuklar ve ayrıntı Adım 2'de.
- Aralık `(program, başlangıç)` anahtarıyla yazılır, aynı satır uzar. Kayıt sırasından geçmez: bağlantı koparsa her aralığın yalnızca son hâli bekler ve `Snapshot` yeniden okunmaz.
- Ölçüldü, **program değiştirmeden**: 45 saniyede Algodit 45,1, bağımsız sayaç 45,0 saniye buldu. Sunucu 12 saniye kapatıldı, süre kaybolmadı.
- Pencere kapalıyken de sayar: `⌘W` sonrası yaklaşık 22 saniye daha beklendi, 26,2 saniyenin tamamı tek aralık olarak yazıldı.
- `jiff` 1.1'de saat dilimli an `ZonedDateTime` adını taşır.

**Fatih elle deneyecek** (sürücü öndeki programı değiştiremez):
- İki seçili program arasında 2 dakika gidip gel; toplam en çok 10 saniye sapmalı.
- 6 dakika hiçbir şeye dokunma; süre son dokunuşta durmalı.

**Denenmeyen:** gerçek uyku ve gece yarısı. İkisi de yalnızca çekirdek testinde.

**Tablolar:** `crates/core/migrations/0006_aktivite.sql`. Deneme veritabanında programla uygulandı.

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
    -- Editörde proje klasörü ve dil, tarayıcıda site. Okunamadıysa boştur.
    project    text CHECK (project <> ''),
    language   text CHECK (language <> ''),
    site       text CHECK (site <> ''),
    CHECK (ended_at >= started_at),
    -- Süren aralık yazıldıkça aynı satır uzar.
    UNIQUE (app_id, started_at)
);

CREATE INDEX activity_spans_started ON activity_spans (started_at);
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

**Durum:** bitti, uydurma veriyle denendi. Sonraki adımlar için bilinmesi gerekenler:
- `db::activity::times` tek sorguyla program, proje, dil ve site kırılımını okur. Adım 3 ve 4'te yalnızca `Span`, `Tracker` ve `save` ayrıntı alanlarını kazanır; ayrıntı penceresi (`app_time_window`) bunları hazır gösteriyor.
- Silme bütün günleri kapsar. Takibi kapalı programın adı da silinir (`db::activity::delete`).
- Silme, süren yazma bitince gönderilir (`Activity::doomed`), yoksa silinen aralık geri gelirdi. Takip sürerken silme denendi; tam yazma anına denk gelen silme denenmedi.
- İşaretlenip süresi oluşmadan kaldırılan programın adı `tracked_apps`'te kalır ve ekrandan silinemez.
- `overlay.rs` 775 satır, buraya kod eklenmez.
- Ekrandaki toplam SQL toplamıyla aynı çıktı: 12 programlı bugün, tek programlı dün, boş gün, 7 günün sınırı.

Yapılanlar:
- Üstte gün seçimi: önceki, bugün, sonraki; yanında **Son 7 gün**.
- Listede program, süre ve süreyle orantılı çubuk. Programa tıklayınca ayrıntısı açılır: editörde proje ve dil, tarayıcıda site.
- Bir programın kayıtlarını silmek ayrı bir düğmedir ve önce sorar.
- Özet yalnızca sekme açıkken okunur, `Snapshot`'a girmez.

**Tamam sayılır:** ekrandaki toplam, aynı günün SQL toplamıyla aynıdır. Boş gün, tek program ve 12 program düzgün görünür.

**README:** gün seçimi ve ayrıntı. Kısayollar Adım 1'de yazıldı.

## Adım 3: Editör

Erişilebilirlik izniyle öndeki pencerenin başlığı okunur (`objc2-application-services`, 0.3.2 crates.io'da var). Çekirdekte saf bir fonksiyon başlıktan projeyi, uzantıdan dili çıkarır.

**İzin yalnızca paketle denenir:** `cargo run` ile açılan program terminalin iznini kullanır, sonucu yanıltır.

- Parçaların sırası editöre ve ayara göre değişebilir. Sıraya değil, uzantısı olan parçaya bakılır.
- İzin program açılınca değil, ilk editör seçilince istenir. İzin yoksa süre yine sayılır, ayrıntı boş kalır ve ekran bunu söyler.
- Yeni paketten sonra Sistem Ayarları'nda izin açık görünüp çalışmayabilir. Denenir; öyleyse listeden silip yeniden eklemek README'ye yazılır. Program iznin düştüğünü ekranda söyler.
- Okuma arka planda yapılır, en çok 1 saniye beklenir. Donmuş program Algodit'i dondurmamalı.

**Durum:** bitti. Fatih 28 Aralık'ta paketle denedi, Erişilebilirlik izni çalıştı: üç aralıkta proje yazıldı, dosya adı yok. **Dil paketle görülmedi**, yalnızca geliştirme kopyasında görüldü. Bilinenler:
- 28 Aralık'ta geliştirme kopyası deneme veritabanıyla elle kullanıldı: Rust 130, Markdown 157 saniye, projeyle birlikte kaydedildi. O kopya terminalin iznini kullanır, paketin iznini kanıtlamaz.
- Başlığı `core/src/editor_title.rs` ayırır, `platform/accessibility.rs` okur. Donmuş sahte bir pencere 0,5 saniyede bırakıldı, normal pencere 31 ms sürdü.
- Antigravity IDE'nin başlığı `proje — sekme`. Sekme çoğu zaman dosya değildir ve uzantısı yoktur; uzantıya bakan kural projeyi kaçırıyordu. Bu editörde ilk parça proje sayılır (`PROJECT_FIRST`). Öteki editörlerde uzantı aranır ya da daha önce okunan proje tanınır.
- İzni olmayan, ayrı kimlikli bir kopya süreyi saydı, ayrıntıyı boş bıraktı ve ekranda uyardı.
- Denenmeyen: macOS'un izin penceresi, iznin geri alınması, yeni paketten sonra düşen izin. Klasör açılmamış Antigravity penceresinin başlığı da ölçülmedi: iki parçalıysa ilk parça yanlışlıkla proje sayılır.
- Denemede başlık yazdırılmaz; yalnızca maskelenmiş kalıbına ya da `project = 'algodit'` sonucuna bakılır.

**Testler:** başlık ayıklama: iki sıra, uzantısız dosya, kaydedilmemiş dosya, içinde ` — ` geçen ad, kaydedilmemiş işareti (`●`).

**Tamam sayılır:** Fatih izni verir; iki dilde birer dakika çalışınca ikisi de dökümde görünür. Veritabanında dosya adı hiçbir satırda yoktur. İzin geri alınınca program çalışmayı sürdürür.

**README:** hangi iznin neden istendiği, yeni paketten sonra nasıl yenileneceği ve nasıl geri alınacağı.

## Adım 4: Tarayıcı

Dia, Chrome ve Safari'den açık sekmenin adresi AppleScript ile istenir. Adresten yalnızca site adı alınır, gerisi hemen bırakılır.

**Durum:** bitti. Fatih 28 Aralık'ta paketle denedi, Otomasyon izni çalıştı: Chrome'da bir site yazıldı, adresin gerisi yok. İkinci site ve gizli pencere veritabanından doğrulanamadı. Bilinenler:
- Siteyi `core/src/site.rs` ayırır, `platform/browser.rs` okur. Kendi açtığım görünmez Chrome'larla denendi: iki site ayrı ayrı kaydedildi, gizli pencerede site boş kaldı, izinsiz tarayıcıda ekran uyardı. Veritabanında yol, port ve parola yok.
- Önce pencerenin kipi sorulur. `normal` değilse adres hiç istenmez.
- Donmuş tarayıcı 0,5 saniyede bırakıldı. `AEDeterminePermissionToAutomateTarget` donmuş tarayıcıda süresiz bekler, bu yüzden yalnızca izin istenirken çağrılır.
- Yalnızca Chrome ve Brave okunur. **Dia ve Safari** gizli pencereyi AppleScript tanımlarında bildirmiyor, onlarda yalnızca süre sayılır. Fatih'in takip ettiği tarayıcılar Dia ve Chrome.
- Paket artık açıklama metnini (`macos/Info.plist`) ve `automation.apple-events` yetkisini (`macos/entitlements.plist`) taşır; deneme paketinde ikisi de görüldü. İzin sorulmadan bakınca yetkili ve yetkisiz kopya aynı yanıtı (-1744) verir; yetki ancak paketteki gerçek izinle anlaşılır.
- Süren aralık 15 saniyede bir yazılır, bu yüzden yeni site ekrana en çok 15 saniye geç gelir.
- Denenmeyen: iznin reddi, Brave.

**Karar (Fatih, 28 Aralık 2026):** Dia'da yalnızca süre sayılır. Gizli pencereyi ayırt etmenin başka yolu aranmadı.

- `Info.plist` içine izin açıklaması gerekir (`NSAppleEventsUsageDescription`).
- macOS izni her tarayıcı için ayrı sorar. İzin verilmezse yalnızca süre sayılır.
- **Gizli pencerenin sitesi kaydedilmez.** Tarayıcının bunu bildirip bildirmediği önce denenir. Dia'nın AppleScript tanımında gizli pencereyi anlatan bir özellik görünmedi. Ayırt edilemeyen tarayıcı için ne yapılacağı Fatih'e sorulur; sorulana kadar o tarayıcıda yalnızca süre sayılır.
- Yanıt vermeyen tarayıcı beklenmez; süre sınırı konur.
- Firefox adresini vermez, yalnızca süresi sayılır.

**Testler:** adresten site: `www.`, port, yerel dosya, boş sekme, tarayıcının kendi sayfaları.

**Tamam sayılır:** iki sitede birer dakika kalınca ikisi de dökümde görünür. Veritabanında tam adres ya da sayfa adı hiçbir satırda yoktur.

**README:** hangi tarayıcıların desteklendiği; site adlarının veritabanında ve yedekte **şifresiz** durduğu; kayıtların nasıl silineceği.

## Adım 5: Kapanış

**Durum:** bitti.
- 10 ekran görüntüsü uydurma verilerle çekildi: sekmeler değiştiği için eski 8'i yenilendi, 2 Aktivite görüntüsü eklendi.
- 0006 gerçek veritabanında zaten uygulanmış (salt okunur bakıldı). Yedek: `yedek-2026-12-28-asama6-adim4-oncesi`.
- Yeniden paketlenmedi: kod `7bbc7ed`'den beri aynı, yeni paket Fatih'in verdiği izinleri düşürebilirdi.

1. README: ekran görüntüleri (uydurma verilerle), İngilizce özet, yol haritasında işaret.
2. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
3. Gerçek veritabanının yedeği, 0006'nın yedeğin kopyasında programla denenmesi.
4. Paket: `pgrep -fl Algodit.app` boşsa `cd crates/app && cargo packager --release`. Fatih izinleri yeniler.
5. Yol haritasında aşama kalmıyor. Bu dosyanın yerine ne geleceği Fatih'e sorulur; README'de iki tema bekliyor.

---

## Değişmeyen kurallar

- **Gerçek veritabanı:** yeni paket ilk açılışta migration'ları Fatih'in verisine uygular. Paketten önce yedek alınır, migration yedeğin kopyasında programın kendisiyle denenir, tablo özetleri karşılaştırılır, Fatih'e haber verilir. Araçlar: `/Users/Shared/DBngin/postgresql/19.0_arm/bin/`. Yer: `~/Library/Application Support/Algodit/yedek-<tarih>-asama6-oncesi.dump`. Resimler yedeğe girmez, `resimler` klasörü ayrıca kopyalanır.
- **Aşama 5 paketi** 0003, 0004 ve 0005'i ilk açılışta uygular. 28 Aralık'ta gerçek veride yalnızca 0001 ve 0002 vardı; üçü yedeğin kopyasında denendi, eski tablolar birebir aynı kaldı.
- **Uygulanan migration değiştirilmez.** `sqlx` sağlama toplamına bakar ve program açılmaz. Düzeltme yeni dosyayla yapılır.
- **Deneme** yalnızca geçici veritabanı ve geçici `HOME` ile yapılır. Denemede Fatih'in gerçek pencere başlıkları ve adresleri ekrana ya da dosyaya yazdırılmaz.
- Sürücüde `⌘C`, `⌘X`, `⌘V`, **Kopyala** düğmesi ve `foreground on` kullanılmaz: Fatih'in panosuna ve ekranına dokunur.
- Commit, push, silme ve imza kimliği için önce sorulur. Commit mesajı Türkçe, Claude satırı yok.
- Test yalnızca saf hesaplara yazılır. Ekran kodu ham renk kullanmaz (`theme::Roles`).

## Bu aşamada yapılmayacaklar

- WakaTime'a veri göndermek ya da oradan almak, editör eklentisi, git dalı, klavye ve fare sayımı, ekran görüntüsü.
- Aktiviteyi işlere bağlamak. Aralıkların saati odak oturumlarıyla karşılaştırılabildiği için sonradan yeni tablo olmadan eklenebilir.

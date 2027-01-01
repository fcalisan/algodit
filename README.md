<p align="center"><img src="assets/icon/icon-512.png" width="128" alt="Algodit simgesi"></p>

# Algodit

İşlerini süreyle yöneten, puanla motive eden kişisel masaüstü programı. Rust, [GPUI](https://www.gpui.rs) ve PostgreSQL ile yazıldı. Tek kullanıcı içindir; veriler bilgisayarından çıkmaz. İnternete yalnızca eklediğin [müzik bağlantısı](#müzik-bağlantıları) bağlanır.

> **English:** Algodit is a personal, single-user desktop app for macOS. You add tasks with a time estimate, organise them in projects as a kanban board or a list, open several tasks and ideas side by side in their own windows, work in focus rounds, take breaks and earn one point per focused minute. Ideas can be captured from any app with a shortcut and turned into tasks later. An encrypted vault keeps passwords, contacts and private notes behind a master password, and one click backs up the database and the images. It can also track how long you spend in the apps you choose, with project and language for code editors and the site name for Chrome and Brave; nothing leaves your computer. A browser extension keeps chosen sites closed while you focus, and saves pages and images into your ideas and tasks. Built-in focus sounds, most of them generated on your computer, play only while the timer runs; YouTube, YouTube Music and SoundCloud links you add play in a small player window, the only part that goes online. A statistics view shows weekly and monthly focus, time per project and how your estimates held up. It comes with three themes: Windows 95, classic Mac and phosphor terminal. It is built with Rust, GPUI and PostgreSQL. The interface is in Turkish.

| Bugün | Odak |
|---|---|
| ![Bugün ekranı](assets/screenshots/bugun.png) | ![Odak ekranı](assets/screenshots/odak.png) |

| Board | İş detayı |
|---|---|
| ![Board ekranı](assets/screenshots/board.png) | ![İş detayı penceresi](assets/screenshots/detay.png) |

| Fikirler | Arama |
|---|---|
| ![Fikirler ekranı](assets/screenshots/fikirler.png) | ![Arama penceresi](assets/screenshots/arama.png) |

| Kasa | Kasa kaydı |
|---|---|
| ![Açık kasanın kayıt listesi](assets/screenshots/kasa.png) | ![Parolası noktalı duran kasa kaydı](assets/screenshots/kasa-kaydi.png) |

| Aktivite | Programın ayrıntısı |
|---|---|
| ![Bugün hangi programda ne kadar süre geçtiği](assets/screenshots/aktivite.png) | ![Kod editöründe proje ve dile göre süre](assets/screenshots/aktivite-ayrinti.png) |

| Klasik Mac teması | Fosfor terminal teması |
|---|---|
| ![Klasik Mac temasıyla Board](assets/screenshots/tema-mac.png) | ![Fosfor terminal temasıyla Odak](assets/screenshots/tema-fosfor.png) |

## Ne yapar

1. **İş eklersin.** `Rapor yaz 40dk` yazınca süreyi kendisi ayıklar. Ritim de yazabilirsin: `Rapor yaz 60dk 25-5`.
2. **Odaklanırsın.** Her kare bir dakikadır, geçen dakika açılır. Seçtiğin [programlar](#program-kilidi) ve [siteler](#site-kilidi) bu sırada kilitlidir, istersen bir [odak sesi](#odak-sesleri) ya da kendi [müzik bağlantın](#müzik-bağlantıları) çalar.
3. **Süre dolunca sorar:** iş bitti mi? Bitmediyse ek süre yazarsın.
4. **Mola verirsin.** Molayı uzatabilir, kısaltabilir ya da atlayabilirsin. Bitince üç kez zil çalar; bildirimi kaçırsan da duyarsın, sonraki tura başlayınca susar. Molada [Odak karnesi](#odak-karnesi) turun hangi programlarda geçtiğini gösterir.
5. **Puan toplarsın.** Bir odak dakikası bir puandır. Günlük hedef bir başaktır, puan geldikçe taneleri dolar. Geçmiş günlerin başakları [Tarla](#tarla)'da durur.

Süre ile ritim ayrıdır, istediğin gibi birleşir:

| Yazdığın | Nasıl çalışır |
|---|---|
| `Rapor yaz 100dk` | 100 dakika kesintisiz, sonra 25 dakika mola (%25) |
| `Rapor yaz 60dk 25-5` | 25 çalış, 5 dinlen, 25 çalış, 5 dinlen, 10 çalış |
| `Kitap oku` | Süresiz: sen bitirene kadar 25-5 turları |
| `Haftalık rapor 40dk her cuma` | 40 dakika, her cuma yeniden gelir |
| `Sunum provası 40dk yarın` | 40 dakika, yarının işi. `cuma`, `5 Ocak` ve `5 Ocak 2027` de olur |

Ana pencereyi kapatınca sayaç menü çubuğunda sürer. Program kapanırsa oturum duraklatılmış olarak geri gelir, en çok 15 saniye kaybolur. Bilgisayar uyurken odak süresi ilerlemez, mola ilerler.

### Odak karnesi

Tur bitince **Odak** sekmesinde dakika alanının yerine karne gelir: o turun süresi hangi programlarda geçti?

![Molada Odak karnesi: turun süresi programlara göre](assets/screenshots/karne.png)

- Yalnızca [Aktivite](#aktivite)'de seçtiğin programlar adıyla görünür. **Sayılmayan** satırı geri kalan süredir: seçmediğin programlar, Algodit'in kendisi ve 5 dakikayı aşan boşluklar.
- Duraklattığın süre karneye girmez.
- Programa tıklayınca editörde proje ve dil, Chrome ve Brave'de site görünür.
- Karne sonraki tur başlayana ya da gün dönene kadar durur, iş bitse de. 1 dakikadan kısa turun karnesi olmaz.
- Karne ayrıca saklanmaz, Aktivite kayıtlarından hesaplanır. Programın kayıtlarını silersen süresi **Sayılmayan**'a geçer.

### Odak sesleri

**Odak** sekmesinde sayacın altındaki **Ses** kutusundan seçilir, yanındaki kaydırıcıyla düzeyi ayarlanır. İkisi de hatırlanır.

| Tür | Sesler |
|---|---|
| Doğa | Yağmur, Deniz dalgaları, Dere, Şömine, Yaz gecesi |
| Gürültü | Kahverengi gürültü |
| Müzik | Lofi, Ağır lofi, Ambient, Klasik |
| Kilise havası | Katedral, Manastır, Derin org, Derin org (titreşimli), Yükseliş |

Ses yalnızca süre işlerken çalar. Duraklatınca, "İş bitti mi?" sorusunda ve molada kısılıp susar, devam edince kaldığı yerden sürer. Süre işlemiyorken bir ses seçersen ya da düzeyini değiştirirsen 6 saniyelik örnek çalar. Ne çaldığı durum çubuğunda yazar.

Klasik bir kayıttır, programın içindedir. Ötekiler bilgisayarında üretilir; internet gerekmez, dönerken ek yeri duyulmaz. Program ilk açılışta hepsini arka planda bir kez üretir (yaklaşık 15 saniye) ve `~/Library/Caches/Algodit` içinde saklar (yaklaşık 210 MB), sonra seçtiğin ses beklemeden başlar. Klasörü silersen yeniden üretilir.

Kilise havasındaki parçaların hızları araştırmalardan alındı. **Katedral** 10 saniyede bir kabarır, **Manastır**'da notalar 5 saniye sürer. **Derin org** ve **Yükseliş**'te orta sesler saniyede 16 kez hafifçe kısılır. Bu titreşim [bir çalışmada](https://arxiv.org/abs/1907.06909) dikkati çabuk dağılanlara yaradı, ötekilerde işe yaramadı. Rahatsız ederse başka ses seç.

### Müzik bağlantıları

YouTube, YouTube Music ve SoundCloud bağlantıları program içinde çalar. **Odak** sekmesinde **Bağlantılar**'a bas, adresi yapıştır, **Ekle**'ye bas. Hesap gerekmez.

- Eklenen bağlantı **Ses** listesinin başına gelir ve [odak sesleri](#odak-sesleri) gibi davranır: süre işlerken çalar, duraklatınca ve molada durur, düzeyi aynı kaydırıcıdandır.
- Müzik küçük bir oynatıcı penceresinde çalar. YouTube, oynatıcı görünmeden çalmayı yasaklar: pencereyi kapatınca ya da küçültünce müzik durur, geri getirince sürer. Başka bir pencerenin arkasında kalınca çalmayı sürdürür. Kapattığın pencere sonraki **Devam et**'te ya da **Ses** listesinden yeniden seçince açılır.
- Video, parça, liste ve canlı yayın çalar. Biten parça ya da liste başa döner. Adı, ilk çaldığında kendiliğinden yazılır.
- Çalmayan bağlantı ya kaldırılmıştır ya da sahibi başka yerde çalınmasına izin vermez; **Tarayıcıda aç** ile dinlenir. `on.soundcloud.com` kısa adresleri, **Sonra izle** ve beğeni listeleri çalmaz.
- Eklediğin bağlantı, `youtube.com` [kilitli](#site-kilidi) olsa da çalar. Kilit sürerken o sitenin yeni bağlantısı eklenmez; molada ya da siteye izin alınca eklenir. Oynatıcının içinden tıkladığın başka her şey tarayıcında açılır, orada kilit geçerlidir.
- Oynatıcı açıkken YouTube ya da SoundCloud'a bağlanılır, reklam çıkabilir. Algodit onlara iş, not ya da süre bilgisi göndermez, çerez saklamaz. YouTube oynatıcısı [YouTube Hizmet Şartları](https://www.youtube.com/t/terms)'na bağlıdır.

### Program kilidi

Odak sürerken dikkatini dağıtan programlar açılmaz. **Aktivite › Programlar**'da **Kilit** kutusunu işaretle; başta hiçbir program kilitli değildir.

![Kilitli programın neden ve ne kadar açılacağını soran pencere](assets/screenshots/kilit.png)

- Kilitli program öne gelince gizlenir ve küçük bir pencere **neden** ve **ne kadar** diye sorar. Sebep yazmadan açılmaz; `Esc` vazgeçer.
- **Süre yazarsan** (`15dk`, `1 sa`) dolunca program yeniden gizlenir. **Boş bırakırsan** iş bitene kadar açık kalır. İki durumda da sonraki iş kilitli başlar.
- Molada, "bitti mi?" sorusunda ve sıradaki turu beklerken kilit açıktır. Turu duraklatınca sürer.
- **Program kapatılmaz, yalnızca gizlenir:** kaydetmediğin iş durur. Bir an görünüp kaybolabilir. Kilit bitince kendiliğinden geri gelmez, Dock'tan açarsın.
- **Başla**'ya basınca açık duran kilitli programlar da gizlenir. Yarım kalan tur varken Algodit'i açınca da böyledir.
- Odak sürerken listeye kilit eklenir, listeden kilit kaldırılmaz.
- Kaç programın kilitli, hangisinin ne kadar açık olduğu Odak sekmesinin altında yazar. Algodit'ten çıkınca kilit de izinler de biter.
- Finder ve Algodit kilitlenmez. Kilit macOS'tan izin istemez.

### Site kilidi

Odak sürerken seçtiğin siteler tarayıcıda açılmaz. Program kilidiyle aynı kurallarla çalışır; sebep ve süre, sitenin yerine gelen sayfada sorulur.

![youtube.com yerine açılan kilit sayfası: neden ve ne kadar](assets/screenshots/site-kilidi.png)

**Kurulum**, her tarayıcıda bir kez:

1. **Ayarlar › Tarayıcı eklentisi**'nde **Kur**'a bas. Finder'da `eklenti` klasörü seçili açılır.
2. Tarayıcıda `chrome://extensions` sayfasını aç, **Geliştirici modu**'nu aç ve açık bırak.
3. `eklenti` klasörünü o sayfaya sürükle. Ayarlar'da **Bağlı** ve tarayıcının adı yazmalı.
4. **Aktivite › Siteler**'e kilitlenecek siteyi yaz: `youtube.com`. Adresi yapıştırsan da olur.

- **Yalnızca yazdığın ad kilitlenir:** `youtube.com` kilitliyken `music.youtube.com` açıktır, istersen onu da yazarsın. `www.` ayrı ad sayılmaz.
- **Başla**'ya basınca açık duran kilitli sekmeler de kilit sayfasına döner. Yarım doldurduğun form kaybolabilir.
- Kilit açılınca sekme eski adresine döner; arkadaki sekmeler sen onlara geçince döner.
- Site başka bir sayfanın içine gömülüyse (blogdaki YouTube videosu) kilitlenmez.
- Algodit kapanınca bütün siteler açılır. Yeni paket gelince eklenti kendini yeniler.
- **Tarayıcılar:** Chrome, Brave, Arc, Dia ve Opera Air için kurulur. Chrome'da denendi, Dia'da bağlandığı görüldü; Brave, Arc ve Opera Air daha denenmedi. Safari ve Firefox desteklenmez; onları Program kilidiyle bütünüyle kilitleyebilirsin.
- **Gizli pencerede** çalışması için eklentinin **Ayrıntılar** sayfasında gizli moda izin ver.
- **Eklentinin gördüğü:** tarayıcı "tarama geçmişini okuma" izni gösterir, çünkü eklenti kilitli siteyi bulmak için sekmelerin adresine bakar. Kilit için Algodit'e yalnızca izin istediğin sitenin adı, sebebin ve süren gider. Kaydettiğin sayfanın başlığı ve tam adresi de gider. Hepsi bilgisayarının içinde kalır.
- **İnternete yalnızca görsel için bağlanır:** eklediğin görseli kendi adresinden yeniden indirir.

### Sayfa ve görsel kaydetme

Site kilidinin eklentisi, tarayıcıdaki sayfayı ve görseli de Algodit'e kaydeder. Eklenti kuruluysa yapacak başka bir şey yoktur.

- **Sayfa:** araç çubuğundaki Algodit simgesine bas ya da sayfaya sağ tıklayıp **Sayfayı Algodit'e kaydet** de. Sayfa [Fikirler](#fikirler)'e düşer: başlığı fikrin adı olur, tam adresi notunda yazar ve tıklayınca açılır. İçeriği saklanmaz, aynı adres ikinci kez eklenmez.
- **Görsel:** görsele sağ tıklayıp **Görseli Algodit'e ekle** de. Algodit nereye ekleneceğini sorar; çalıştığın iş (yoksa bugünün ilk açık işi) seçili gelir, `Enter` yeter.

![Görselin ekleneceği işi, fikri ya da projeyi soran pencere](assets/screenshots/gorsel-ekle.png)

- İşte ve fikirde görsel notun sonuna eklenir. Projede ve **Yeni fikir**'de yeni bir fikir açılır; projeninki o projeye bağlı olur. Alt yazısı geldiği sitenin adıdır.
- **Site görseli vermiyorsa** ekranda görünen hâli alınır: boyutu ekrandaki kadardır, taşan kısmı gelmez. O da olmazsa pencere nedenini yazar. En çok 50 MB.
- Bazı siteler görselin üstünü görünmez bir katmanla örter; orada sağ tık menüsünde bu seçenek çıkmaz.
- **Kilit sayfasındayken** simgeye basınca kilitli sayfanın kendisi kaydedilir: siteyi açmadan sonraya bırakırsın.
- Simgenin üstündeki **✓** kaydedildi, **!** kaydedilemedi demektir; nedeni simgenin ipucunda yazar. Algodit kapalıyken kaydedilmez.

### Bugün ve bütün işler

**Bugün** sekmesinde, ekleme satırının yanındaki **Bugün | Tümü** düğmesi listeyi değiştirir. **Tümü**, projeli projesiz bütün işleri gün gün gösterir:

1. **Gecikmiş:** günü geçmiş, bitmemiş işler. Hangi günden kaldığı satırda yazar.
2. **Bugün**
3. **Gelecek:** yarın ve sonrası, en yakın gün üstte.
4. **Günü yok:** projede duran, gün verilmemiş işler.
5. **Geçmiş:** bitirdiklerin, bittiği güne göre, en yenisi üstte. Son 200 iş görünür; daha eskisini `⌘O` bulur.

![Bütün işler listesi: gecikmiş, bugün ve gelecek günler](assets/screenshots/tumu.png)

- Satırlar iki listede aynı çalışır: başlat, bitir, geri aç, çift tıklayıp detayını gör.
- İleri tarihli işi başlatırsan bugünün işi olur.
- İleri bir güne iş ekleyince durum çubuğu hangi güne gittiğini söyler.
- Hızlı eklemede gün, satırın sonunda ve adıyla yazılır. `5.1` orada gün sayılmaz, yoksa `Sürüm 1.2` gibi başlıklar bozulurdu; iş detayındaki **Gün** kutusu onu anlar.

### Tekrar eden işler

Tekrarı satırın sonuna yaz ya da iş detayındaki **Tekrar** kutusuna gir. Kutuyu boşaltmak tekrarı kaldırır.

| Yazdığın | Ne zaman gelir |
|---|---|
| `her gün` | Her gün |
| `hafta içi`, `her hafta sonu` | Pazartesiden cumaya; cumartesi ve pazar |
| `her cuma`, `her salı ve cuma` | Seçtiğin günler. Birden çok gün kısa görünür: `her sal, cum` |
| `her ayın 5'i` | Ayın o günü; `31` yazarsan kısa aylarda ayın son günü |

- **İşi bitirince sıradaki oluşur.** Notu, alt işleri, süresi, ritmi, kategorisi, projesi ve özel alanları aynı gelir; alt işler ve nottaki yapılacaklar işaretsiz başlar. Projedeki iş ilk sütuna düşer.
- **Kaçırdığın günler birikmez.** Bitirene kadar tek iş durur, sıradaki bugünden sonraki ilk uygun gündür.
- İlk günü bugün olmayan iş, günü gelince Bugün'de görünür; o zamana kadar **Tümü**'nde durur.
- Çalışırken eklediğin ek süre sonrakine geçmez; sonraki, işin ilk süresiyle başlar.
- Biten işi yeniden açarsan sıradaki silinir. Sıradakinde çalıştıysan ya da başlığını, notunu, alt işlerini değiştirdiysen kalır.
- Tekrar eden işi silmek tekrarı da bitirir, bu yüzden önce sorulur.

### Günün görevleri

Her gün başağın altında üç küçük görev durur. Koşulu dolan görev kendiliğinden işaretlenir ve günlük hedefin onda biri kadar bonus verir, yani başakta bir tane doldurur.

| Görev | Ne zaman gelir |
|---|---|
| Öğleden önce 1 iş bitir | Gün 11:00'den önce açıldıysa |
| 2 iş bitir | 11:00'den sonra açıldıysa |
| 40 dakika odaklan | Her gün; süre, hedefin %40'ını kazandıran dakikadır |
| Dünden kalan bir iş bitir | Günü geçmiş açık iş varsa |
| 25 dakikalık turu tamamla | Günü geçmiş iş yoksa; tur en az 25 dakika olmalı ve sonuna kadar gitmeli |

- Görevler o gün program ilk açıldığında seçilir, gün içinde değişmez. Program açık kaldıysa gece yarısı yenilenir.
- Kazanılan bonus geri alınmaz: işi yeniden açsan ya da silsen de kalır.
- Alt işler sayılmaz.

### Tarla

**Tarla** sekmesi her günün başağını yan yana gösterir. Her ay bir sıradır, bu ay en üsttedir; aşağı kaydırınca programı ilk açtığın aya kadar iner.

![Tarla: her ay bir sıra, her gün bir başak](assets/screenshots/tarla.png)

- Bir güne tıklayınca puanı, o günün hedefi, odak süresi ve tamamlanan görevleri altta yazar. `←` `→` günü, `↑` `↓` ayı değiştirir.
- **Geçmiş değişmez:** her gün kendi hedefiyle saklanır. Hedefini değiştirince yalnızca bugünün başağı yeniden ölçülür. İşi silsen de o günün puanı durur.
- Puansız gün boş topraktır. Yalnızca bugünün başağı baştan görünür.
- Gece yarısını aşan tur, başladığı günün başağını doldurur.
- O gün hangi işleri bitirdiğin **Bugün › Tümü**'ndedir.

### İstatistik

**Tarla** sekmesindeki **İstatistik** düğmesi bir haftanın ya da ayın odağını gösterir. **Hafta** ve **Ay** arasında geçilir; **Önceki**, **Sonraki** ya da `←` `→` başka haftaya ve aya gider.

![İstatistik: günlerin odağı, projeler ve tahminler](assets/screenshots/istatistik.png)

- **Günler:** her çubuk o günün odak süresidir, Tarla'daki süreyle aynıdır. Ayda sürenin yazması için çubuğun üstüne gel.
- **Fark:** süren hafta, geçen haftanın yalnızca aynı günleriyle karşılaştırılır; bitmiş hafta öncekinin tamamıyla. Aylar da böyledir. Kayıt önceki haftanın ya da ayın ortasında başladıysa fark yazmaz.
- **Projeler:** odağın projelere dağılımı. Projesi olmayan ve sonradan silinen işler ayrı satırdadır, böylece satırların toplamı haftanın odağını verir.
- **Tahminler:** o günlerde biten işlerde yazdığın süre ile odakta geçen süre. Tur sonunda eklediğin süre tahmine katılmaz. Süreyi iş detayından değiştirirsen yeni yazdığın tahmin sayılır.
- Süresi yazılmamış işler tahminlerde görünmez. Bir dakika bile odaklanmadan bitenlerin yalnızca sayısı yazar.
- Süren tur, bitince eklenir.

### Projeler ve board

- **Board** ekranında her projenin kendi sütunları vardır. Aynı işlere **Kanban** ya da **Liste** olarak bakarsın.
- Kartı sürükleyip sütununu ya da sırasını değiştirirsin. **Bitti** sütununa bırakmak işi bitirir, geri çekmek yeniden açar.
- Yeni iş, başlığı vurgulu olan sütuna eklenir. Başka sütunun başlığına tıklayınca hedef o olur.
- Board'daki iş, başlatınca ya da detayında gün verince **Bugün** listesine de girer.
- **Proje özellikleri** sütunları ve özel alanları düzenler: metin, sayı, tarih, onay, tek seçim, çoklu seçim, aralık.

### Pencereler

İş, fikir ve proje özellikleri kendi penceresinde açılır. Büyür, küçülür, birkaçı yan yana durur.

![Board, bir iş ve bir fikir ayrı pencerelerde](assets/screenshots/pencereler.png)

- Zaten açık olan işi yeniden açınca ikinci pencere gelmez, açık olan öne gelir.
- Pencerenin boyutu hatırlanır: iş, fikir ve proje için ayrı ayrı. Büyütülmüş hâli ve yeri hatırlanmaz; yeni pencere son açılanın biraz sağ altında durur, oraya sığmazsa ortada.
- **Ana pencereyi kapatınca ötekiler açık kalır.** `⌘1` ya da menü çubuğundaki simge ana pencereyi geri getirir; başka pencere açıkken Dock simgesi getirmez. Program yeniden açılınca yalnızca ana pencere gelir.
- **Başla** ana pencerede Odak'ı açar, işin penceresi yerinde durur; çalışırken nota yazabilirsin.
- İşi ya da fikri başka yerden silersen penceresi de kapanır.
- Kasa kaydı ve `⌘O` araması ana pencerenin içinde açılır.

### İş detayı

İşe çift tıkla; kendi penceresinde açılır. Notlar, alt işler, proje, sütun, kategori, süre, ritim, gün, tekrar ve projenin özel alanları buradadır. Yazdıkların kendiliğinden kaydedilir.

- Güne `yarın`, `cuma`, `5.1` ya da `5 Ocak 2027` yazabilirsin. İleri tarihli iş, günü gelince Bugün'de görünür; o zamana kadar **Tümü**'nde durur.
- Alt işler tek seviyedir, Bugün listesine girmez ve kendi başına tekrar etmez. Adını değiştirmek için çift tıkla; `Enter` kaydeder, `Esc` vazgeçer.
- Kategoriler bütün projelerde ortaktır, **Ayarlar**'da eklenir.

**Notlar** bloklardan oluşur: başlık, liste, yapılacak kutusu, alıntı, kod, [tablo](#tablolar), [şema](#şema-çizimi). Üstteki araç çubuğu seçili satırları ya da yazıyı biçimler; imlecin durduğu yerdeki biçimin düğmesi basılı görünür, üzerine gelince kısayolu çıkar. Satır başında `/` yazınca blok menüsü açılır; `/baslik` ya da `/yap` gibi yazarak süzersin. Şu kısaltmalar da çalışır:

| Yazdığın | Ne olur |
|---|---|
| `# `, `## `, `### ` | Başlık |
| `- `, `1. `, `[ ] ` | Madde, numara, yapılacak kutusu |
| `> `, ` ``` ` ve `Enter`, `---` ve `Enter` | Alıntı, kod, ayırıcı çizgi |
| `**kalın**`, `*eğik*`, `` `kod` ``, `~~çizili~~` | Yazı biçimi |

- Liste içinde `Tab` maddeyi içeri alır, `⇧Tab` dışarı. Satır başında `Backspace` işareti kaldırır, boş satırda `Enter` listeden ya da alıntıdan çıkar.
- Madde, numara ve yapılacak arasında geçince bütün liste değişir.
- Yapıştırdığın adres bağlantı olur; önce yazı seçersen o yazıya bağlanır. Tıklayınca tarayıcıda açılır; yazısını değiştirmek için imleci ok tuşlarıyla içine götür.
- Resim eklemek için araç çubuğundaki resim düğmesine bas, `/resim` yaz, kopyaladığın resmi `⌘V` ile yapıştır ya da dosyayı notun üstüne bırak. iPhone fotoğrafları (HEIC) da olur; en çok 50 MB.
- Resme tıklayınca araç çubuğu resmin araçlarına döner: yaslama, satıra yayma, kırpma, kopyalama, silme ve alt yazı. Boyutu alt köşesindeki tutamaçla değişir. Kırpma resmin aslına dokunmaz; `Kırp` düğmesine yeniden basınca tamamı görünür.
- Seçili resmi `⌘C` ya da araç çubuğundaki düğme kopyalar; başka programa resim olarak yapışır, kırptıysan kırpılmış haliyle. Algodit'te bir nota yapıştırınca boyu, yaslaması ve alt yazısı da gelir.
- Resme çift tıklayınca pencereye sığan en büyük boyda açılır, kırptıysan kırpılmış haliyle. Tıklayınca ya da `Esc` ile kapanır.
- Resimler `~/Library/Application Support/Algodit/resimler` klasöründe durur, notta yalnızca adresleri yazar. Nottan silinen resmin dosyası klasörde kalır.
- Notlar veritabanında Markdown olarak durur. Art arda boş satırlar kayıtta tek boşluğa iner.

### Tablolar

Notta `/tablo` yaz ya da araç çubuğundaki tablo düğmesine bas. Boş tablo ve üç hazır şablon var: **karşılaştırma**, **bütçe**, **haftalık plan**. İş, fikir ve kasa kaydı notlarında aynıdır.

- `Tab` sonraki, `⇧Tab` önceki hücreye geçer; son hücrede `Tab` yeni satır ekler. `Enter` alttaki hücreye iner, son satırda tablodan çıkar. Hücrenin içinde alt satıra `⇧Enter` ile geçilir.
- Hücreye sağ tıkla ya da imleç tablodayken düğmeye bas: satır ve sütun eklenir, silinir, taşınır. İlk satır başlıktır, yerinde kalır; silersen alttaki satır başlık olur.
- Sütunların eni yazıya göre ayarlanır; yer varsa kelime ortadan bölünmez. Bütçenin tutar sütunları sağa yaslıdır.
- Hücreye yazı ve yazı biçimi girer; liste, resim ya da başka bir tablo girmez. Yapıştırdığın satırlar hücrede alt alta durur.
- Hücreleri silmek içlerini boşaltır. Tabloyu kaldırmak için menüden **Tabloyu sil**'i seç.
- Toplama, sıralama ve sütun türü yoktur. Kopyaladığın Markdown tablosu yapıştırınca tablo olur.

### Şema çizimi

Notta `/şema` yaz ya da araç çubuğundaki şema düğmesine bas: çizim kendi penceresinde açılır, notta resim gibi durur. Sonra açmak için şemaya çift tıkla ya da seçip **Düzenle**'ye bas. İş ve fikir notlarındadır, kasada yoktur.

- **Çizim:** kutu, elips, düz yazı, ok ve serbest çizgi; renksiz ya da sekiz renkten biri. Kutudan kutuya çekilen ok ikisine bağlanır, kutuyu taşıyınca peşinden gelir.
- Yazmak için kutuya ya da oka çift tıkla. `Enter` bitirir, `⇧Enter` alt satıra geçer. Kutu yazıya göre büyür.
- **Diz** kutuları okların yönüne göre sıralar.
- Yazdığın ve çizdiğin kendiliğinden kaydedilir. Geri alma, pencere kapanınca sıfırlanır.
- Renkler temayla değişir. Şema [dışa aktarınca](#dışa-aktarma) her temada açık zeminlidir: PDF'in içinde, Markdown'da ayrı bir SVG dosyasıdır.

**Yazıdan şema** düğmesi yanda bir yazı kutusu açar. Her satıra bir bağlantı yaz, **Ekle**'ye ya da `⌘Enter`'a bas. **Nasıl yazılır?** aynı kuralları resimli örneklerle gösterir; örneği tek tıkla kutuya alırsın.

| Yazdığın | Ne olur |
|---|---|
| `Sipariş -> Ödeme -> Kargo` | Üç kutu, iki ok |
| `Ödeme -> Kargo: onay gelince` | Son okun üstünde yazı |
| `Müşteri -- Adres` | Ucu olmayan çizgi |
| `(Başla) -> Form` | Parantezli ad elips olur |
| `[Not: acil] -> Ekip` | İçinde `:` ya da `->` geçen ad |
| `Yedek kutu` | Oksuz tek kutu |

- Aynı ad aynı kutudur. Yazıyı yeniden ekleyince yalnızca yeni kutular ve oklar gelir; yazıdan sildiğin satırın kutusu çizimde kalır.
- Hatalı satır varsa hiçbir şey eklenmez, satırın numarası yazılır.

| Tuş | Çizim penceresinde |
|---|---|
| `S` `K` `E` `Y` `O` `C` | Seç, kutu, elips, yazı, ok, serbest çizgi |
| `⌘Z`, `⌘⇧Z` | Geri al, yinele |
| `⌘A`, `⌘D`, `⌫` | Hepsini seç, çoğalt, sil |
| `Enter` | Seçili şeklin yazısını yaz |
| Ok tuşları | Seçileni 10 piksel kaydır |
| `Esc` | Sırayla: yazıyı, seçimi, pencereyi kapat |

Boş yerden sürükleyince çevrelenen şekiller seçilir, `⇧` tık seçime ekler. İki parmakla kaydırınca sayfa gezer; yakınlaştırma yoktur. Çok büyük şema notta küçülerek görünür.

Şemalar veritabanında durur, notta yalnızca numaraları yazar. Notun içinde kopyalanan şema aynı şemadır: birini değiştirince öteki de değişir. Nottan silinen şema veritabanında kalır. Çizim penceresi, notun penceresi kapanınca ya da iş silinince açık kalır.

### Dışa aktarma

İşe, listede ya da kendi penceresinde, sağ tıkla: **Dışa aktar**, sonra **PDF olarak** ya da **Markdown olarak**. Nereye kaydedileceği sorulur, dosya bitince Finder'da gösterilir.

- İkisinin de düzeni aynıdır: proje, iş, alt işler, notlar, bağlı fikirler. Boş olan bölüm yazılmaz.
- İş bir projedeyse projenin adı, işin sütunu, biten iş sayısı ve özel alanlar başta durur.
- PDF A4'tür, resimler içindedir. Markdown'da resimler dosyanın yanındaki `<ad> resimleri` klasörüne kopyalanır; dosyayı taşırken klasörü de taşı.
- Kırpılmış resmin yalnızca görünen kısmı çıkar.

### Fikirler

Aklına geleni **Fikirler** ekranına yazıp `Enter`'a basarsın, sonra detaylandırırsın. [Tarayıcıdan kaydettiğin sayfalar](#sayfa-ve-görsel-kaydetme) da buraya düşer. Fikre çift tıklayınca notu ve projeleri açılır; not, iş detayındaki editörün aynısıdır.

**Başka bir programdayken** `⌃⌥F`'ye bas: farenin olduğu ekranda küçük bir not penceresi açılır. Yazıp `Enter`'a basınca fikir kaydedilir, pencere kapanır ve klavye önceki programa döner; `Esc` vazgeçer. `⇧Enter` alt satıra geçer: ilk satır fikrin adı, gerisi notu olur. Algodit'in ana penceresi kapalıyken de çalışır, programın açık olması yeterlidir. Veritabanına ulaşılamıyorsa pencere kapanmaz, yazın durur.

**Not, alındığı programla birlikte durur.** Kısayola bastığında önde olan programın adı pencerede yazar ve nota eklenir; istemezsen yanındaki **✕**'e bas. Altta orada aldığın son 5 not durur, tıklayınca açılır.

- Editörde proje klasörünün adı da eklenir. Bunun için **Erişilebilirlik** izni gerekir; burada sorulmaz, [Aktivite](#aktivite) için verdiysen çalışır. Klasör biliniyorsa altta o klasörün notları görünür, hangi editörde aldığın fark etmez.
- Klasörle aynı adlı bir projen varsa not ona bağlanır. İşe çevirince de o projenin Board'una gider.
- Fikirler'de **Alındığı yer** sütunu çıkar, sağ üstteki listeden tek programın ya da klasörün notlarına bakarsın. Programı olan not yoksa ikisi de görünmez.
- Satır başındaki `- `, `1. `, `[ ] `, `# ` ve `> ` notta biçim olur, tek başına duran adres bağlantı olur.
- Algodit öndeyken program yazılmaz. Tarayıcıda yalnızca tarayıcının adı yazılır, sitesi okunmaz.
- Program adını sonradan silmek için fikri aç, **Alındığı yer**'in yanındaki **✕**'e bas. Fikir silinince ya da işe çevrilince de silinir.

**İşe çevir** fikri listeden kaldırır, notuyla birlikte iş yapar. Başlık hızlı ekleme satırı gibi okunur: `Rapor yaz 40dk` adlı fikir 40 dakikalık iş olur.

- Fikir tek projeye bağlıysa iş o projenin ilk sütununa, değilse **Bugün**'e gider. Nereye gideceği düğmelerin yanında yazar.
- Birden çok projeye bağlı fikir işe çevrilince proje bağları silinir, çünkü bir iş tek projede durur.
- **İşe bağla** fikri var olan işlere bağlar. Bağlı fikirler işin detayında görünür, tıklayınca açılır. Fikir işe çevrilince bu bağlar da silinir.

### Arama

`⌘O` işleri, fikirleri ve projeleri tek kutuda arar; başlığa da nota da bakar. Ok tuşlarıyla seçip `Enter`'a basarsın: iş ve fikir kendi penceresinde, proje Board'da açılır.

- Önce başlığında, sonra yalnızca notunda geçenler gelir. En çok 20 sonuç görünür.
- Büyük küçük harf ve `ı` ile `i` ayrılmaz: `ışık` yazınca `IŞIK` da bulunur.
- Biten ve ileri tarihli işler de bulunur, alt işler aranmaz.

### Kasa

**Kasa** sekmesi gizli bilgilerin yeridir ve yalnızca ana parolayla açılır. İçindekiler veritabanına şifreli yazılır; parola hiçbir yerde saklanmaz.

Her kaydın başlığı, satırları ve notu vardır. Üç hazır şablondan biriyle başlarsın, sonra satır ekler ya da silersin:

| Düğme | Hazır satırlar |
|---|---|
| **Yeni giriş** | Site, Kullanıcı adı, Parola (gizli) |
| **Yeni kişi** | Telefon, E-posta, Adres |
| **Yeni not** | Yok, yalnızca not |

- Gizli satır noktalı durur, **Göster** açar. Başka bir satırı gizlemek için **Gizli satır ekle**'yi kullan.
- **Kopyala** satırın değerini panoya koyar; gizli satırı göstermeden de çalışır. Yazı 30 saniye sonra panodan silinir.
- Yazdıkların kendiliğinden kaydedilir. Hiçbir şey yazmadan kapattığın yeni kayıt saklanmaz.
- **Süz** kutusu başlığa, açık satırların değerine ve nota bakar; gizli satırların içinde aramaz. `⌘O` ise kasada hiç aramaz.
- Not, iş detayındaki editörün aynısıdır ama resim almaz: resimler şifresiz bir klasörde durur.

Kasa kendini korur:

- **Kendiliğinden kilitlenir:** kasaya 5 dakika dokunmazsan, bilgisayar uyuyunca, ana pencere kapanınca ve programdan çıkınca. Başka sekmede ya da programda çalışmak süreyi uzatmaz. Yazdığın son şey önce kaydedilir.
- **Kopyalanan yazı korunur:** kasadan `⌘C` ve `⌘X` ile alınan da 30 saniye sonra, program kapanırsa ya da bilgisayar uyursa hemen silinir. Araya başka bir şey kopyaladıysan ona dokunulmaz.
- Kopyalanan yazı iPhone'una gitmez. Pano geçmişi tutan programlara gizli olduğu bildirilir; çoğu buna uyar, uymayan yazıyı saklayabilir.
- **Koruyamadığı şey:** kasa açıkken bilgisayarı ele geçiren bir program. Kilitlenince anahtar bellekten silinir, ama ekranda açtığın yazıların izi Algodit kapanana kadar bellekte kalabilir.

Parola ve kurtarma kodu:

- Kasayı kurarken 32 karakterlik bir **kurtarma kodu** görünür. Kâğıda yaz: bir daha gösterilmez. Parolanı unutursan **Parolamı unuttum** ile bu kodu yazıp yeni parola koyarsın.
- **Parolayı ve kodu birlikte kaybedersen kayıtların bir daha açılamaz.** Kasayı sıfırlayıp baştan kurabilirsin: **Parolamı unuttum › Kodum da yok**, sonra kutuya `sıfırla` yaz. İçindeki bütün kayıtlar silinir. Parolayı ya da kodu bulma ihtimalin varsa önce [yedek al](#yedek): eski kasa yalnızca o yedekten açılır.
- Kodu bulan da kasayı açabilir. Kaybolduysa kasa açıkken **Yeni kurtarma kodu** al, eskisi geçersiz olur.
- Ana parola en az 10 karakterdir. Birkaç kelimelik bir cümle, kısa ve karışık bir paroladan daha güçlüdür.

Şifreleme: paroladan Argon2id ile anahtar türetilir, veriler XChaCha20-Poly1305 ile kapatılır. Veritabanını açan biri kaç kayıt olduğunu ve yaklaşık boylarını görür; başlıklar dahil içlerini göremez.

### Aktivite

**Aktivite** sekmesi, seçtiğin programlarda ne kadar süre geçtiğini gösterir. Bugünle açılır; **Önceki** ve **Sonraki** başka güne, **Son 7 gün** bugün dahil haftanın toplamına geçer. Başta hiçbir program seçili değildir: **Programlar** düğmesine basıp süresi sayılacakların **Süre** kutusunu işaretle. Yandaki **Kilit** kutusu [Program kilidi](#program-kilidi), **Siteler** düğmesi [Site kilidi](#site-kilidi) içindir.

- Yalnızca öndeki program sayılır. 5 saniyede bir bakılır, bu yüzden birkaç saniyelik geçişler gözden kaçabilir.
- 5 dakika tuşa ya da fareye dokunmazsan süre durur ve son dokunuşuna geri alınır. Video izlerken de böyledir. Bilgisayar uyurken süre işlemez.
- Algodit açık olduğu sürece sayar, penceresi kapalıyken de.
- Takibi durdurmak için programın **Süre** işaretini kaldır. Eski kayıtları durur.
- Kayıtları silmek için listede programa tıkla, sonra **Kayıtları sil**'e bas. Programın bütün günlerdeki kayıtları silinir ve geri getirilemez. Süresi sayılmıyor ve kilitli değilse adı ve kilit sebepleri de silinir. [Hızlı notlarda](#fikirler) yazan program adı silinmez.
- Aktivite puan kazandırmaz; puan yalnızca odak süresinden gelir.

**Editörlerde proje ve dil:** öndeki editörün pencere başlığından okunur, programa tıklayınca görünür. macOS bunun için **Erişilebilirlik** izni ister; ilk editörü seçince sorar. İzin vermezsen yalnızca süre sayılır.

- Dosya adı yalnızca dili bulmak için okunur, saklanmaz.
- Açık sekme bir dosya değilse dil boş kalır. Başlıkta neyin proje olduğu anlaşılmıyorsa proje de boş kalır.
- Tanınan editörler: Antigravity, VS Code, Cursor, Windsurf, Trae, Zed, Xcode, Android Studio, JetBrains, Sublime Text, Nova ve MacVim. Yalnızca Antigravity IDE ile denendi.
- **Yeni paketten sonra izin düşebilir:** paket kimliksiz imzalıdır, macOS her paketi başka program sanabilir. Aktivite sekmesi bunu söyler; **İzin ver**'e bas. Algodit listede açık görünüp çalışmıyorsa **−** ile sil, sonra yeniden ekle.
- Geri almak için Sistem Ayarları → Gizlilik ve Güvenlik → Erişilebilirlik'te Algodit'i kapat.

**Tarayıcılarda site:** öndeki tarayıcının açık sekmesinden yalnızca site adı alınır (`github.com`), programa tıklayınca görünür. macOS bunun için her tarayıcıya ayrı **Otomasyon** izni ister; tarayıcıyı seçince sorar. İzin vermezsen yalnızca süre sayılır.

- Sayfa adı ve adresin geri kalanı saklanmaz.
- Gizli pencerenin adresi istenmez, yalnızca süresi sayılır.
- Sitesi okunan tarayıcılar: Chrome ve Brave. Brave'le denenmedi. Dia ve Safari hangi pencerenin gizli olduğunu bildirmez, bu yüzden onların ve öteki tarayıcıların yalnızca süresi sayılır.
- Kapalı tarayıcı için izin sorulamaz. Tarayıcıyı biraz kullan, sonra Aktivite sekmesinde çıkan **İzin ver**'e bas. Yeni paketten sonra izin düşerse de aynısını yap.
- Geri almak için Sistem Ayarları → Gizlilik ve Güvenlik → Otomasyon'da Algodit'in altındaki tarayıcıyı kapat.

**Ne kaydedilir:** seçtiğin programın adı, kimliği ve hangi saatler arasında önde olduğu; editörlerde bir de proje klasörünün ve dilin adı, Chrome ve Brave'de site adı. Odak turlarının hangi saatler arasında sürdüğü, kilitli siteler, kilitli programı ya da siteyi ne zaman, neden ve ne kadar açtığın da yazılır. Seçmediğin programın adı yalnızca o öndeyken `⌃⌥F` ile not alırsan, o nota yazılır; editörse proje klasörü de okunur. Yazdıkların ve ekran görüntüsü alınmaz, editör dışındaki programların pencere başlığı okunmaz. Bu kayıtlar veritabanında ve yedekte **şifresiz** durur.

### Yedek

**Ayarlar**'daki **Yedek al**, veritabanını ve not resimlerini `~/Library/Application Support/Algodit/yedekler/<tarih-saat>` klasörüne kopyalar. İçinde `algodit.dump` ve `resimler` durur; yarıda kalan yedek bu adla görünmez.

- **Yedek aynı bilgisayarda durur.** Disk bozulursa o da gider; klasörü ara sıra başka bir diske kopyala. Finder'da `⇧⌘G` ile adresi yazınca açılır.
- Kasa yedekte de şifrelidir ve o günkü parola ya da kodla açılır. **Parolayı değiştirmek eski yedekleri korumaz:** eski parolayı bilen, eski yedeği açabilir.
- Eski yedekler kendiliğinden silinmez.

Geri yüklemek için yedeği boş bir veritabanına aç. Araçlar PostgreSQL'in `bin` klasöründedir:

```bash
createdb -h 127.0.0.1 -U postgres algodit_geri
pg_restore -h 127.0.0.1 -U postgres -d algodit_geri algodit.dump
```

Sonra `config.toml` içindeki adresin sonunu `algodit_geri` yap ve yedekteki `resimler` klasörünü eski yerine koy.

PostgreSQL Docker'daysa düğme `pg_dump`'ı bulamaz. O zaman dökümü bu komutla al, `resimler` klasörünü de kendin kopyala:

```bash
docker compose exec -T postgres pg_dump -U postgres --format=custom algodit > algodit.dump
```

### Tema

**Ayarlar**'daki **Tema** kutusundan seçilir: Windows 95, Klasik Mac ya da Fosfor terminal. Hemen uygulanır, program yeniden açılınca da durur.

Klasik Mac, 1990'ların System 7'sine benzer: sekmeler menü çubuğudur, Board'da yeni işin gideceği sütunun başlığı çizgilidir, biten işin kutusunda çarpı durur. Klasik Mac'in ve Fosfor'un yazı tipleri macOS'un içindedir, programla dağıtılmaz.

### Sağ tık menüsü

Sağ tıkladığın şey seçilir ve işlemleri farenin yanında açılır. Ok tuşları, `Enter` ve `Esc` de çalışır.

| Nereye | Neler var |
|---|---|
| İş (Bugün, Tümü, Board) | Başla, Detay, Bitir, Bugüne al, Yarına al, Proje, Kategori, Dışa aktar, Sil; Board'da Sütun |
| İşin penceresi | Bitir, Dışa aktar |
| Fikir | Detay, İşe çevir, Projeler, Sil |
| Proje adı ya da board'un boş yeri | Proje özellikleri, Kanban ya da Liste, Yeni proje, Projeyi sil |
| Alt iş (iş penceresinde) | Adını değiştir, Bitir, Sil |

Projedeki işin **Gününü kaldır** seçeneği de vardır; projesiz iş günsüz kalamaz. Notu, alt işi ya da tekrarı olan iş, notu olan fikir ve proje silinmeden önce sorulur.

### Kısayollar

| Tuş | Ne yapar |
|---|---|
| `⌘1` `⌘2` `⌘3` `⌘4` `⌘5` `⌘6` `⌘7` `⌘8` | Bugün, Board, Odak, Fikirler, Kasa, Aktivite, Tarla, Ayarlar |
| `⌃⌥F` | Her programdayken hızlı not |
| `⌘O` | Ara |
| `⌘N` | Yeni iş; Fikirler'de yeni fikir, Kasa'da yeni giriş |
| `⌘I` | Seçili işin, fikrin ya da kasa kaydının detayı; not yazarken eğik yazı |
| `⌘B` `⌘U` `⌘⇧X` `⌘E` | Notta kalın, altı çizili, üstü çizili, kod |
| `⌘⌥1` `⌘⌥2` `⌘⌥3` | Notta başlık |
| `⌘⌥4` `⌘⌥5` `⌘⌥6` | Notta yapılacak, madde, numara |
| `⌘Enter` | Nottaki yapılacağı işaretle |
| `⌘C`, `⌫`, `Enter`, `Esc` | Seçili resmi kopyala, sil, altına yaz, seçimi bırak (önizleme açıksa `Esc` onu kapatır) |
| Ok tuşları, `Enter`, `Boşluk` | Seç, başlat, bitir; Fikirler'de ve Kasa'da `Enter` seçileni açar |
| `Esc` | En üsttekini kapat: önizleme, soru ya da arama; hiçbiri yoksa işin, fikrin ya da projenin penceresi |
| `⌘W`, `⌘Q` | Öndeki pencereyi kapat, çık |

Çizim penceresinin tuşları [Şema çizimi](#şema-çizimi)'ndedir.

`⌘1`-`⌘8`, `⌘N` ve `⌘O` işin ya da fikrin penceresinde de çalışır: ana pencereyi öne getirir, kapalıysa açar.

`⌃⌥F` başka bir programdaysa **Ayarlar**'da uyarı çıkar; kısayol o zaman yalnızca Algodit öndeyken çalışır.

## Kurulum

macOS 13+, [rustup](https://rustup.rs) ve çalışan bir PostgreSQL gerekir. PostgreSQL yoksa: `docker compose up -d`

```bash
cargo run -p algodit
```

`algodit` veritabanı ve tabloları ilk açılışta oluşur. Adres `~/Library/Application Support/Algodit/config.toml` dosyasındadır; geliştirirken `DATABASE_URL` önceliklidir.

Uygulama paketi (`dist/Algodit.app`) için:

```bash
cargo install cargo-packager --locked
cd crates/app && cargo packager --release
```

Bildirimler için programı bu paketten aç; izin ilk **Başla**'da istenir. `cargo run` ile açılan program bildirim göstermez. Mac'te bir Odak modu açıksa (Uyku, Rahatsız Etme) bildirim sessizce Bildirim Merkezi'ne düşer; görmek için Sistem Ayarları → Odak bölümünde Algodit'e izin ver.

## Yapı

```
crates/core    İş kuralları ve veritabanı. Arayüzü bilmez.
crates/editor  Not editörü. Dışarıdan alındı, farkları src/lib.rs başında yazar.
crates/app     Pencere, ekranlar, menü çubuğu, tarayıcı köprüsü.
extension/     Tarayıcı eklentisi. Programa gömülür, Kur düğmesiyle yazılır.
themes/        Tema dosyaları: ham renkler ve görevleri.
```

Yeni tema için `themes/` altına bir JSON eklenir ve `crates/app/src/theme/mod.rs` içindeki `FILES` listesine yazılır; Ayarlar'da kendiliğinden görünür. Dosyadaki `style`, kenarların ve başlık çubuğunun biçimini seçer; bu çizimler `crates/app/src/components/` içindedir.

```bash
cargo test --workspace          # sayaç, mola, puan, görev, gün, tekrar, tarla, karne, program ve site kilidi, odak sesleri, müzik bağlantısı, istatistik, kaydedilen sayfa, hızlı not, şifreleme, aktivite, editör başlığı, site adı, metin ayıklama, not biçimleri, tablolar, şemalar, dışa aktarma ve pencere yeri
cargo clippy --workspace
```

Gerçek pencere bir betikle sürülebilir. Komut listesi `gpui-kit` belgelerindeki `driver` bölümündedir:

```bash
GPUI_KIT_DRIVER=stdin cargo run -p algodit --features driver < akis.txt
```

## Yol haritası

- [x] **Çekirdek döngü:** iş, sayaç, mola, puan, Windows 95 teması
- [x] **Board ve detay:** kanban ve liste görünümü, alt iş, kategori, özel alanlar
- [x] **Blok editör:** iş detayında başlık, liste ve yapılacak kutulu notlar
- [x] **Fikir bulutu ve challenge:** hızlı fikir yakalama, günlük görevler, arama
- [x] **Kasa:** şifreli gizli alan, tek tıkla yedek
- [x] **Aktivite takibi:** seçilen programların süresi, editörde proje ve dil, tarayıcıda site
- [x] **Tekrar eden işler:** her gün, hafta içi, haftanın ya da ayın günü
- [x] **Bütün işler:** gecikmiş, bugün, gelecek ve geçmiş, gün gün
- [x] **Tarla:** her gün bir başak, geçmiş günler durur
- [x] **Odak karnesi:** tur boyunca hangi programda ne kadar süre geçtiği
- [x] **Pencereler:** iş, fikir ve proje kendi penceresinde; büyür, küçülür, birkaçı birlikte durur
- [x] **Program kilidi:** odakta seçilen programlar sebepsiz açılmaz
- [x] **Site kilidi:** tarayıcı eklentisiyle, odakta seçilen siteler sebepsiz açılmaz
- [x] **Sayfa ve görsel kaydetme:** tarayıcıdan fikre, işe ve projeye
- [x] **Hızlı notlar:** öndeki programla ve projeyle ilişkili
- [x] **Odak sesleri:** yağmur, lofi, klasik, kilise havası; yalnızca süre işlerken çalar
- [x] **Müzik bağlantıları:** YouTube, YouTube Music ve SoundCloud, kendi penceresinde
- [x] **İstatistikler:** haftalık ve aylık odak, projeler, tahminler

Temalar:

- [x] **Klasik Mac:** Chicago yazısı, menü çubuğu, çizgili başlık, beyaz ve leylak
- [x] **Fosfor terminal:** koyu zemin, altın ve zümrüt, eş aralıklı yazı

İyileştirmeler, kullanırken çıkanlar:

- [x] **Mola bitiş sesi:** mola bitince program ses çalar; bildirim görünmese de duyulur
- [x] **Sağ tık menüsü:** Bugün, Board, Fikirler ve iş penceresinde işe, fikre, alt işe ya da projeye sağ tıklayınca hızlı işlemler açılır
- [x] **Pencereye uyan yazı:** nottaki uzun madde, numara ve yapılacak satırları pencerenin boyutuna göre alt satıra iner
- [x] **Dışa aktarma:** işe sağ tıklayınca detayı Markdown ya da PDF olarak kaydedilir
  - Hazır bir şablona yazılır; iş bir projeye aitse projenin bilgileri de içinde olur
- [x] **Alt işi hızlı düzenleme:** iş detayında alt işe çift tıklayınca düzenlenir
- [x] **Tablolar:** notta tablo; satır ve sütun eklenir, silinir, taşınır. Karşılaştırma, bütçe ve haftalık plan için hazır şablonlar
- [x] **Şema çizimi:** kutu, ok ve serbest çizgiyle çizim; yazıdan şema (`A -> B`) ve yazımını anlatan rehber
- [x] **Kasayı sıfırlama:** parola ve kurtarma kodu birlikte kaybolunca kasa sıfırlanıp yeniden kurulur; içindeki kayıtlar silinir
- [x] **Resim kopyalama:** iş detayına eklenen resim kopyalanır ve resim olarak yapıştırılır

## Lisans

[MIT](LICENSE). Not editörü [gpui-editor-ui](https://github.com/mattrbdr/gpui-editor-ui) kaynağından uyarlandı, o da [MIT](crates/editor/LICENSE) lisanslıdır. Klasik ses, Kimiko Ishizaka'nın çaldığı [Open Goldberg Variations](https://archive.org/details/OpenGoldbergVariations) kaydındandır ([CC0](https://creativecommons.org/publicdomain/zero/1.0/)). Arimo yazı tipi [SIL Open Font License](assets/fonts/Arimo-OFL.txt) ile dağıtılır.

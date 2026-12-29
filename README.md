<h1 align="center">Buğu</h1>

<p align="center">
  Windows 11 için hafif, cam görünümlü masaüstü.<br>
  Dock, dinamik ada, üst bar ve paneller. Rust ile yazıldı.
</p>

<p align="center"><img src="gorseller/masaustu.jpg" alt="Buğu masaüstü: üstte ada ve durum çubuğu, altta karlı dock, widget'lar ve gün yazısı" width="900"></p>

Buğu, Windows'un üstüne giyilir: görev çubuğunun yerine dock ve üst bar gelir. Windows dosyalarına dokunmaz,
kapatınca eski görünüm geri döner.

## Neler var

- **Dock:** simgeleri sürükleyerek sırala, sabitle, kaldır; üstüne dosya bırak, o uygulamayla açılsın; aradaki çizgiden boyutlandır, sonunda çöp kutusu. İki ekranda da durur
- **Sıvı cam:** kenarları arkasını büken gerçek cam; kırılma, bulanıklık, ışık ve saydamlık ayarlanır
- **Kendiliğinden gizlenme:** Windows çubuğun gizleniyorsa dock da gizlenir; sağ alt köşe masaüstünü gösterir
- **Bildirim ve ilerleme:** uygulamanın okunmamış sayısı kırmızı, indirmesi çubuk olarak dock simgesinde
- **Cin lambası efekti:** küçülen pencere macOS'taki gibi dock'taki simgesine akar
- **Dinamik ada:** üstüne gelince açılır; çalan müzik, şarkı sözleri, sayaç, dosya rafı ve bildirimler
- **Ses paneli:** ana ses, mikrofon ve her uygulama için ayrı ses; mikrofonu uygulama başına kapatma
- **Sistem paneli:** hangi program ne kadar işlemci ve RAM kullanıyor, tek tıkla kapatma
- **Hızlı arama:** uygulama, dosya ve hesap makinesi
- **Masaüstü widget'ları:** saat, hava, sistem, müzik, takvim, odak, su, gün yazısı ve şarkı sözü; tek tıkla hazır düzen
- **Arka planlar:** kodla çizilen kendi sahneleri, renge göre aranan galeri, favoriler, kendi resmin ya da videon; istersen kendiliğinden değişir
- **Dock stilleri ve fare okları:** cam, siyah, adalar, baloncuk, neon, yalın; yedi renkte ok
- **Yapay zeka:** ekrandan bir yer seç, sor; kendi anahtarınla ya da bilgisayarındaki Ollama ile
- **Pano geçmişi, ekrandan renk alma, birim çevirme**
- **Ayar paneli:** dosya açmadan her şey
- **Canlı ada ve mevsim süsleri:** boşken göz kırpar; dock ve ada mevsime göre kar, yaprak, ışık takar
- **Yapılacaklar ve hatırlatma:** "her pazartesi 09:00 rapor" ya da "10 dk sonra çayı kapat" yaz, saati gelince ada söyler
- **Başlat menüsü, takvim, hava durumu ve temalar**
- **Klavye:** paneller Tab ve ok tuşlarıyla da gezilir
- **Saatli bar:** her ekranda bir tane; uygulama büyüyünce sağ alta, dock'un hizasına iner, paneller oradan açılır
- **İki ekran:** ada her ekranda durur; tek olsun istersen ana ekranda oyun ya da büyük bir uygulama açılınca ada diğer ekrana geçer
- **Oyun modu, ekrandan yazı kopyalama, Alt ile pencere taşıma**

## Görseller

<p align="center"><img src="gorseller/paneller.jpg" alt="Hızlı ayarlar, yapay zeka, ayarlar ve arka planlar" width="900"></p>

<p align="center"><img src="gorseller/stil.jpg" alt="Fare okları, stil paneli ve altı dock stili" width="900"></p>

| Ses ve mikrofon | Sistem | Hızlı ayarlar |
| :---: | :---: | :---: |
| <img src="gorseller/ses.png" alt="Ses paneli" width="270"> | <img src="gorseller/sistem.png" alt="Sistem paneli" width="270"> | <img src="gorseller/hizli.png" alt="Hızlı ayarlar" width="270"> |

| Başlat menüsü | Takvim ve hava | Temalar |
| :---: | :---: | :---: |
| <img src="gorseller/baslat.png" alt="Başlat menüsü" width="380"> | <img src="gorseller/takvim.png" alt="Takvim ve hava durumu" width="220"> | <img src="gorseller/tema.png" alt="Temalar" width="220"> |

| Dinamik ada | Arama ve hesap makinesi |
| :---: | :---: |
| <img src="gorseller/ada.png" alt="Açık ada, müzik sayfası" width="420"> | <img src="gorseller/arama.png" alt="Arama kutusunda hesap" width="420"> |

## Kurulum

Windows 11 gerekir. Komutları PowerShell'de sırayla çalıştır.

### 1. Gerekenler (bir kez)

```powershell
winget install Git.Git
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Bitince PowerShell'i kapatıp yeniden aç.

### 2. İndir ve derle

```powershell
git clone https://github.com/akemi1tr/bugu.git
cd bugu
cargo build --release
```

### 3. Yerine koy ve başlat

```powershell
$hedef = "$env:LOCALAPPDATA\Programs\Bugu"
New-Item -ItemType Directory -Force $hedef | Out-Null
Copy-Item target\release\bugu.exe, BENIOKU.txt, gorev-cubugunu-geri-getir.bat, lisanslar $hedef -Recurse -Force
Start-Process "$hedef\bugu.exe" -WorkingDirectory $hedef
```

Bilgisayarla birlikte açılsın istersen: dock'ta boş bir yere sağ tık > **Windows ile başlat**.

### Güncelleme

Önce Buğu'yu kapat (**Ctrl + Alt + Shift + Q**), sonra:

```powershell
git pull
cargo build --release
```

Ardından 3. adımı tekrarla. Ayarların silinmez.

### Kaldırma

1. Dock'ta boş yere sağ tık > **Windows ile başlat** işaretini kaldır.
2. **Ctrl + Alt + Shift + Q** ile kapat.
3. `%LOCALAPPDATA%\Programs\Bugu` klasörünü sil. Ayarların ve notların da gitsin istersen `%APPDATA%\Bugu` klasörünü de sil.

### Görev çubuğu geri gelmezse

`gorev-cubugunu-geri-getir.bat` dosyasına çift tıkla.

## Kısayollar

| Tuş | İş |
| --- | --- |
| Win | Başlat menüsü |
| Win + A | Hızlı ayarlar |
| Win + S | Hızlı arama |
| Ctrl + Boşluk | Hızlı arama |
| Ctrl + Shift + Boşluk | Sistem paneli |
| Win + Ctrl + Y | Ekrandaki yazıyı kopyala |
| Win + Alt + V | Pano geçmişi |
| Win + Alt + A | Ekrandan yer seç, yapay zekaya sor |
| Win + Alt + C | Ekrandan renk al |
| Win + Ctrl + T | Pencereyi hep üstte tut / bırak |
| Alt + sürükle | Pencereyi neresinden tutarsan oradan taşı |
| Ctrl + Alt + Shift + Q | Buğu'yu kapat |

Bütün özellikler ve ayarlar: [BENIOKU.txt](BENIOKU.txt)

## İnternet ve gizlilik

Şehir seçmez; şarkı sözlerini, galeriyi ve yapay zekayı kullanmazsan Buğu internete hiç bağlanmaz.

- Şehir seçersen Open-Meteo'ya şehrin adı ve konumu gider.
- Sözleri açarsan lrclib.net'e şarkının adı, sanatçısı ve süresi gider.
- Galeriyi açarsan wallhaven.cc'ye yazdığın arama gider.
- Yapay zekaya yalnızca yolladığın soru ve seçtiğin ekran parçası gider. Anahtarın Windows'un şifrelemesiyle saklanır.
- Pano geçmişi yalnızca bellektedir, diske yazılmaz.

## Kod nerede ne

| Yer | İş |
| --- | --- |
| `src/ui` | Görünen parçalar: dock, üst bar, ada, paneller |
| `src/win` | Windows ile konuşan kısım |
| `src/gfx.rs`, `src/text.rs` | Çizim ve yazı |
| `src/config.rs` | Ayar dosyası |
| `src/scene.rs` | Kodla çizilen arka planlar |
| `src/ask.rs`, `src/gallery.rs` | Yapay zeka ve galeri istekleri |
| `src/preview.rs` | Windows olmadan resim olarak önizleme (`cargo run -- klasör`) |

Testler: `cargo test`

## Teşekkür

Yazı tipi Urbanist (OFL); lisansı [`lisanslar`](lisanslar) klasöründe. Simgeler Buğu'nun kendi çizimi: [`assets/icons`](assets/icons).
Camın kırılma hesabı [Kyant/AndroidLiquidGlass](https://github.com/Kyant0/AndroidLiquidGlass) ve
[shuding/liquid-glass](https://github.com/shuding/liquid-glass) incelenerek yazıldı.
Cin lambası efektinin yöntemi [Ciechan/BCGenieEffect](https://github.com/Ciechan/BCGenieEffect) ve
[crafter-station/Muelle](https://github.com/crafter-station/Muelle) incelenerek yazıldı.
Hava durumu verisi Open-Meteo.com (CC BY 4.0), şarkı sözleri lrclib.net.

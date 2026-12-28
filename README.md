<h1 align="center">Buğu</h1>

<p align="center">
  Windows 11 için hafif, cam görünümlü masaüstü.<br>
  Dock, dinamik ada, üst bar ve paneller. Rust ile yazıldı.
</p>

<p align="center"><img src="gorseller/masaustu.png" alt="Buğu masaüstü: üstte ada ve durum çubuğu, altta dock, sağda yapılacaklar" width="900"></p>

Buğu, Windows'un üstüne giyilir: görev çubuğunun yerine dock ve üst bar gelir. Windows dosyalarına dokunmaz,
kapatınca eski görünüm geri döner.

## Neler var

- **Dock:** simgeleri sürükleyerek sırala, sabitle, kaldır; üstüne dosya bırak, o uygulamayla açılsın. İki ekranda da durur
- **Dinamik ada:** çalan müzik, şarkı sözleri, sayaç, dosya rafı ve bildirimler
- **Ses paneli:** ana ses, mikrofon ve her uygulama için ayrı ses; mikrofonu uygulama başına kapatma
- **Sistem paneli:** hangi program ne kadar işlemci ve RAM kullanıyor, tek tıkla kapatma
- **Hızlı arama:** uygulama, dosya ve hesap makinesi
- **Yapılacaklar ve hatırlatma:** "her pazartesi 09:00 rapor" ya da "10 dk sonra çayı kapat" yaz, saati gelince ada söyler
- **Başlat menüsü, takvim, hava durumu ve temalar**
- **Klavye:** paneller Tab ve ok tuşlarıyla da gezilir
- **Saatli bar:** her ekranda bir tane; uygulama büyüyünce sağ alta, dock'un hizasına iner, paneller oradan açılır
- **İki ekran:** ana ekranda oyun ya da büyük bir uygulama açılınca ada diğer ekrana geçer
- **Oyun modu, ekrandan yazı kopyalama, Alt ile pencere taşıma**

## Görseller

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
| Ctrl + Boşluk | Hızlı arama |
| Ctrl + Shift + Boşluk | Sistem paneli |
| Win + Ctrl + Y | Ekrandaki yazıyı kopyala |
| Win + Ctrl + T | Pencereyi hep üstte tut / bırak |
| Alt + sürükle | Pencereyi neresinden tutarsan oradan taşı |
| Ctrl + Alt + Shift + Q | Buğu'yu kapat |

Bütün özellikler ve ayarlar: [BENIOKU.txt](BENIOKU.txt)

## İnternet ve gizlilik

Şehir seçmez ve şarkı sözlerini açmazsan Buğu internete hiç bağlanmaz. Şehir seçersen hava durumu için
Open-Meteo'ya şehrin adı ve konumu, sözleri açarsan lrclib.net'e şarkının adı, sanatçısı ve süresi gider.

## Kod nerede ne

| Yer | İş |
| --- | --- |
| `src/ui` | Görünen parçalar: dock, üst bar, ada, paneller |
| `src/win` | Windows ile konuşan kısım |
| `src/gfx.rs`, `src/text.rs` | Çizim ve yazı |
| `src/config.rs` | Ayar dosyası |
| `src/preview.rs` | Windows olmadan resim olarak önizleme (`cargo run -- klasör`) |

Testler: `cargo test`

## Teşekkür

Yazı tipi Urbanist (OFL), simgeler Phosphor (MIT); lisansları [`lisanslar`](lisanslar) klasöründe.
Hava durumu verisi Open-Meteo.com (CC BY 4.0), şarkı sözleri lrclib.net.

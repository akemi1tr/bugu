# Buğu

Windows 11 için hafif, cam görünümlü masaüstü: dock, dinamik ada, üst bar ve paneller.
Rust ile yazıldı. İşi yokken işlemciyi hiç kullanmaz.

Kullanım ve bütün ayarlar: [BENIOKU.txt](BENIOKU.txt)

## Derleme

Windows'ta [Rust](https://rustup.rs) kurulu olsun, sonra bu klasörde:

```
cargo build --release
```

Program `target\release\bugu.exe` olarak çıkar. İlk açılışta ayarlarını `%APPDATA%\Bugu` klasörüne yazar.

Bir sorun olursa `gorev-cubugunu-geri-getir.bat` Windows'un kendi görev çubuğunu geri getirir.
Açıkken kapatmak için: Ctrl + Alt + Shift + Q.

## Kod nerede ne

| Yer | İş |
| --- | --- |
| `src/ui` | Görünen parçalar: dock, üst bar, ada, paneller |
| `src/win` | Windows ile konuşan kısım |
| `src/gfx.rs`, `src/text.rs` | Çizim ve yazı |
| `src/config.rs` | Ayar dosyası |
| `src/preview.rs` | Windows olmadan resim olarak önizleme (`cargo run -- klasör`) |

Yazı tipi Urbanist (OFL), simgeler Phosphor (MIT); lisansları `lisanslar` klasöründe.

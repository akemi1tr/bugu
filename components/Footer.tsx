import Link from 'next/link'
import Image from 'next/image'

export default function Footer() {
  return (
    <footer className="bg-[var(--bg-primary)] mt-16 border-t border-[var(--border-primary)] relative overflow-visible z-50">
      <div className="container mx-auto px-4 py-8 relative">
        <div className="grid grid-cols-1 md:grid-cols-12 gap-6 mb-6">
          <div className="col-span-12 md:col-span-5 relative">
            <div className="absolute -bottom-8 -left-4 w-48 h-48 sm:w-56 sm:h-56 md:w-64 md:h-64 lg:w-72 lg:h-72">
              <Image
                src="/footer.png"
                alt="Wikie Mascot Reading"
                fill
                className="object-contain"
              />
            </div>
          </div>

          <div className="col-span-6 md:col-span-4">
            <h3 className="text-[var(--text-primary)] font-semibold mb-3">Hızlı Linkler</h3>
            <div className="grid grid-cols-2 gap-x-4 gap-y-2 text-sm">
              <Link href="/" className="text-gray-400 hover:text-[var(--text-primary)] transition-colors">Ana Sayfa</Link>
              <Link href="/manga" className="text-gray-400 hover:text-[var(--text-primary)] transition-colors">Manga</Link>
              <Link href="/webtoon" className="text-gray-400 hover:text-[var(--text-primary)] transition-colors">Webtoon</Link>
              <Link href="/series" className="text-gray-400 hover:text-[var(--text-primary)] transition-colors">Kategoriler</Link>
            </div>
          </div>

          <div className="col-span-6 md:col-span-3">
            <h3 className="text-[var(--text-primary)] font-semibold mb-3">Yasal</h3>
            <ul className="space-y-2 text-sm">
              <li><Link href="/privacy" className="text-gray-400 hover:text-[var(--text-primary)] transition-colors">Gizlilik</Link></li>
              <li><Link href="/terms" className="text-gray-400 hover:text-[var(--text-primary)] transition-colors">Kullanım Koşulları</Link></li>
              <li><Link href="/contact" className="text-gray-400 hover:text-[var(--text-primary)] transition-colors">İletişim</Link></li>
            </ul>
          </div>
        </div>

        <div className="border-t border-[var(--border-primary)] pt-4 text-center">
          <p className="text-gray-500 text-xs">
            © 2025 Wikie Scans. Tüm hakları saklıdır.
          </p>
        </div>
      </div>
    </footer>
  )
}

'use client'

import Link from 'next/link'
import { motion } from 'framer-motion'

export default function NotFound() {
  return (
    <div className="min-h-screen bg-[var(--bg-primary)] flex items-center justify-center px-4">
      <div className="text-center max-w-2xl mx-auto">
        <motion.div
          initial={{ scale: 0, rotate: -180 }}
          animate={{ scale: 1, rotate: 0 }}
          transition={{ duration: 0.8, type: "spring", stiffness: 100 }}
          className="mb-8"
        >
          <div className="relative">
            <h1 className="text-[12rem] md:text-[16rem] font-bold text-[var(--accent)]/20 leading-none">
              404
            </h1>
            <div className="absolute inset-0 flex items-center justify-center">
              <img 
                src="/mascot.png" 
                alt="Wikie Maskot" 
                className="w-32 h-32 md:w-40 md:h-40 object-contain opacity-80"
              />
            </div>
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 30 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.3 }}
          className="space-y-6"
        >
          <h2 className="text-3xl md:text-4xl font-bold text-[var(--text-primary)] mb-4">
            Sayfa Bulunamadı
          </h2>
          
          <p className="text-lg text-[var(--text-secondary)] mb-8 leading-relaxed">
            Aradığınız sayfa mevcut değil veya taşınmış olabilir. 
            <br className="hidden md:block" />
            Ana sayfaya dönerek yeni hikayeler keşfedebilirsiniz.
          </p>

          <div className="flex flex-col sm:flex-row gap-4 justify-center items-center">
            <Link
              href="/"
              className="group relative px-8 py-4 bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] text-white rounded-2xl font-semibold text-lg transition-all duration-300 hover:shadow-xl hover:shadow-[var(--accent)]/25 hover:scale-105"
            >
              <span className="relative z-10 flex items-center gap-2">
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
                </svg>
                Ana Sayfaya Dön
              </span>
            </Link>

            <Link
              href="/seriler"
              className="group px-8 py-4 bg-[var(--bg-secondary)] text-[var(--text-primary)] rounded-2xl font-semibold text-lg border border-[var(--border-primary)]/30 transition-all duration-300 hover:bg-[var(--bg-tertiary)] hover:scale-105"
            >
              <span className="flex items-center gap-2">
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 6.253v13m0-13C10.832 5.477 9.246 5 7.5 5S4.168 5.477 3 6.253v13C4.168 18.477 5.754 18 7.5 18s3.332.477 4.5 1.253m0-13C13.168 5.477 14.754 5 16.5 5c1.746 0 3.332.477 4.5 1.253v13C19.832 18.477 18.246 18 16.5 18c-1.746 0-3.332.477-4.5 1.253" />
                </svg>
                Serileri Keşfet
              </span>
            </Link>
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          transition={{ duration: 0.6, delay: 0.6 }}
          className="mt-12"
        >
          <div className="bg-[var(--bg-secondary)] rounded-2xl p-6 border border-[var(--border-primary)]/30">
            <h3 className="text-xl font-bold text-[var(--text-primary)] mb-4">
              Popüler Kategoriler
            </h3>
            <div className="flex flex-wrap gap-3 justify-center">
              {['Aksiyon', 'Romantik', 'Komedi', 'Dram', 'Fantezi', 'Bilim Kurgu'].map((category) => (
                <Link
                  key={category}
                  href={`/kategori/${category.toLowerCase()}`}
                  className="px-4 py-2 bg-[var(--accent)]/10 text-[var(--accent)] rounded-lg text-sm font-medium border border-[var(--accent)]/20 hover:bg-[var(--accent)]/20 transition-colors duration-200"
                >
                  {category}
                </Link>
              ))}
            </div>
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.9 }}
          className="mt-8 text-[var(--text-passive)] text-sm"
        >
          <p>Hata Kodu: 404 | Sayfa Bulunamadı</p>
        </motion.div>
      </div>
    </div>
  )
}
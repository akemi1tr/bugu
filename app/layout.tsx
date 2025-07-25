import type { Metadata } from "next";
import { Inter } from "next/font/google";
import "./globals.css";
import Header from "@/components/Header";
import Footer from "@/components/Footer";
import { ToastProvider } from "@/context/ToastContext";
import LoadingScreen from "@/components/LoadingScreen";
import MobileNav from '@/components/MobileNav'
import { headers } from 'next/headers'

const inter = Inter({ subsets: ['latin'] })

export const metadata: Metadata = {
  title: {
    default: 'Wikie - Webtoon & Manga Oku | Türkçe Webtoon ve Manga Okuma Sitesi',
    template: '%s | Wikie'
  },
  description: 'En popüler webtoon ve mangaları Türkçe oku. Solo Leveling, One Piece, Tower of God ve daha fazlası. Ücretsiz manga ve manhwa okuma platformu.',
  keywords: ['webtoon', 'manga', 'manhwa', 'manhua', 'türkçe manga', 'solo leveling', 'one piece', 'tower of god', 'manga oku', 'webtoon oku'],
  authors: [{ name: 'Wikie' }],
  creator: 'Wikie',
  publisher: 'Wikie',
  formatDetection: {
    email: false,
    address: false,
    telephone: false,
  },
  metadataBase: new URL('https://wikie.com'),
  alternates: {
    canonical: '/',
  },
  viewport: {
    width: 'device-width',
    initialScale: 1,
    maximumScale: 5,
  },
  themeColor: '#dc2626',
  appleWebApp: {
    capable: true,
    statusBarStyle: 'default',
    title: 'Wikie',
  },
  manifest: '/manifest.json',
  openGraph: {
    title: 'Wikie - Webtoon & Manga Oku',
    description: 'En popüler webtoon ve mangaları Türkçe oku. Solo Leveling, One Piece, Tower of God ve daha fazlası.',
    url: 'https://wikie.com',
    siteName: 'Wikie',
    locale: 'tr_TR',
    type: 'website',
    images: [
      {
        url: '/og-image.jpg',
        width: 1200,
        height: 630,
        alt: 'Wikie - Webtoon & Manga Oku',
      },
    ],
  },
  twitter: {
    card: 'summary_large_image',
    title: 'Wikie - Webtoon & Manga Oku',
    description: 'En popüler webtoon ve mangaları Türkçe oku. Solo Leveling, One Piece, Tower of God ve daha fazlası.',
    images: ['/og-image.jpg'],
  },
  robots: {
    index: true,
    follow: true,
    googleBot: {
      index: true,
      follow: true,
      'max-video-preview': -1,
      'max-image-preview': 'large',
      'max-snippet': -1,
    },
  },
}

export default async function RootLayout({
  children,
}: {
  children: React.ReactNode
}) {
  const headersList = await headers()
  const pathname = headersList.get('x-pathname') || ''
  const isAdminPanel = pathname.startsWith('/admin-panel')

  return (
    <html lang="tr">
      <body className={`${inter.className} flex flex-col min-h-screen`}>
        <ToastProvider>
          <LoadingScreen />
          <Header />
          <main className="flex-grow flex flex-col">
            {children}
          </main>
          {!isAdminPanel && <Footer />}
          {!isAdminPanel && <MobileNav />}
        </ToastProvider>
      </body>
    </html>
  )
}

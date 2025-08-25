'use client'

import { useState, useEffect } from 'react'
import { useParams, useRouter } from 'next/navigation'
import Link from 'next/link'
import CommentSystem from '../../../../../components/CommentSystem'
import ReaderSettings from '../../../../../components/ReaderSettings'

interface Series {
  id: number
  title: string
  slug: string
  image: string
  chapter: string
  totalPages: number
  genre: string[]
}

interface CommentData {
  id: number
  username: string
  avatar: string
  content: string
  date: string
  likes: number
  dislikes: number
  replies: CommentData[]
  spoiler: boolean
  userTag?: 'Admin' | 'Wikie' | 'Premium' | 'Editör' | 'Çevirmen'
}

export default function ReadChapterPage() {
  const params = useParams()
  const router = useRouter()
  const { slug, chapternum } = params
  const [series, setSeries] = useState<Series | null>(null)
  const [currentChapter, setCurrentChapter] = useState<number>(parseInt(chapternum as string))
  const [comments, setComments] = useState<CommentData[]>([])
  const [loading, setLoading] = useState(true)
  const [showControls, setShowControls] = useState(true)
  const [currentImageIndex, setCurrentImageIndex] = useState(0)
  const [showScrollToTop, setShowScrollToTop] = useState(false)
  const [lastScrollY, setLastScrollY] = useState(0)
  const [showMobileNav, setShowMobileNav] = useState(true)
  const [showChapterDropdown, setShowChapterDropdown] = useState(false)
  const [showTopNav, setShowTopNav] = useState(true)
  const [showBottomNav, setShowBottomNav] = useState(true)
  const [showReaderSettings, setShowReaderSettings] = useState(false)
  const [readingMode, setReadingMode] = useState('webtoon')
  const [zoomLevel, setZoomLevel] = useState(100)
  const [currentPageIndex, setCurrentPageIndex] = useState(0)
  const [readerTheme, setReaderTheme] = useState('default')

  const chapterImages = [
    'https://images.unsplash.com/photo-1578662996442-48f60103fc96?w=800&h=1200&fit=crop',
    'https://images.unsplash.com/photo-1550745165-9bc0b252726f?w=800&h=1200&fit=crop',
    'https://images.unsplash.com/photo-1571019613454-1cb2f99b2d8b?w=800&h=1200&fit=crop',
    'https://images.unsplash.com/photo-1570303345338-e1f0eddf4946?w=800&h=1200&fit=crop',
    'https://images.unsplash.com/photo-1578662996442-48f60103fc96?w=800&h=1200&fit=crop&q=80',
    'https://images.unsplash.com/photo-1550745165-9bc0b252726f?w=800&h=1200&fit=crop&q=80',
    'https://images.unsplash.com/photo-1571019613454-1cb2f99b2d8b?w=800&h=1200&fit=crop&q=80',
    'https://images.unsplash.com/photo-1570303345338-e1f0eddf4946?w=800&h=1200&fit=crop&q=80'
  ]

  useEffect(() => {
    const savedSettings = localStorage.getItem('readerSettings')
    if (savedSettings) {
      const settings = JSON.parse(savedSettings)
      setReadingMode(settings.readingMode || 'webtoon')
      setZoomLevel(settings.zoomLevel || 100)
      setReaderTheme(settings.theme || 'default')
    }
  }, [])

  useEffect(() => {
    async function loadSeries() {
      try {
        const response = await fetch('/data/series.json')
        const data: Series[] = await response.json()
        const foundSeries = data.find(s => s.slug === slug)
        setSeries(foundSeries || null)
        
        setComments([
          {
            id: 1,
            username: 'Outworld',
            avatar: '/mascot.png',
            content: 'çok değil 1-2 bölüme büyükbabayı görürüz gibi Yeon-Woo da parti hazırlıklarına başlar umarım gelecek bölüm bol bol kol koparacağız sonuçta',
            date: new Date(Date.now() - 3 * 60 * 60 * 1000).toISOString(),
            likes: 89,
            dislikes: 0,
            spoiler: false,
            replies: []
          },
          {
            id: 2,
            username: 'Pandora',
            avatar: '/mascot.png',
            content: 'Ellerinize sağlık teşekkür ederim.',
            date: new Date(Date.now() - 3 * 60 * 60 * 1000).toISOString(),
            likes: 12,
            dislikes: 0,
            spoiler: false,
            userTag: 'Admin',
            replies: []
          }
        ])
        
        setLoading(false)
      } catch (error) {
        console.error('Seri yüklenemedi:', error)
        setLoading(false)
      }
    }
    loadSeries()
  }, [slug])

  useEffect(() => {
    const handleStorageChange = () => {
      const savedSettings = localStorage.getItem('readerSettings')
      if (savedSettings) {
        const settings = JSON.parse(savedSettings)
        setReadingMode(settings.readingMode || 'webtoon')
        setZoomLevel(settings.zoomLevel || 100)
        setReaderTheme(settings.theme || 'default')
      }
    }

    window.addEventListener('storage', handleStorageChange)
    return () => window.removeEventListener('storage', handleStorageChange)
  }, [])

  const handleSettingsChange = (settings: { readingMode: string; zoomLevel: number; theme: string }) => {
    setReadingMode(settings.readingMode)
    setZoomLevel(settings.zoomLevel)
    setReaderTheme(settings.theme)
  }

  useEffect(() => {
    const header = document.querySelector('header') as HTMLElement
    const mobileNav = document.querySelector('nav[class*="MobileNav"]') as HTMLElement
    
    if (header) {
      header.style.display = ''
    }
    if (mobileNav) {
      mobileNav.style.transition = 'transform 0.3s ease-in-out'
      mobileNav.style.transform = showBottomNav ? 'translateY(0)' : 'translateY(100%)'
      mobileNav.style.visibility = showBottomNav ? 'visible' : 'hidden'
    }

    return () => {
      if (header) {
        header.style.display = ''
      }
      if (mobileNav) {
        mobileNav.style.transform = ''
        mobileNav.style.transition = ''
        mobileNav.style.visibility = ''
      }
    }
  }, [showBottomNav])

  useEffect(() => {
    let tapTimer: NodeJS.Timeout
    let tapCountRef = 0
    
    const handleTap = () => {
      tapCountRef += 1
      
      clearTimeout(tapTimer)
      tapTimer = setTimeout(() => {
        if (tapCountRef === 1) {
          scrollToNextImage()
          setShowBottomNav(false)
        } else if (tapCountRef >= 2) {
          setShowControls(prev => !prev)
          setShowBottomNav(prev => !prev)
        }
        tapCountRef = 0
      }, 300)
    }

    const handleClick = (e: MouseEvent) => {
      const target = e.target as HTMLElement
      const imageContainer = target.closest('main')
      if (imageContainer && !target.closest('button') && !target.closest('a') && !target.closest('textarea') && !target.closest('.comment-system') && !target.closest('input') && !target.closest('label') && !target.closest('[role="button"]') && !target.closest('.comment-form-controls')) {
        e.preventDefault()
        handleTap()
      }
    }

    document.addEventListener('click', handleClick)
    return () => {
      document.removeEventListener('click', handleClick)
      clearTimeout(tapTimer)
    }
  }, [currentImageIndex])

  useEffect(() => {
    const handleScroll = () => {
      const currentScrollY = window.scrollY
      
      setShowScrollToTop(currentScrollY > 300)
      
      if (currentScrollY > lastScrollY && currentScrollY > 100) {
       
        setShowMobileNav(false)
        setShowTopNav(false)
        
      
        const mobileNav = document.querySelector('nav[class*="fixed bottom-0"]') as HTMLElement
        if (mobileNav) {
          mobileNav.style.transform = 'translateY(100%)'
          mobileNav.style.transition = 'transform 0.3s ease-in-out'
        }
      } else if (currentScrollY < lastScrollY) {
      
        setShowMobileNav(true)
        setShowTopNav(true)
        setShowBottomNav(true)
        
      
        const mobileNav = document.querySelector('nav[class*="fixed bottom-0"]') as HTMLElement
        if (mobileNav) {
          mobileNav.style.transform = 'translateY(0)'
          mobileNav.style.transition = 'transform 0.3s ease-in-out'
        }
      }
      
      setLastScrollY(currentScrollY)
    }

    window.addEventListener('scroll', handleScroll, { passive: true })
    return () => window.removeEventListener('scroll', handleScroll)
  }, [lastScrollY])

  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      const target = event.target as Element
      if (!target.closest('.chapter-dropdown')) {
        setShowChapterDropdown(false)
      }
    }

    if (showChapterDropdown) {
      document.addEventListener('mousedown', handleClickOutside)
    }

    return () => {
      document.removeEventListener('mousedown', handleClickOutside)
    }
  }, [showChapterDropdown])

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (readingMode === 'manga') {
        switch (event.key) {
          case 'ArrowLeft':
            event.preventDefault()
            goToPrevPage()
            break
          case 'ArrowRight':
            event.preventDefault()
            goToNextPage()
            break
          case 'ArrowUp':
            event.preventDefault()
            handlePrevChapter()
            break
          case 'ArrowDown':
            event.preventDefault()
            handleNextChapter()
            break
        }
      }
    }

    document.addEventListener('keydown', handleKeyDown)
    return () => document.removeEventListener('keydown', handleKeyDown)
  }, [readingMode, currentPageIndex, currentChapter])

  const scrollToNextImage = () => {
    const currentScrollY = window.scrollY
    const viewportHeight = window.innerHeight
    const scrollAmount = viewportHeight * 0.8
    
    window.scrollTo({
      top: currentScrollY + scrollAmount,
      behavior: 'smooth'
    })
    
    const nextIndex = Math.min(currentImageIndex + 1, chapterImages.length - 1)
    setCurrentImageIndex(nextIndex)
  }

  const goToPrevPage = () => {
    if (currentPageIndex > 0) {
      setCurrentPageIndex(currentPageIndex - 1)
    } else {
      handlePrevChapter()
    }
  }

  const goToNextPage = () => {
    if (currentPageIndex < chapterImages.length - 1) {
      setCurrentPageIndex(currentPageIndex + 1)
    } else {
      handleNextChapter()
    }
  }

  const handlePrevChapter = () => {
    if (currentChapter > 1) {
      const newChapter = currentChapter - 1
      setCurrentChapter(newChapter)
      router.push(`/seri/${slug}/bolum/${newChapter}`)
    }
  }

  const handleNextChapter = () => {
    const maxChapter = series ? parseInt(series.chapter.split(' ')[1]) : 1
    if (currentChapter < maxChapter) {
      const newChapter = currentChapter + 1
      setCurrentChapter(newChapter)
      router.push(`/seri/${slug}/bolum/${newChapter}`)
    }
  }

  const scrollToTop = () => {
    window.scrollTo({ top: 0, behavior: 'smooth' })
  }

  if (loading) {
    return (
      <div className="min-h-screen bg-[var(--bg-primary)] flex items-center justify-center">
        <div className="text-center space-y-4">
          <div className="w-16 h-16 border-4 border-[var(--accent)]/20 border-t-[var(--accent)] rounded-full animate-spin mx-auto"></div>
          <p className="text-[var(--text-primary)] font-semibold">Bölüm Yükleniyor...</p>
        </div>
      </div>
    )
  }

  if (!series) {
    return (
      <div className="min-h-screen bg-[var(--bg-primary)] flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-[var(--text-primary)] mb-4">Seri Bulunamadı</h1>
          <Link href="/" className="text-[var(--accent)] hover:underline">Ana Sayfaya Dön</Link>
        </div>
      </div>
    )
  }

  return (
    <div className={`min-h-screen select-none touch-manipulation ${
      readerTheme === 'light' ? 'bg-white' :
      readerTheme === 'dark' ? 'bg-black' :
      'bg-[var(--bg-primary)]'
    }`}>
      <div className={`fixed top-16 left-0 right-0 z-40 bg-[var(--bg-secondary)] border-b border-[var(--border-primary)]/20 transition-transform duration-300 ${showTopNav ? 'translate-y-0' : '-translate-y-full'}`}>
        <div className="container mx-auto px-4 py-4">
          {/* PC için yatay düzen */}
          <div className="hidden md:flex md:items-center md:justify-between md:gap-4">
            <div className="flex items-center gap-4 flex-1">
              <button className="bg-[var(--bg-tertiary)] px-4 py-2 rounded-lg border border-[var(--border-primary)]/20 hover:bg-[var(--accent)] hover:text-white transition-all">
                <Link href="/" className="text-[var(--text-primary)] hover:text-white transition-colors font-medium text-sm">
                  İçeriğe Dön
                </Link>
              </button>
            </div>
            
            <div className="flex items-center justify-center flex-1">
              <div className="relative">
                <button
                  onClick={() => setShowChapterDropdown(!showChapterDropdown)}
                  className="flex items-center justify-between bg-[var(--bg-tertiary)] px-4 py-2 rounded-lg border border-[var(--border-primary)]/20 text-[var(--text-primary)] hover:bg-[var(--accent)] hover:text-white transition-all min-w-[150px]"
                >
                  <span className="font-medium text-sm">Bölüm {currentChapter}.00</span>
                  <svg className={`w-4 h-4 ml-2 transition-transform ${showChapterDropdown ? 'rotate-180' : ''}`} fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
                  </svg>
                </button>
                
                {showChapterDropdown && series && (
                  <div className="absolute top-full mt-2 left-1/2 transform -translate-x-1/2 bg-[var(--bg-secondary)] border border-[var(--border-primary)]/20 rounded-lg shadow-xl z-50 max-h-60 overflow-y-auto min-w-[150px]">
                    <div className="p-2">
                      <div className="text-xs text-[var(--text-secondary)] px-3 py-2 font-medium">Bölüm Seç</div>
                      {Array.from({ length: parseInt(series.chapter.split(' ')[1]) }, (_, i) => i + 1).reverse().map((chapterNum) => (
                        <button
                          key={chapterNum}
                          onClick={() => {
                            setCurrentChapter(chapterNum)
                            router.push(`/seri/${slug}/bolum/${chapterNum}`)
                            setShowChapterDropdown(false)
                          }}
                          className={`w-full text-left px-3 py-2 rounded-md transition-all text-sm ${
                            chapterNum === currentChapter
                              ? 'bg-[var(--accent)] text-white'
                              : 'text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)]'
                          }`}
                        >
                          Bölüm {chapterNum}.00
                        </button>
                      ))}
                    </div>
                  </div>
                )}
              </div>
            </div>
            
            <div className="flex items-center gap-2 flex-1 justify-end">
              <button
                onClick={() => setShowReaderSettings(true)}
                className="bg-[var(--bg-tertiary)] text-[var(--text-primary)] px-4 py-2 rounded-lg hover:bg-[var(--accent)] hover:text-white transition-all border border-[var(--border-primary)]/20 font-medium text-sm"
              >
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="inline mr-1">
                  <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"></path>
                  <circle cx="12" cy="12" r="3"></circle>
                </svg>
                Ayarlar
              </button>
              <button
                onClick={handlePrevChapter}
                disabled={currentChapter <= 1}
                className="bg-[var(--bg-tertiary)] text-[var(--text-primary)] px-4 py-2 rounded-lg disabled:opacity-50 disabled:cursor-not-allowed hover:bg-[var(--accent)] hover:text-white transition-all border border-[var(--border-primary)]/20 font-medium text-sm"
              >
                Önceki Bölüm
              </button>
              <button
                onClick={() => {
                  const maxChapter = series ? parseInt(series.chapter.split(' ')[1]) : 1
                  if (currentChapter < maxChapter) {
                    handleNextChapter()
                  } else {
                    router.push(`/seri/${slug}`)
                  }
                }}
                className="bg-[var(--bg-tertiary)] text-[var(--text-primary)] px-4 py-2 rounded-lg hover:bg-[var(--accent)] hover:text-white transition-all border border-[var(--border-primary)]/20 font-medium text-sm"
              >
                {currentChapter < (series ? parseInt(series.chapter.split(' ')[1]) : 1) ? 'Sonraki Bölüm' : 'İçeriğe Git'}
              </button>
            </div>
          </div>
          
          {/* Mobil için dikey düzen */}
          <div className="md:hidden flex flex-col items-center gap-4 max-w-md mx-auto">
            <div className="relative w-full">
              <button
                onClick={() => setShowChapterDropdown(!showChapterDropdown)}
                className="w-full flex items-center justify-between bg-[var(--bg-tertiary)] px-6 py-3 rounded-lg border border-[var(--border-primary)]/20 text-[var(--text-primary)] hover:bg-[var(--accent)] hover:text-white transition-all"
              >
                <span className="font-medium">Bölüm {currentChapter}.00</span>
                <svg className={`w-5 h-5 transition-transform ${showChapterDropdown ? 'rotate-180' : ''}`} fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
                </svg>
              </button>
              
              {showChapterDropdown && series && (
                <div className="absolute top-full mt-2 left-0 right-0 bg-[var(--bg-secondary)] border border-[var(--border-primary)]/20 rounded-lg shadow-xl z-50 max-h-60 overflow-y-auto">
                  <div className="p-2">
                    <div className="text-xs text-[var(--text-secondary)] px-3 py-2 font-medium">Bölüm Seç</div>
                    {Array.from({ length: parseInt(series.chapter.split(' ')[1]) }, (_, i) => i + 1).reverse().map((chapterNum) => (
                      <button
                        key={chapterNum}
                        onClick={() => {
                          setCurrentChapter(chapterNum)
                          router.push(`/seri/${slug}/bolum/${chapterNum}`)
                          setShowChapterDropdown(false)
                        }}
                        className={`w-full text-left px-3 py-2 rounded-md transition-all ${
                          chapterNum === currentChapter
                            ? 'bg-[var(--accent)] text-white'
                            : 'text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)]'
                        }`}
                      >
                        Bölüm {chapterNum}.00
                      </button>
                    ))}
                  </div>
                </div>
              )}
            </div>
            
            <button className="w-full bg-[var(--bg-tertiary)] px-6 py-3 rounded-lg border border-[var(--border-primary)]/20 hover:bg-[var(--accent)] hover:text-white transition-all">
              <Link href="/" className="text-[var(--text-primary)] hover:text-white transition-colors font-medium">
                İçeriğe Dön
              </Link>
            </button>
            
            <button
              onClick={() => setShowReaderSettings(true)}
              className="w-full bg-[var(--bg-tertiary)] px-6 py-3 rounded-lg border border-[var(--border-primary)]/20 hover:bg-[var(--accent)] hover:text-white transition-all mb-4"
            >
              <div className="flex items-center justify-center gap-2 text-[var(--text-primary)] hover:text-white transition-colors font-medium">
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                  <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"></path>
                  <circle cx="12" cy="12" r="3"></circle>
                </svg>
                Okuyucu Ayarları
              </div>
            </button>
            
            <div className="flex items-center gap-4 w-full">
              <button
                onClick={handlePrevChapter}
                disabled={currentChapter <= 1}
                className="flex-1 bg-[var(--bg-tertiary)] text-[var(--text-primary)] px-6 py-3 rounded-lg disabled:opacity-50 disabled:cursor-not-allowed hover:bg-[var(--accent)] hover:text-white transition-all border border-[var(--border-primary)]/20 font-medium"
              >
                Önceki Bölüm
              </button>
              <button
                onClick={() => {
                  const maxChapter = series ? parseInt(series.chapter.split(' ')[1]) : 1
                  if (currentChapter < maxChapter) {
                    handleNextChapter()
                  } else {
                    router.push(`/seri/${slug}`)
                  }
                }}
                className="flex-1 bg-[var(--bg-tertiary)] text-[var(--text-primary)] px-6 py-3 rounded-lg hover:bg-[var(--accent)] hover:text-white transition-all border border-[var(--border-primary)]/20 font-medium"
              >
                {currentChapter < (series ? parseInt(series.chapter.split(' ')[1]) : 1) ? 'Sonraki Bölüm' : 'İçeriğe Git'}
              </button>
            </div>
          </div>
        </div>
      </div>
      
      <div className="bg-[var(--bg-secondary)] py-6 mt-[200px] md:mt-[120px]">
        <div className="container mx-auto px-4 text-center">
          <h1 className="text-3xl font-bold text-[var(--text-primary)] mb-2">{series.title}</h1>
          <p className="text-lg text-[var(--text-secondary)]">{currentChapter}. Bölüm - Bölüm {currentChapter}</p>
        </div>
      </div>

      <main className="md:container md:mx-auto md:px-4 md:py-8 md:max-w-4xl">
        {readingMode === 'webtoon' ? (
          <div className={`space-y-0 ${
            readerTheme === 'light' ? 'bg-white' :
            readerTheme === 'dark' ? 'bg-black' :
            'bg-[var(--bg-primary)]'
          }`}>
            {chapterImages.map((image, index) => (
              <div
                key={index}
                id={`image-${index}`}
                className="relative w-full overflow-hidden"
                style={{ transform: `scale(${zoomLevel / 100})`, transformOrigin: 'center top' }}
              >
                <img
                  src={image}
                  alt={`${series.title} Bölüm ${currentChapter} - Sayfa ${index + 1}`}
                  className="w-full h-auto block"
                  loading={index < 3 ? 'eager' : 'lazy'}
                  draggable={false}
                  style={{ userSelect: 'none', touchAction: 'manipulation' }}
                />
                <div className="absolute top-4 right-4 bg-black/80 text-white px-3 py-1.5 rounded-full text-sm font-medium pointer-events-none backdrop-blur-sm">
                  {index + 1}/{chapterImages.length}
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div className={`relative flex items-center justify-center min-h-[80vh] manga-mode-container rounded-xl p-4 mt-8 ${
            readerTheme === 'light' ? 'bg-white' :
            readerTheme === 'dark' ? 'bg-black' :
            ''
          }`}>
            <button
              onClick={goToPrevPage}
              className="absolute left-0 top-0 bottom-0 w-1/4 md:w-1/6 z-10 flex items-center justify-start pl-2 md:pl-4 hover:bg-black/10 transition-all duration-300 group"
              disabled={currentPageIndex === 0 && currentChapter <= 1}
            >
              <div className="hidden md:flex manga-nav-button text-white p-3 rounded-full opacity-70 group-hover:opacity-100 disabled:opacity-30">
                <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
                </svg>
              </div>
              <div className="md:hidden bg-black/50 text-white p-2 rounded-full opacity-0 group-hover:opacity-100 transition-opacity">
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
                </svg>
              </div>
            </button>
            
            <div className="relative flex flex-col items-center gap-4">
              <div
                className="relative max-w-full max-h-[70vh] overflow-hidden rounded-xl manga-page-frame manga-page-transition"
                style={{ transform: `scale(${zoomLevel / 100})`, transformOrigin: 'center' }}
              >
                <img
                  src={chapterImages[currentPageIndex]}
                  alt={`${series.title} Bölüm ${currentChapter} - Sayfa ${currentPageIndex + 1}`}
                  className="max-w-full max-h-full object-contain block"
                  draggable={false}
                  style={{ userSelect: 'none' }}
                />
                <div className="absolute top-4 right-4 manga-page-counter text-white px-4 py-2 rounded-full text-sm font-bold">
                  {currentPageIndex + 1}/{chapterImages.length}
                </div>
                {readingMode === 'manga' && (
                  <div className="absolute top-4 left-4 manga-mode-badge text-white px-3 py-1.5 rounded-full text-xs font-medium">
                    Manga Modu
                  </div>
                )}
              </div>
              
              <div className="flex items-center gap-4 manga-control-panel rounded-full px-6 py-3">
                <button
                  onClick={() => setCurrentPageIndex(Math.max(0, currentPageIndex - 1))}
                  disabled={currentPageIndex === 0}
                  className="flex items-center gap-2 px-3 py-1.5 bg-[var(--bg-tertiary)] text-[var(--text-primary)] rounded-lg disabled:opacity-50 disabled:cursor-not-allowed hover:bg-[var(--accent)] hover:text-white transition-all text-sm font-medium"
                >
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
                  </svg>
                  <span className="hidden sm:inline">Önceki</span>
                </button>
                
                <div className="text-[var(--text-primary)] font-medium text-sm">
                  {currentPageIndex + 1} / {chapterImages.length}
                </div>
                
                <button
                  onClick={() => setCurrentPageIndex(Math.min(chapterImages.length - 1, currentPageIndex + 1))}
                  disabled={currentPageIndex === chapterImages.length - 1}
                  className="flex items-center gap-2 px-3 py-1.5 bg-[var(--accent)] text-white rounded-lg disabled:opacity-50 disabled:cursor-not-allowed hover:bg-[var(--accent-hover)] transition-all text-sm font-medium"
                >
                  <span className="hidden sm:inline">Sonraki</span>
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                  </svg>
                </button>
              </div>
            </div>
            
            <button
              onClick={goToNextPage}
              className="absolute right-0 top-0 bottom-0 w-1/4 md:w-1/6 z-10 flex items-center justify-end pr-2 md:pr-4 hover:bg-black/10 transition-all duration-300 group"
              disabled={currentPageIndex === chapterImages.length - 1 && currentChapter >= (series ? parseInt(series.chapter.split(' ')[1]) : 1)}
            >
              <div className="hidden md:flex manga-nav-button text-white p-3 rounded-full opacity-70 group-hover:opacity-100 disabled:opacity-30">
                <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                </svg>
              </div>
              <div className="md:hidden bg-black/50 text-white p-2 rounded-full opacity-0 group-hover:opacity-100 transition-opacity">
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                </svg>
              </div>
            </button>
            
          </div>
        )}

        <div className="mt-8 mb-4 flex flex-col items-center gap-4">
          <div className="bg-[var(--bg-secondary)]/80 backdrop-blur-sm rounded-full px-6 py-3 border border-[var(--border-primary)]/20">
            <p className="text-[var(--text-secondary)] text-sm font-medium">
              {readingMode === 'manga' && currentPageIndex < chapterImages.length - 1
                ? `Sayfa ${currentPageIndex + 1} / ${chapterImages.length}`
                : `Bölüm ${currentChapter} Tamamlandı • ${chapterImages.length} Sayfa`}
            </p>
          </div>
          
          <div className="flex items-center gap-4">
            <button
              onClick={handlePrevChapter}
              disabled={currentChapter <= 1}
              className="flex items-center gap-2 px-4 py-2 bg-[var(--bg-tertiary)] text-[var(--text-primary)] rounded-lg disabled:opacity-50 disabled:cursor-not-allowed hover:bg-[var(--accent)] hover:text-white transition-all active:scale-95 font-medium"
            >
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
              </svg>
              <span className="text-sm">Önceki</span>
            </button>
            
            <div className="relative">
              <button
                onClick={() => setShowChapterDropdown(!showChapterDropdown)}
                className="flex items-center gap-2 px-4 py-2 bg-[var(--accent)]/20 text-[var(--accent)] rounded-lg font-bold text-sm border border-[var(--accent)]/30 hover:bg-[var(--accent)]/30 transition-all"
              >
                <span>{currentChapter} / {series ? parseInt(series.chapter.split(' ')[1]) : '?'}</span>
                <svg className={`w-4 h-4 transition-transform ${showChapterDropdown ? 'rotate-180' : ''}`} fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
                </svg>
              </button>
              
              {showChapterDropdown && series && (
                <div className="absolute bottom-full mb-2 left-1/2 transform -translate-x-1/2 bg-[var(--bg-secondary)] border border-[var(--border-primary)]/20 rounded-lg shadow-xl z-50 max-h-60 overflow-y-auto min-w-[120px]">
                  <div className="p-2">
                    <div className="text-xs text-[var(--text-secondary)] px-3 py-2 font-medium">Bölüm Seç</div>
                    {Array.from({ length: parseInt(series.chapter.split(' ')[1]) }, (_, i) => i + 1).reverse().map((chapterNum) => (
                      <button
                        key={chapterNum}
                        onClick={() => {
                          setCurrentChapter(chapterNum)
                          router.push(`/seri/${slug}/bolum/${chapterNum}`)
                          setShowChapterDropdown(false)
                        }}
                        className={`w-full text-left px-3 py-2 rounded-md text-sm transition-all ${
                          chapterNum === currentChapter
                            ? 'bg-[var(--accent)] text-white'
                            : 'text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)]'
                        }`}
                      >
                        Bölüm {chapterNum}
                      </button>
                    ))}
                  </div>
                </div>
              )}
            </div>
            
            <button
              onClick={() => {
                const maxChapter = series ? parseInt(series.chapter.split(' ')[1]) : 1
                if (currentChapter < maxChapter) {
                  handleNextChapter()
                } else {
                  router.push(`/seri/${slug}`)
                }
              }}
              className="flex items-center gap-2 px-4 py-2 bg-[var(--accent)] text-white rounded-lg hover:bg-[var(--accent-hover)] transition-all active:scale-95 font-medium"
            >
              <span className="text-sm">{currentChapter < (series ? parseInt(series.chapter.split(' ')[1]) : 1) ? 'Sonraki' : 'İçeriğe Git'}</span>
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
              </svg>
            </button>
          </div>
        </div>

        <div className={`md:hidden fixed bottom-0 left-0 right-0 bg-[var(--bg-secondary)] p-4 border-t border-[var(--border-primary)]/20 transition-transform duration-300 z-40 ${!showMobileNav ? 'translate-y-full' : ''}`}>
          <div className="flex justify-between items-center max-w-4xl mx-auto">
            <button
              onClick={handlePrevChapter}
              disabled={currentChapter <= 1}
              className="flex items-center gap-2 px-4 py-2.5 bg-[var(--bg-tertiary)] text-[var(--text-primary)] rounded-xl disabled:opacity-50 disabled:cursor-not-allowed hover:bg-[var(--accent)] hover:text-white transition-all active:scale-95 font-medium"
            >
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
              </svg>
              <span className="text-sm">Önceki</span>
            </button>
            
            <div className="flex items-center px-4 py-2.5 bg-[var(--accent)]/20 text-[var(--accent)] rounded-xl font-bold text-sm border border-[var(--accent)]/30">
              {currentChapter} / {series ? parseInt(series.chapter.split(' ')[1]) : '?'}
            </div>
            
            <button
              onClick={() => {
                const maxChapter = series ? parseInt(series.chapter.split(' ')[1]) : 1
                if (currentChapter < maxChapter) {
                  handleNextChapter()
                } else {
                  router.push(`/seri/${slug}`)
                }
              }}
              className="flex items-center gap-2 px-4 py-2.5 bg-[var(--accent)] text-white rounded-xl hover:bg-[var(--accent-hover)] transition-all active:scale-95 font-medium"
            >
              <span className="text-sm">{currentChapter < (series ? parseInt(series.chapter.split(' ')[1]) : 1) ? 'Sonraki' : 'İçeriğe Git'}</span>
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
              </svg>
            </button>
          </div>
        </div>

        <div className="mt-12 px-4 md:px-0 pb-20 md:pb-8">
          <CommentSystem
            initialComments={comments}
            seriesSlug={slug as string}
          />
        </div>
      </main>

      {showScrollToTop && (
        <button
          onClick={scrollToTop}
          className="fixed bottom-6 right-6 z-[60] bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white p-3 rounded-full shadow-lg transition-all duration-300 active:scale-95"
          aria-label="Yukarı çık"
        >
          <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 10l7-7m0 0l7 7m-7-7v18" />
          </svg>
        </button>
      )}

      <ReaderSettings
        isOpen={showReaderSettings}
        onClose={() => setShowReaderSettings(false)}
        onSettingsChange={handleSettingsChange}
      />
    </div>
  )
}

'use client'

import { useState, useEffect, useRef } from 'react'
import Link from 'next/link'

interface SlideData {
  id: number
  title: string
  image: string
  slug: string
}

interface SeriesData {
  id: number
  title: string
  slug: string
  image: string
  alternativeNames: string[]
  banner: string
  chapter: string
  totalPages: number
  rating: number
  likes: number
  views: number
  isNew: boolean
  genre: string[]
  type: string
  status: string
  country: string
  releaseDate: string
  lastUpdated: string
  bookmarked: number
  about: string
  author: string
  createdDate: string
  reactions: {
    like: number
    love: number
    laugh: number
    sad: number
    angry: number
  }
}

export default function Slider() {
  const [currentIndex, setCurrentIndex] = useState(0)
  const [visibleSlides, setVisibleSlides] = useState(5)
  const [touchStartX, setTouchStartX] = useState<number | null>(null)
  const [isDragging, setIsDragging] = useState(false)
  const [isTransitioning, setIsTransitioning] = useState(true)
  const [slides, setSlides] = useState<SlideData[]>([])
  const [loading, setLoading] = useState(true)
  const intervalRef = useRef<NodeJS.Timeout | null>(null)

  
  const sliderImages = [
    'https://gg.asuracomic.net/storage/media/335223/conversions/01JZAT3E90MRKDR0H78V3MMH6X-optimized.webp',
    'https://gg.asuracomic.net/storage/media/316729/conversions/01JWECBDM60FZXH7BMGCMXBDM5-optimized.webp',
    'https://gg.asuracomic.net/storage/media/315575/conversions/01JVYJ8RFW1RX39QRSTAX54PRJ-optimized.webp',
    'https://gg.asuracomic.net/storage/media/163/conversions/fc6b81ea-optimized.webp',
    'https://gg.asuracomic.net/storage/media/263608/conversions/01JH5TBN2T87D48PVY7BD1TTNH-optimized.webp'
  ]

  
  useEffect(() => {
    const fetchSeries = async () => {
      try {
        const response = await fetch('/data/series.json')
        const seriesData: SeriesData[] = await response.json()
        
       
        const sliderData: SlideData[] = seriesData.slice(0, 5).map((series, index) => ({
          id: series.id,
          title: series.title,
          image: sliderImages[index] || series.image, 
          slug: series.slug
        }))
        
        setSlides(sliderData)
        setLoading(false)
      } catch (error) {
        console.error('Series verileri yüklenirken hata:', error)
        setLoading(false)
      }
    }

    fetchSeries()
  }, [])


  const extendedSlides = [...slides, ...slides, ...slides]
  const centerIndex = slides.length



  useEffect(() => {
    const handleResize = () => {
      const width = window.innerWidth
      
      if (width < 640) {
        setVisibleSlides(1)
      } else if (width < 768) {
        setVisibleSlides(2)
      } else if (width < 1024) {
        setVisibleSlides(3)
      } else {
        setVisibleSlides(5)
      }
    }

    handleResize()
    window.addEventListener('resize', handleResize)
    return () => window.removeEventListener('resize', handleResize)
  }, [])

  useEffect(() => {
    setCurrentIndex(centerIndex)
  }, [centerIndex])

  
  useEffect(() => {
    if (currentIndex <= 0) {
      setTimeout(() => {
        setIsTransitioning(false)
        setCurrentIndex(centerIndex)
      }, 500)
      setTimeout(() => {
        setIsTransitioning(true)
      }, 550)
    }
    
    if (currentIndex >= extendedSlides.length - visibleSlides) {
      setTimeout(() => {
        setIsTransitioning(false)
        setCurrentIndex(centerIndex)
      }, 500)
      setTimeout(() => {
        setIsTransitioning(true)
      }, 550)
    }
  }, [currentIndex, centerIndex, visibleSlides, extendedSlides.length])

  useEffect(() => {
    startAutoPlay()
    return () => stopAutoPlay()
  }, [currentIndex])

  const startAutoPlay = () => {
    stopAutoPlay()
    intervalRef.current = setInterval(() => {
      goToNext()
    }, 4000)
  }

  const stopAutoPlay = () => {
    if (intervalRef.current) {
      clearInterval(intervalRef.current)
    }
  }

  const goToPrevious = () => {
    setCurrentIndex((prevIndex) => prevIndex - 1)
  }

  const goToNext = () => {
    setCurrentIndex((prevIndex) => prevIndex + 1)
  }

  const handleTouchStart = (e: React.TouchEvent) => {
    stopAutoPlay()
    setTouchStartX(e.touches[0].clientX)
  }

  const handleTouchEnd = (e: React.TouchEvent) => {
    if (touchStartX === null) return

    const touchEndX = e.changedTouches[0].clientX
    const diff = touchStartX - touchEndX
    const minSwipeDistance = 50

    if (Math.abs(diff) > minSwipeDistance) {
      if (diff > 0) {
        goToNext()
      } else {
        goToPrevious()
      }
    }

    setTouchStartX(null)
    setTimeout(() => startAutoPlay(), 100)
  }

  const handleMouseDown = (e: React.MouseEvent) => {
    e.preventDefault()
    setIsDragging(true)
    setTouchStartX(e.clientX)
    stopAutoPlay()
  }

  const handleMouseMove = (e: React.MouseEvent) => {
    if (!isDragging || touchStartX === null) return
    
    const diff = touchStartX - e.clientX
    if (Math.abs(diff) > 100) {
      if (diff > 0) {
        goToNext()
      } else {
        goToPrevious()
      }
      setIsDragging(false)
      setTouchStartX(null)
    }
  }

  const handleMouseUp = () => {
    setIsDragging(false)
    setTouchStartX(null)
    startAutoPlay()
  }

  const handleMouseEnter = () => stopAutoPlay()
  const handleMouseLeave = () => {
    handleMouseUp()
    startAutoPlay()
  }

  const slideWidth = 100 / visibleSlides

  
  const activeIndex = ((currentIndex - centerIndex) % slides.length + slides.length) % slides.length

  if (loading) {
    return (
      <div className="relative w-full bg-[var(--bg-primary)] py-6 overflow-hidden">
        <div className="flex items-center justify-center h-64">
          <div className="text-[var(--text-primary)] text-xl font-semibold">Slider yükleniyor...</div>
        </div>
      </div>
    )
  }

  if (slides.length === 0) {
    return (
      <div className="relative w-full bg-[var(--bg-primary)] py-6 overflow-hidden">
        <div className="flex items-center justify-center h-64">
          <div className="text-[var(--text-primary)] text-xl font-semibold">Slider verileri bulunamadı</div>
        </div>
      </div>
    )
  }

  return (
    <div
      className="relative w-full bg-[var(--bg-primary)] py-6 overflow-hidden"
      onMouseEnter={handleMouseEnter}
      onMouseLeave={handleMouseLeave}
    >
      <div
        className="select-none overflow-hidden -ml-4 -mr-2"
        onTouchStart={handleTouchStart}
        onTouchEnd={handleTouchEnd}
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        style={{ cursor: isDragging ? 'grabbing' : 'grab' }}
      >
        <div 
          className={`flex ${isTransitioning && !isDragging ? 'transition-transform duration-500 ease-in-out' : ''}`}
          style={{ 
            transform: `translateX(-${currentIndex * slideWidth}%)`
          }}
        >
          {extendedSlides.map((slide, index) => (
            <div
              key={`${slide.id}-${index}`}
              className="flex-shrink-0 relative group cursor-pointer px-2"
              style={{ width: `${slideWidth}%` }}
            >
              <Link href={`/seri/${slide.slug}`} className="block">
                <div className="relative rounded-md overflow-hidden mx-auto w-full" style={{ aspectRatio: '380/504' }}>
                  <img
                    src={slide.image}
                    alt={slide.title}
                    className="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300 pointer-events-none select-none"
                    draggable="false"
                    onDragStart={(e) => e.preventDefault()}
                  />
                </div>
              </Link>
            </div>
          ))}
        </div>
      </div>

      <button
        onClick={() => {
          stopAutoPlay()
          goToPrevious()
          startAutoPlay()
        }}
        className="absolute left-2 md:left-4 top-1/2 -translate-y-1/2 bg-[var(--text-primary)]/90 hover:bg-[var(--text-primary)] text-[var(--bg-primary)] p-2 md:p-3 rounded-full transition-all z-10 shadow-lg"
        aria-label="Önceki"
      >
        <svg className="w-5 h-5 md:w-6 md:h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
        </svg>
      </button>
      
      <button
        onClick={() => {
          stopAutoPlay()
          goToNext()
          startAutoPlay()
        }}
        className="absolute right-2 md:right-4 top-1/2 -translate-y-1/2 bg-[var(--text-primary)]/90 hover:bg-[var(--text-primary)] text-[var(--bg-primary)] p-2 md:p-3 rounded-full transition-all z-10 shadow-lg"
        aria-label="Sonraki"
      >
        <svg className="w-5 h-5 md:w-6 md:h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
        </svg>
      </button>

      <div className="absolute bottom-8 left-1/2 -translate-x-1/2 flex justify-center items-center gap-2 z-20 bg-black/60 backdrop-blur-md px-6 py-3 rounded-full shadow-2xl">
        {slides.map((_, index) => {
          const isActive = activeIndex === index
          return (
            <button
              key={index}
              onClick={() => {
                stopAutoPlay()
                setCurrentIndex(centerIndex + index)
                startAutoPlay()
              }}
              className={`transition-all duration-300 ${
                isActive 
                  ? 'w-6 h-2 bg-white' 
                  : 'w-2 h-2 bg-white/50 hover:bg-white/80'
              } rounded-full`}
              aria-label={`Slide ${index + 1}`}
            />
          )
        })}
      </div>
    </div>
  )
}

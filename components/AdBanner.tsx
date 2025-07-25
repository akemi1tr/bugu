'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'

interface Advertisement {
  id: string
  title: string
  imageUrl: string
  clickUrl: string
  position: 'home-left' | 'home-right'
  isActive: boolean
}

interface AdBannerProps {
  position: 'home-left' | 'home-right'
  className?: string
}

export default function AdBanner({ position, className = '' }: AdBannerProps) {
  const [advertisement, setAdvertisement] = useState<Advertisement | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [imageError, setImageError] = useState(false)

  useEffect(() => {
    const fetchAdvertisement = async () => {
      try {
        const mockAds: Advertisement[] = [
          {
            id: '1',
            title: 'Ana Sayfa Sol Reklam',
            imageUrl: '/placeholder-ad.jpg',
            clickUrl: 'https://example.com',
            position: 'home-left',
            isActive: true
          },
          {
            id: '2',
            title: 'Ana Sayfa Sağ Reklam',
            imageUrl: '/placeholder-ad2.jpg',
            clickUrl: 'https://example2.com',
            position: 'home-right',
            isActive: true
          }
        ]

        const ad = mockAds.find(ad => ad.position === position && ad.isActive)
        setAdvertisement(ad || null)
      } catch (error) {
        console.error('Reklam yüklenirken hata:', error)
      } finally {
        setIsLoading(false)
      }
    }

    fetchAdvertisement()
  }, [position])

  const handleAdClick = () => {
    if (advertisement?.clickUrl) {
      window.open(advertisement.clickUrl, '_blank', 'noopener,noreferrer')
      console.log(`Reklam tıklandı: ${advertisement.title}`)
    }
  }

  const PlaceholderContent = () => (
    <div className="text-center">
      <div className="flex justify-center mb-3">
        <svg className="w-16 h-16 text-[var(--text-primary)]/20" fill="currentColor" viewBox="0 0 20 20">
          <path d="M10.394 2.08a1 1 0 00-.788 0l-7 3a1 1 0 000 1.84L5.25 8.051a.999.999 0 01.356-.257l4-1.714a1 1 0 11.788 1.838L7.667 9.088l1.94.831a1 1 0 00.787 0l7-3a1 1 0 000-1.838l-7-3zM3.31 9.397L5 10.12v4.102a8.969 8.969 0 00-1.05-.174 1 1 0 01-.89-.89 11.115 11.115 0 01.25-3.762zM9.3 16.573A9.026 9.026 0 007 14.935v-3.957l1.818.78a3 3 0 002.364 0l5.508-2.361a11.026 11.026 0 01.25 3.762 1 1 0 01-.89.89 8.968 8.968 0 00-5.35 2.524 1 1 0 01-1.4 0zM6 18a1 1 0 001-1v-2.065a8.935 8.935 0 00-2-.712V17a1 1 0 001 1z"/>
        </svg>
      </div>
      <p className="text-[var(--text-primary)]/40 text-sm font-medium">Reklam Alanı</p>
    </div>
  )

  if (isLoading) {
    return (
      <div className={`bg-[var(--bg-secondary)] rounded-2xl w-full lg:w-[556px] h-[250px] flex items-center justify-center border border-[var(--border-primary)]/30 shadow-lg ${className}`}>
        <div className="animate-pulse">
          <div className="w-16 h-16 bg-[var(--bg-tertiary)] rounded-xl mb-3"></div>
          <div className="w-24 h-4 bg-[var(--bg-tertiary)] rounded mx-auto"></div>
        </div>
      </div>
    )
  }

  if (!advertisement || imageError) {
    return (
      <div className={`bg-[var(--bg-secondary)] rounded-2xl w-full lg:w-[556px] h-[250px] flex items-center justify-center border border-[var(--border-primary)]/30 shadow-lg ${className}`}>
        <PlaceholderContent />
      </div>
    )
  }

  return (
    <motion.div
      initial={{ opacity: 0, scale: 0.95 }}
      animate={{ opacity: 1, scale: 1 }}
      transition={{ duration: 0.3 }}
      className={`bg-[var(--bg-secondary)] rounded-2xl w-full lg:w-[556px] h-[250px] overflow-hidden border border-[var(--border-primary)]/30 shadow-lg cursor-pointer group hover:shadow-xl hover:shadow-[var(--accent)]/10 transition-all duration-300 ${className}`}
      onClick={handleAdClick}
    >
      <div className="relative w-full h-full">
        {!imageError ? (
          <img
            src={advertisement.imageUrl}
            alt={advertisement.title}
            className="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300"
            onError={() => setImageError(true)}
          />
        ) : (
          <div className="w-full h-full flex items-center justify-center">
            <PlaceholderContent />
          </div>
        )}
        
        <div className="absolute inset-0 bg-gradient-to-t from-black/20 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-300" />
        
        <div className="absolute bottom-2 right-2 opacity-0 group-hover:opacity-100 transition-opacity duration-300">
          <div className="bg-black/50 backdrop-blur-sm rounded-lg px-2 py-1">
            <span className="text-white text-xs font-medium">Reklam</span>
          </div>
        </div>
      </div>
    </motion.div>
  )
}
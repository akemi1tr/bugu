'use client'

import { useState, useEffect, useMemo, useRef } from 'react'
import { useRouter } from 'next/navigation'
import { motion, AnimatePresence } from 'framer-motion'
import { Search, Star, BookOpen, Tag, ThumbsUp, Loader, X, TrendingUp } from 'lucide-react'
import seriesData from '@/public/data/series.json'

interface Series {
  id: number
  title: string
  slug: string
  image: string
  genre: string[]
  about: string
  rating: number
}

interface SearchModalProps {
  isOpen: boolean
  onClose: () => void
}

export default function SearchModal({ isOpen, onClose }: SearchModalProps) {
  const [searchTerm, setSearchTerm] = useState('')
  const [results, setResults] = useState<Series[]>([])
  const [isSearching, setIsSearching] = useState(false);
  const [popularSeries, setPopularSeries] = useState<Series[]>([]);
  const router = useRouter()
  const mouseDownTarget = useRef<EventTarget | null>(null)

  const recommendedSeries = useMemo(() => {
    if (results.length > 0 && results.length <= 2) {
      const resultIds = new Set(results.map(r => r.id))
      return seriesData
        .filter(series => !resultIds.has(series.id))
        .sort((a, b) => b.rating - a.rating)
        .slice(0, 4)
    }
    return []
  }, [results])

  useEffect(() => {
    if (isOpen && popularSeries.length === 0) {
      const sortedByRating = [...seriesData].sort((a, b) => b.rating - a.rating).slice(0, 6);
      setPopularSeries(sortedByRating);
    }
  }, [isOpen, popularSeries.length]);

  useEffect(() => {
    const handler = setTimeout(() => {
      if (searchTerm.length > 1) {
        setIsSearching(true)
        const searchDelay = setTimeout(() => {
          const searchResults = seriesData.filter(series =>
            series.title.toLowerCase().includes(searchTerm.toLowerCase()) ||
            series.genre.some(g => g.toLowerCase().includes(searchTerm.toLowerCase()))
          )
          setResults(searchResults)
          setIsSearching(false)
        }, 300)
        return () => clearTimeout(searchDelay)
      } else {
        setResults([])
      }
    }, 200)

    return () => clearTimeout(handler)
  }, [searchTerm])

  useEffect(() => {
    const handleEsc = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onClose()
      }
    }
    window.addEventListener('keydown', handleEsc)

    if (isOpen) {
      document.body.style.overflow = 'hidden';
    }

    return () => {
      window.removeEventListener('keydown', handleEsc)
      document.body.style.overflow = 'auto';
    }
  }, [isOpen, onClose])

  const handleResultClick = (slug: string) => {
    router.push(`/seri/${slug}`)
    onClose()
  }

  const renderSeriesCard = (series: Series, index: number) => (
    <motion.div
      key={series.id}
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -20 }}
      transition={{ delay: index * 0.05 }}
      onClick={() => handleResultClick(series.slug)}
      className="bg-white/5 hover:bg-white/10 p-3 rounded-xl cursor-pointer transition-colors flex gap-4 items-start"
    >
      <div className="relative flex-shrink-0">
        <img src={series.image} alt={series.title} className="w-24 h-36 object-cover rounded-lg shadow-lg" />
        <div className="absolute bottom-1 right-1 bg-black/70 text-white text-xs font-bold px-2 py-1 rounded-md flex items-center gap-1">
          <Star className="w-3 h-3 text-yellow-400" />
          <span>{series.rating}</span>
        </div>
      </div>
      <div className="flex-grow">
        <h3 className="text-white font-bold text-lg mb-1">{series.title}</h3>
        <div className="flex items-center gap-2 mb-2 text-gray-400">
          <Tag className="w-4 h-4" />
          <p className="text-sm">{series.genre.join(', ')}</p>
        </div>
        <div className="flex items-start gap-2 text-gray-400">
          <BookOpen className="w-4 h-4 mt-1 flex-shrink-0" />
          <p className="text-sm line-clamp-3">{series.about}</p>
        </div>
      </div>
    </motion.div>
  )

  return (
    <AnimatePresence>
      {isOpen && (
        <motion.div
          className="fixed inset-0 bg-black/80 backdrop-blur-lg z-50 flex items-start justify-center pt-16 sm:pt-24"
          onMouseDown={(e) => {
            mouseDownTarget.current = e.target
          }}
          onClick={(e) => {
            if (e.target === mouseDownTarget.current && e.target === e.currentTarget) {
              onClose()
            }
          }}
        >
          <motion.div
            initial={{ y: -50, opacity: 0 }}
            animate={{ y: 0, opacity: 1 }}
            exit={{ y: -50, opacity: 0 }}
            transition={{ type: 'spring', stiffness: 300, damping: 30 }}
            className="bg-gradient-to-b from-[var(--bg-secondary)] to-[var(--bg-primary)] w-full max-w-3xl rounded-2xl shadow-2xl border border-white/10"
          >
            <div className="p-4 border-b border-white/10 flex items-center gap-3 relative">
              {isSearching ? (
                <Loader className="text-gray-400 w-6 h-6 animate-spin" />
              ) : (
                <Search className="text-gray-400 w-6 h-6" />
              )}
              <input
                type="text"
                placeholder="Bir seri, tür veya yazar ara..."
                className="w-full bg-transparent text-white text-lg placeholder-gray-400 focus:outline-none"
                value={searchTerm}
                onChange={(e) => setSearchTerm(e.target.value)}
                autoFocus
              />
              <button onClick={onClose} className="absolute top-1/2 right-4 -translate-y-1/2 text-gray-500 hover:text-white transition-colors">
                <X className="w-6 h-6" />
              </button>
            </div>
            <motion.div className="p-2 sm:p-4 max-h-[70vh] overflow-y-auto">
              <AnimatePresence>
                {searchTerm.length <= 1 ? (
                  <div>
                    <h3 className="text-xl font-bold text-white mb-4 flex items-center gap-2">
                      <TrendingUp className="text-yellow-400" />
                      Popüler Seriler
                    </h3>
                    <motion.div
                      className="grid grid-cols-1 md:grid-cols-2 gap-3"
                      initial={{ opacity: 0 }}
                      animate={{ opacity: 1 }}
                    >
                      {popularSeries.map(renderSeriesCard)}
                    </motion.div>
                  </div>
                ) : results.length > 0 ? (
                  <motion.div
                    className="grid grid-cols-1 md:grid-cols-2 gap-3"
                    initial={{ opacity: 0 }}
                    animate={{ opacity: 1 }}
                    exit={{ opacity: 0 }}
                  >
                    {results.map(renderSeriesCard)}
                  </motion.div>
                ) : !isSearching && (
                  <motion.div
                    initial={{ opacity: 0 }}
                    animate={{ opacity: 1 }}
                    exit={{ opacity: 0 }}
                    className="text-center py-16 text-gray-400"
                  >
                    <p className="text-lg">"{searchTerm}" için sonuç bulunamadı.</p>
                    <p className="text-sm mt-2">Farklı bir anahtar kelime deneyin.</p>
                  </motion.div>
                )}
              </AnimatePresence>
              
              {recommendedSeries.length > 0 && (
                <div className="mt-8">
                  <motion.h3 
                    initial={{ opacity: 0 }}
                    animate={{ opacity: 1 }}
                    className="text-xl font-bold text-white mb-4 flex items-center gap-2"
                  >
                    <ThumbsUp className="text-green-400" />
                    Şunları da beğenebilirsiniz
                  </motion.h3>
                  <motion.div 
                    className="grid grid-cols-1 md:grid-cols-2 gap-3"
                    initial={{ opacity: 0 }}
                    animate={{ opacity: 1 }}
                  >
                    {recommendedSeries.map(renderSeriesCard)}
                  </motion.div>
                </div>
              )}
            </motion.div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  )
}
'use client'

import { useState, useEffect, useMemo } from 'react'
import { useRouter } from 'next/navigation'
import { motion, AnimatePresence } from 'framer-motion'
import { Search, Star, BookOpen, Tag, ThumbsUp, Loader, ArrowLeft, TrendingUp } from 'lucide-react'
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

export default function SearchPage() {
  const [searchTerm, setSearchTerm] = useState('')
  const [results, setResults] = useState<Series[]>([])
  const [isSearching, setIsSearching] = useState(false);
  const [popularSeries, setPopularSeries] = useState<Series[]>([]);
  const router = useRouter()

  const recommendedSeries = useMemo(() => {
    if (results.length > 0 && results.length <= 2) {
      const resultIds = new Set(results.map(r => r.id))
      return seriesData
        .filter(series => !resultIds.has(series.id))
        .sort((a, b) => b.rating - a.rating)
        .slice(0, 2) 
    }
    return []
  }, [results])

  useEffect(() => {
    if (popularSeries.length === 0) {
      const sortedByRating = [...seriesData].sort((a, b) => b.rating - a.rating).slice(0, 10);
      setPopularSeries(sortedByRating);
    }
  }, [popularSeries.length]);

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

  const handleResultClick = (slug: string) => {
    router.push(`/seri/${slug}`)
  }

  const renderSeriesCard = (series: Series, index: number) => (
    <motion.div
      key={series.id}
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -20 }}
      transition={{ delay: index * 0.05 }}
      onClick={() => handleResultClick(series.slug)}
      className="bg-white/5 hover:bg-white/10 p-2 rounded-xl cursor-pointer transition-colors flex gap-3 items-start"
    >
      <div className="relative flex-shrink-0">
        <img src={series.image} alt={series.title} className="w-20 h-28 object-cover rounded-lg shadow-md" />
        <div className="absolute bottom-1 right-1 bg-black/70 text-white text-xs font-bold px-1.5 py-0.5 rounded-md flex items-center gap-1">
          <Star className="w-3 h-3 text-yellow-400" />
          <span>{series.rating}</span>
        </div>
      </div>
      <div className="flex-grow pt-1">
        <h3 className="text-white font-bold text-md mb-1 line-clamp-1">{series.title}</h3>
        <div className="flex items-center gap-1.5 mb-2 text-gray-400">
          <Tag className="w-3.5 h-3.5" />
          <p className="text-xs line-clamp-1">{series.genre.join(', ')}</p>
        </div>
        <div className="flex items-start gap-1.5 text-gray-400">
          <BookOpen className="w-3.5 h-3.5 mt-0.5 flex-shrink-0" />
          <p className="text-xs line-clamp-2">{series.about}</p>
        </div>
      </div>
    </motion.div>
  )

  return (
    <div className="min-h-screen bg-[var(--bg-primary)] text-white">
      <header className="sticky top-0 z-10 bg-[var(--bg-secondary)]/80 backdrop-blur-md">
        <div className="container mx-auto px-4">
          <div className="flex items-center gap-3 h-16">
            <button onClick={() => router.back()} className="p-2 -ml-2 text-gray-300 hover:text-white">
              <ArrowLeft />
            </button>
            <div className="relative w-full">
              {isSearching ? (
                <Loader className="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 w-5 h-5 animate-spin" />
              ) : (
                <Search className="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 w-5 h-5" />
              )}
              <input
                type="text"
                placeholder="Seri ara..."
                className="w-full bg-[var(--bg-primary)] border border-[var(--border-primary)]/20 rounded-full h-10 pl-10 pr-4 text-sm focus:outline-none focus:ring-2 focus:ring-[var(--accent)]"
                value={searchTerm}
                onChange={(e) => setSearchTerm(e.target.value)}
                autoFocus
              />
            </div>
          </div>
        </div>
      </header>

      <main className="container mx-auto px-4 py-4">
        <AnimatePresence>
          {searchTerm.length > 1 ? (
            results.length > 0 ? (
              <motion.div
                className="grid grid-cols-1 gap-3"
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
            )
          ) : (
            <div>
              <h3 className="text-lg font-bold text-white mb-3 flex items-center gap-2">
                <TrendingUp className="text-yellow-400" />
                Popüler Seriler
              </h3>
              <div className="grid grid-cols-1 gap-3">
                {popularSeries.map(renderSeriesCard)}
              </div>
            </div>
          )}
        </AnimatePresence>
        
        {searchTerm.length > 1 && recommendedSeries.length > 0 && (
          <div className="mt-8">
            <motion.h3
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              className="text-lg font-bold text-white mb-3 flex items-center gap-2"
            >
              <ThumbsUp className="text-green-400" />
              Şunları da beğenebilirsiniz
            </motion.h3>
            <motion.div
              className="grid grid-cols-1 gap-3"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
            >
              {recommendedSeries.map(renderSeriesCard)}
            </motion.div>
          </div>
        )}
      </main>
    </div>
  )
}
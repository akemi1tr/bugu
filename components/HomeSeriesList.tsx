'use client'

import { useState } from 'react'
import WebtoonCard from './WebtoonCard'
import seriesData from '@/public/data/series.json'

interface Series {
  id: number
  title: string
  slug: string
  alternativeNames: string[]
  image: string
  banner: string
  gallery: string[]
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
}

export default function HomeSeriesList() {
  const [currentPage, setCurrentPage] = useState(1)
  const itemsPerPage = 8
  
  const indexOfLastItem = currentPage * itemsPerPage
  const indexOfFirstItem = indexOfLastItem - itemsPerPage
  const currentItems = seriesData.slice(indexOfFirstItem, indexOfLastItem)
  
  const totalPages = Math.ceil(seriesData.length / itemsPerPage)
  
  const handlePrevPage = () => {
    setCurrentPage(prev => Math.max(prev - 1, 1))
  }
  
  const handleNextPage = () => {
    setCurrentPage(prev => Math.min(prev + 1, totalPages))
  }

  return (
    <div>
      <h2 className="text-xl sm:text-2xl font-bold text-white mb-6">Son Güncellemeler</h2>
      <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-6 mb-8">
        {currentItems.map((series) => (
          <WebtoonCard key={series.id} {...series} />
        ))}
      </div>
      
      <div className="flex justify-center items-center gap-4">
        <button
          onClick={handlePrevPage}
          disabled={currentPage === 1}
          className={`px-4 py-2 rounded-lg text-sm font-semibold transition-colors ${
            currentPage === 1
              ? 'bg-gray-800 text-gray-500 cursor-not-allowed'
              : 'bg-gray-700 text-gray-300 hover:bg-gray-600 hover:text-white'
          }`}
        >
          ← Önceki
        </button>
        
        <span className="text-gray-400 text-sm">
          Sayfa <span className="text-white font-bold">{currentPage}</span> / {totalPages}
        </span>
        
        <button
          onClick={handleNextPage}
          disabled={currentPage === totalPages}
          className={`px-4 py-2 rounded-lg text-sm font-semibold transition-colors ${
            currentPage === totalPages
              ? 'bg-gray-800 text-gray-500 cursor-not-allowed'
              : 'bg-gray-700 text-gray-300 hover:bg-gray-600 hover:text-white'
          }`}
        >
          Sonraki →
        </button>
      </div>
    </div>
  )
}
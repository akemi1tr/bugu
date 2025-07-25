'use client'

import { useState, useEffect } from 'react'
import { useParams } from 'next/navigation'
import { Metadata } from 'next'
import Link from 'next/link'
import Script from 'next/script'
import { Search, Star, Heart, Eye, ChevronDown, Circle, BookOpen, Clock, Calendar, User, Hash } from 'lucide-react'
import ReactionSystem from '@/components/ReactionSystem'
import CommentSystem from '@/components/CommentSystem'
import SliderBottom from '@/components/SliderBottom'

interface Series {
  id: number
  title: string
  slug: string
  alternativeNames: string[]
  image: string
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

export default function SerieDetailPage() {
  const params = useParams()
  const slug = params.slug as string
  const [series, setSeries] = useState<Series | null>(null)
  const [isBookmarked, setIsBookmarked] = useState(false)
  const [isFavorited, setIsFavorited] = useState(false)
  const [isInLibrary, setIsInLibrary] = useState(false)
  const [userRating, setUserRating] = useState(0)
  const [activeTab, setActiveTab] = useState<'ozet' | 'bolumler'>('ozet')
  const [showMore, setShowMore] = useState(false)
  const [showAllChapters, setShowAllChapters] = useState(false)
  const [showMoreChaptersInSummary, setShowMoreChaptersInSummary] = useState(false)

  useEffect(() => {
    async function loadSeries() {
      try {
        const response = await fetch('/data/series.json')
        const data: Series[] = await response.json()
        const foundSeries = data.find(s => s.slug === slug)
        setSeries(foundSeries || null)
      } catch (error) {
        console.error('Seri yüklenemedi:', error)
      }
    }
    loadSeries()
  }, [slug])

  const handleRating = (rating: number) => {
    setUserRating(rating)
    if (series) {
      setSeries({
        ...series,
        rating: ((series.rating * 100 + rating) / 101)
      })
    }
  }

  const handleFavorite = () => {
    setIsFavorited(!isFavorited)
    if (series) {
      setSeries({
        ...series,
        bookmarked: isFavorited ? series.bookmarked - 1 : series.bookmarked + 1
      })
    }
  }

  const handleLibrary = () => {
    setIsInLibrary(!isInLibrary)
  }

  if (!series) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center text-white">
          <div className="animate-spin rounded-full h-32 w-32 border-b-2 border-white mx-auto mb-4"></div>
          <p>Yükleniyor...</p>
        </div>
      </div>
    )
  }

  const formatNumber = (num: number) => {
    if (num >= 1000000) {
      return (num / 1000000).toFixed(1) + 'M'
    }
    if (num >= 1000) {
      return (num / 1000).toFixed(1) + 'K'
    }
    return num.toString()
  }

  const totalChapters = parseInt(series.chapter.split(' ')[1])
  const chaptersToShow = showAllChapters ? totalChapters : 10

  const structuredData = {
    "@context": "https://schema.org",
    "@type": "Book",
    "name": series.title,
    "alternateName": series.alternativeNames,
    "author": {
      "@type": "Person",
      "name": series.author
    },
    "genre": series.genre,
    "description": series.about,
    "image": series.image,
    "url": `https://wikie.com/seri/${series.slug}`,
    "datePublished": series.releaseDate,
    "dateModified": series.lastUpdated,
    "inLanguage": "tr-TR",
    "publisher": {
      "@type": "Organization",
      "name": "Wikie",
      "url": "https://wikie.com"
    },
    "aggregateRating": {
      "@type": "AggregateRating",
      "ratingValue": series.rating,
      "ratingCount": series.bookmarked,
      "bestRating": 5,
      "worstRating": 1
    },
    "numberOfPages": series.totalPages,
    "bookFormat": "EBook",
    "isAccessibleForFree": true,
    "copyrightYear": new Date(series.releaseDate).getFullYear(),
    "keywords": [...series.genre, series.type, "türkçe", "manga", "webtoon"].join(", ")
  }

  return (
    <div className="min-h-screen bg-[var(--bg-primary)] text-white">
      <Script
        id="series-structured-data"
        type="application/ld+json"
        dangerouslySetInnerHTML={{
          __html: JSON.stringify(structuredData),
        }}
      />
      {/* Banner Section */}
      <div className="relative h-96">
        <img
          src={series.banner}
          alt={`${series.title} banner`}
          className="w-full h-full object-cover"
        />
        <div className="absolute inset-0 bg-gradient-to-t from-[var(--bg-primary)] via-[var(--bg-primary)]/80 to-transparent" />
        <div className="absolute bottom-0 left-0 p-8 md:p-12">
          <h1 className="text-4xl md:text-6xl font-bold text-white drop-shadow-lg">
            {series.title}
          </h1>
          <div className="flex items-center gap-4 mt-4">
            <span className="bg-red-500 text-white px-3 py-1 rounded-full text-sm font-bold drop-shadow-md">
              {series.type}
            </span>
            <div className="flex items-center gap-2">
              <Star className="w-5 h-5 text-yellow-400 drop-shadow-md" />
              <span className="font-bold drop-shadow-md">{series.rating.toFixed(1)}</span>
            </div>
            <div className="flex items-center gap-2">
              <Heart className="w-5 h-5 text-pink-500 drop-shadow-md" />
              <span className="font-bold drop-shadow-md">{formatNumber(series.likes)}</span>
            </div>
            <div className="flex items-center gap-2">
              <Eye className="w-5 h-5 text-cyan-400 drop-shadow-md" />
              <span className="font-bold drop-shadow-md">{formatNumber(series.views)}</span>
            </div>
          </div>
        </div>
      </div>

      {/* Main Content */}
      <div className="container mx-auto p-4 md:p-8">
        <div className="flex flex-col lg:flex-row gap-8">
          {/* Left Sidebar */}
          <div className="w-full lg:w-1/4">
            <img
              alt={`${series.title} kapağı`}
              src={series.image}
              className="object-cover rounded-xl shadow-lg w-full"
            />
            <div className="mt-4 flex gap-2">
              <Link href={`/seri/${series.slug}/bolum/1`} className="flex-1">
                <button className="w-full bg-red-500 hover:bg-red-600 text-white font-bold py-3 px-4 rounded-lg transition-colors flex items-center justify-center gap-2">
                  <Eye className="w-5 h-5" />
                  İlk Bölümü Oku
                </button>
              </Link>
              <button
                onClick={handleFavorite}
                className={`p-3 rounded-lg transition-colors ${
                  isFavorited
                    ? 'bg-pink-500 hover:bg-pink-600'
                    : 'bg-gray-800 hover:bg-gray-700'
                }`}
                title="Favorilere Ekle"
              >
                <Heart className="w-5 h-5" />
              </button>
              <button
                onClick={handleLibrary}
                className={`p-3 rounded-lg transition-colors ${
                  isInLibrary
                    ? 'bg-green-500 hover:bg-green-600'
                    : 'bg-gray-800 hover:bg-gray-700'
                }`}
                title="Kütüphaneye Ekle"
              >
                <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor" className="w-5 h-5">
                  <path d="M11.25 4.533A9.707 9.707 0 0 0 6 3a9.735 9.735 0 0 0-3.25.555.75.75 0 0 0-.5.707v14.25a.75.75 0 0 0 1 .708A8.237 8.237 0 0 1 6 18.75c1.995 0 3.823.707 5.25 1.886V4.533ZM12.75 20.636A8.214 8.214 0 0 1 18 18.75c.966 0 1.89.166 2.75.47a.75.75 0 0 0 1-.708V4.262a.75.75 0 0 0-.5-.707A9.735 9.735 0 0 0 18 3a9.707 9.707 0 0 0-5.25 1.533v16.103Z"></path>
                </svg>
              </button>
            </div>
            <div className="mt-6 bg-gray-900/50 p-4 rounded-lg">
                <div className="space-y-3">
                    <div className="flex items-center justify-between">
                        <div className="flex items-center gap-2">
                            <User className="w-4 h-4 text-white" />
                            <span className="text-white font-medium">Yazar</span>
                        </div>
                        <span className="text-white font-medium">{series.author}</span>
                    </div>
                    
                    <div className="flex items-center justify-between">
                        <div className="flex items-center gap-2">
                            <Hash className="w-4 h-4 text-white" />
                            <span className="text-white font-medium">Tür</span>
                        </div>
                        <span className="text-white font-medium">{series.type}</span>
                    </div>
                    
                    <div className="flex items-center justify-between">
                        <div className="flex items-center gap-2">
                            <Circle className="w-4 h-4 text-white" />
                            <span className="text-white font-medium">Durum</span>
                        </div>
                        <span className="text-white font-medium">Devam Ediyor</span>
                    </div>
                    
                    <div className="flex items-center justify-between">
                        <div className="flex items-center gap-2">
                            <BookOpen className="w-4 h-4 text-white" />
                            <span className="text-white font-medium">Bölüm Sayısı</span>
                        </div>
                        <span className="text-white font-medium">{totalChapters}</span>
                    </div>
                    
                    <div className="flex items-center justify-between">
                        <div className="flex items-center gap-2">
                            <Clock className="w-4 h-4 text-white" />
                            <span className="text-white font-medium">Güncelleme Tarihi</span>
                        </div>
                        <span className="text-white font-medium">{series.lastUpdated}</span>
                    </div>
                    
                    <div className="flex items-center justify-between">
                        <div className="flex items-center gap-2">
                            <Calendar className="w-4 h-4 text-white" />
                            <span className="text-white font-medium">Oluşturulma Tarihi</span>
                        </div>
                        <span className="text-white font-medium">{series.createdDate}</span>
                    </div>
                </div>
            </div>
          </div>

          {/* Right Content */}
          <div className="w-full lg:w-3/4">
            <div className="flex gap-4 mb-6 border-b border-gray-800">
              <button
                onClick={() => setActiveTab('ozet')}
                className={`py-3 px-4 font-semibold transition-colors ${
                  activeTab === 'ozet'
                    ? 'text-[var(--accent)] border-b-2 border-[var(--accent)]'
                    : 'text-gray-400 hover:text-white'
                }`}
              >
                Özet
              </button>
              <button
                onClick={() => setActiveTab('bolumler')}
                className={`py-3 px-4 font-semibold transition-colors ${
                  activeTab === 'bolumler'
                    ? 'text-[var(--accent)] border-b-2 border-[var(--accent)]'
                    : 'text-gray-400 hover:text-white'
                }`}
              >
                Bölümler
              </button>
            </div>

            {activeTab === 'ozet' && (
              <div className="space-y-8">
                <div>
                  <h2 className="text-2xl font-bold mb-4">Hakkında</h2>
                  <div className="bg-gray-900/50 p-5 rounded-lg">
                    <p className="text-gray-300 leading-relaxed">
                      {showMore ? series.about : `${series.about.substring(0, 250)}...`}
                    </p>
                    <button
                      onClick={() => setShowMore(!showMore)}
                      className="text-[var(--accent)] hover:text-[var(--accent-hover)] font-medium mt-3 flex items-center gap-1"
                    >
                      {showMore ? 'Daha Az Göster' : 'Devamını Oku'}
                      <ChevronDown className={`w-4 h-4 transition-transform ${showMore ? 'rotate-180' : ''}`} />
                    </button>
                  </div>
                </div>

                <div>
                  <h2 className="text-2xl font-bold mb-4">Etiketler</h2>
                  <div className="flex flex-wrap gap-2">
                    {series.genre.map((g, index) => (
                      <span
                        key={index}
                        className="bg-gray-800 text-gray-300 px-3 py-1 rounded-full text-sm font-medium hover:bg-gray-700 cursor-pointer"
                      >
                        {g}
                      </span>
                    ))}
                  </div>
                </div>

                <div className="mt-8">
                  <SliderBottom variant="series" />
                </div>
                
                <div>
                  <h3 className="text-2xl font-bold mb-4">Son Bölümler</h3>
                  <div className="space-y-2">
                    {Array.from({ length: showMoreChaptersInSummary ? Math.min(10, totalChapters) : Math.min(5, totalChapters) }, (_, i) => {
                      const chapterNum = totalChapters - i
                      return (
                        <Link
                          key={i}
                          href={`/seri/${series.slug}/bolum/${chapterNum}`}
                          className="flex items-center justify-between p-3 bg-gray-900/50 hover:bg-gray-800/70 rounded-lg transition-colors group"
                        >
                          <div className="flex items-center gap-4">
                            <img
                              src={series.image}
                              alt={`Bölüm ${chapterNum}`}
                              className="w-16 h-16 object-cover rounded-md"
                            />
                            <div>
                              <span className="text-white font-semibold">Bölüm {chapterNum}</span>
                              <div className="text-gray-400 text-xs mt-1">
                                {i === 0 ? 'Bugün' : `${i + 1} gün önce`}
                              </div>
                            </div>
                          </div>
                          <div className="flex items-center gap-2">
                            {i === 0 && (
                                <span className="text-white text-xs px-2 py-1 rounded-full font-bold bg-red-500">
                                YENİ
                                </span>
                            )}
                            <ChevronDown className="w-5 h-5 text-gray-500 group-hover:text-white transform -rotate-90" />
                          </div>
                        </Link>
                      )
                    })}
                  </div>
                  {totalChapters > 5 && (
                    <div className="mt-4">
                      <button
                        onClick={() => setShowMoreChaptersInSummary(!showMoreChaptersInSummary)}
                        className="w-full bg-gray-800 hover:bg-gray-700 text-white px-4 py-2 rounded-lg font-medium transition-colors text-sm"
                      >
                        {showMoreChaptersInSummary ? 'Daha Az Göster' : `Tüm Son Bölümleri Göster`}
                      </button>
                    </div>
                  )}
                </div>

                <CommentSystem seriesSlug={series.slug} />
              </div>
            )}

            {activeTab === 'bolumler' && (
              <div className="space-y-6">
                <div className="relative">
                  <input
                    type="text"
                    placeholder="Bölüm ara..."
                    className="w-full bg-gray-900/50 text-white placeholder-gray-400 px-4 py-3 rounded-lg border-2 border-transparent focus:border-red-500 focus:outline-none transition-colors"
                  />
                  <Search className="absolute right-4 top-3.5 w-5 h-5 text-gray-400" />
                </div>

                <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
                  {Array.from({ length: chaptersToShow }, (_, i) => {
                    const chapterNum = totalChapters - i
                    return (
                      <Link
                        key={i}
                        href={`/seri/${series.slug}/bolum/${chapterNum}`}
                        className="flex items-center justify-between p-3 bg-gray-900/50 hover:bg-gray-800/70 rounded-lg transition-colors group"
                      >
                        <div className="flex items-center gap-3">
                          <div>
                            <span className="text-white font-semibold">Bölüm {chapterNum}</span>
                            <div className="text-gray-400 text-xs mt-1">
                              {i === 0 ? 'Bugün' : `${i + 1} gün önce`}
                            </div>
                          </div>
                        </div>
                        <div className="flex items-center gap-2">
                            {i === 0 && (
                                <span className="text-white text-xs px-2 py-1 rounded-full font-bold bg-red-500">
                                YENİ
                                </span>
                            )}
                        </div>
                      </Link>
                    )
                  })}
                </div>

                {totalChapters > 10 && (
                  <div className="text-center">
                    <button
                      onClick={() => setShowAllChapters(!showAllChapters)}
                      className="w-full bg-gray-800 hover:bg-gray-700 text-white px-4 py-2 rounded-lg font-medium transition-colors text-sm"
                    >
                      {showAllChapters ? 'Daha Az Göster' : `Tümünü Göster (${totalChapters} Bölüm)`}
                    </button>
                  </div>
                )}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}

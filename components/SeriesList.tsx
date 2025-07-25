'use client'

import { useState, useEffect } from 'react'
import SimpleWebtoonCard from './SimpleWebtoonCard'
import LoadingScreen from './LoadingScreen'
import { Filter, X } from 'lucide-react'

interface Series {
  id: number
  title: string
  slug: string
  image: string
  chapter: string
  rating: number
  isNew: boolean
  genre: string[]
  type: string
  status: string
}

export default function SeriesList() {
  const [seriesData, setSeriesData] = useState<Series[]>([])
  const [loading, setLoading] = useState(true)
  const [searchTerm, setSearchTerm] = useState('');
  const [isSidebarOpen, setIsSidebarOpen] = useState(false);
  const [filters, setFilters] = useState({
    status: 'all',
    type: 'all',
    genres: [] as string[],
  });

  useEffect(() => {
    async function loadSeriesData() {
      try {
        const hasLoaded = sessionStorage.getItem('series_loaded')
        if (!hasLoaded) {
          setLoading(true)
        }
        
        const response = await fetch('/data/series.json')
        const data: Series[] = await response.json()
        setSeriesData(data)
        
        if (!hasLoaded) {
          sessionStorage.setItem('series_loaded', 'true')
        }
      } catch (error) {
        console.error('Seriler yüklenemedi:', error)
      } finally {
        setLoading(false)
      }
    }
    loadSeriesData()
  }, [])

  const allGenres = [...new Set(seriesData.flatMap(s => s.genre || []))].sort();

  const handleGenreChange = (genre: string) => {
    setFilters(prevFilters => {
      const newGenres = prevFilters.genres.includes(genre)
        ? prevFilters.genres.filter(g => g !== genre)
        : [...prevFilters.genres, genre];
      return { ...prevFilters, genres: newGenres };
    });
  };

  const filteredSeries = seriesData.filter(series => {
    const matchesSearch = series.title.toLowerCase().includes(searchTerm.toLowerCase());
    const matchesStatus = filters.status === 'all' || series.status === filters.status;
    const matchesType = filters.type === 'all' || series.type === filters.type;
    const matchesGenres = filters.genres.length === 0 || filters.genres.every(g => series.genre?.includes(g));
    return matchesSearch && matchesStatus && matchesType && matchesGenres;
  });
  
  const clearFilters = () => {
    setFilters({ status: 'all', type: 'all', genres: [] });
    setSearchTerm('');
    setIsSidebarOpen(false);
  }

  const activeFilterCount = (filters.status !== 'all' ? 1 : 0) + 
                            (filters.type !== 'all' ? 1 : 0) + 
                            filters.genres.length +
                            (searchTerm ? 1 : 0);

  if (loading) {
    return <LoadingScreen isLoading={loading} />
  }

  return (
    <div className="relative min-h-screen text-white flex">
      <div 
        className={`fixed inset-0 bg-black/60 z-30 transition-opacity ${isSidebarOpen ? 'opacity-100' : 'opacity-0 pointer-events-none'}`}
        onClick={() => setIsSidebarOpen(false)}
      />
      <aside className={`fixed top-0 left-0 h-full bg-[var(--bg-secondary)]/95 backdrop-blur-lg border-r border-white/10 z-40 transition-transform duration-300 ease-in-out ${isSidebarOpen ? 'translate-x-0' : '-translate-x-full'} w-80`}>
        <div className="p-6 h-full flex flex-col">
          <div className="flex justify-between items-center mb-8">
            <h3 className="text-xl font-bold">Filtrele</h3>
            <button onClick={() => setIsSidebarOpen(false)} className="text-gray-400 hover:text-white"><X size={24} /></button>
          </div>
          <div className="space-y-6 overflow-y-auto flex-grow pr-2">
            <div>
              <h4 className="font-semibold mb-3 text-gray-300">Durum</h4>
              <div className="flex flex-wrap gap-2">
                {['all', 'Devam Ediyor', 'Tamamlandı', 'Bırakıldı'].map(status => (
                  <button key={status} onClick={() => setFilters(f => ({...f, status}))} className={`px-3 py-1.5 text-sm rounded-full transition-colors ${filters.status === status ? 'bg-pink-600 text-white font-semibold' : 'bg-[var(--bg-primary)] text-gray-300 hover:bg-white/10'}`}>
                    {status === 'all' ? 'Tümü' : status}
                  </button>
                ))}
              </div>
            </div>
            <div>
              <h4 className="font-semibold mb-3 text-gray-300">Tip</h4>
              <div className="flex flex-wrap gap-2">
                {['all', 'Manhwa', 'Manga', 'Manhua'].map(type => (
                  <button key={type} onClick={() => setFilters(f => ({...f, type}))} className={`px-3 py-1.5 text-sm rounded-full transition-colors ${filters.type === type ? 'bg-pink-600 text-white font-semibold' : 'bg-[var(--bg-primary)] text-gray-300 hover:bg-white/10'}`}>
                    {type === 'all' ? 'Tümü' : type}
                  </button>
                ))}
              </div>
            </div>
            <div>
              <h4 className="font-semibold mb-3 text-gray-300">Türler</h4>
              <div className="space-y-2 max-h-64 overflow-y-auto pr-2">
                {allGenres.map(genre => (
                  <label key={genre} className="flex items-center gap-3 cursor-pointer p-2 rounded-md hover:bg-white/10 transition-colors">
                    <input 
                      type="checkbox"
                      checked={filters.genres.includes(genre)}
                      onChange={() => handleGenreChange(genre)}
                      className="h-4 w-4 rounded bg-gray-700 border-gray-600 text-pink-600 focus:ring-pink-500 focus:ring-offset-0"
                    />
                    <span className="text-sm">{genre}</span>
                  </label>
                ))}
              </div>
            </div>
          </div>
          <div className="pt-6 mt-4 border-t border-white/10">
            <button onClick={clearFilters} className="w-full text-center bg-gray-700 hover:bg-gray-600 text-white font-bold py-2.5 px-4 rounded-lg transition-colors">
              Filtreleri Temizle
            </button>
          </div>
        </div>
      </aside>

      <main className="flex-1 transition-all duration-300 ease-in-out">
        <div className="container mx-auto px-4 sm:px-6 lg:px-8 py-8">
          <div className="text-center mb-12">
            <h1 className="text-5xl font-bold mb-2">Seriler</h1>
            <p className="text-lg text-gray-400">Platformumuzdaki geniş ve özel eser yelpazesini keşfedin.</p>
          </div>

          <div className="flex items-center gap-4 mb-8">
            <button onClick={() => setIsSidebarOpen(true)} className="relative flex items-center gap-2 bg-[var(--bg-secondary)] text-white px-4 py-2 rounded-lg hover:bg-white/10 transition-colors">
              <Filter size={18} />
              <span>Filtrele</span>
              {activeFilterCount > 0 && (
                <span className="absolute -top-2 -right-2 bg-pink-600 text-white text-xs w-5 h-5 rounded-full flex items-center justify-center border-2 border-black">
                  {activeFilterCount}
                </span>
              )}
            </button>
            <div className="relative flex-grow">
              <input
                type="text"
                placeholder="Seri ara..."
                value={searchTerm}
                onChange={(e) => setSearchTerm(e.target.value)}
                className="bg-[var(--bg-secondary)] w-full rounded-full pl-10 pr-4 py-2 text-white placeholder-gray-500 focus:outline-none focus:ring-2 focus:ring-pink-500"
              />
              <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="absolute left-3.5 top-1/2 -translate-y-1/2 w-4 h-4 text-gray-500">
                <path d="m21 21-4.34-4.34"/>
                <circle cx="11" cy="11" r="8"/>
              </svg>
            </div>
          </div>

          <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-x-6 gap-y-10">
            {filteredSeries.map((series) => (
              <SimpleWebtoonCard key={series.id} {...series} />
            ))}
          </div>
        </div>
      </main>
    </div>
  )
}

'use client'

import { useState, useEffect } from 'react'
import { useParams, useRouter } from 'next/navigation'
import { 
  Plus, 
  Search, 
  Edit, 
  Trash2, 
  Upload,
  X,
  Save,
  ArrowLeft,
  Calendar,
  BookOpen
} from 'lucide-react'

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

interface Chapter {
  id: number
  number: number
  title?: string
  image?: string
  publishDate: string
  isNew: boolean
}

export default function BolumlerPage() {
  const params = useParams()
  const router = useRouter()
  const seriesId = params.id as string
  
  const [series, setSeries] = useState<Series | null>(null)
  const [chapters, setChapters] = useState<Chapter[]>([])
  const [filteredChapters, setFilteredChapters] = useState<Chapter[]>([])
  const [searchTerm, setSearchTerm] = useState('')
  const [showAddModal, setShowAddModal] = useState(false)
  const [editingChapter, setEditingChapter] = useState<Chapter | null>(null)
  const [loading, setLoading] = useState(true)
  const [sortOrder, setSortOrder] = useState<'newest' | 'oldest'>('newest')

  const [newChapter, setNewChapter] = useState({
    number: 0,
    title: '',
    image: '',
    publishDate: new Date().toISOString().split('T')[0]
  })

  useEffect(() => {
    loadSeriesAndChapters()
  }, [seriesId])

  useEffect(() => {
    let filtered = chapters.filter(chapter => 
      chapter.number.toString().includes(searchTerm) ||
      (chapter.title && chapter.title.toLowerCase().includes(searchTerm.toLowerCase()))
    )
    
    filtered = filtered.sort((a, b) => {
      if (sortOrder === 'newest') {
        return b.number - a.number
      } else {
        return a.number - b.number
      }
    })
    
    setFilteredChapters(filtered)
  }, [searchTerm, chapters, sortOrder])

  const loadSeriesAndChapters = async () => {
    try {
      
      const seriesResponse = await fetch('/data/series.json')
      const seriesData = await seriesResponse.json()
      const foundSeries = seriesData.find((s: Series) => s.id.toString() === seriesId)
      setSeries(foundSeries || null)

      
      const mockChapters: Chapter[] = []
      if (foundSeries) {
        const totalChapters = parseInt(foundSeries.chapter.split(' ')[1]) || 0
        for (let i = 1; i <= totalChapters; i++) {
          mockChapters.push({
            id: i,
            number: i,
            title: `Bölüm ${i}`,
            publishDate: new Date(Date.now() - (totalChapters - i) * 24 * 60 * 60 * 1000).toISOString().split('T')[0],
            isNew: i === totalChapters
          })
        }
      }
      setChapters(mockChapters)
    } catch (error) {
      console.error('Veri yüklenemedi:', error)
    } finally {
      setLoading(false)
    }
  }

  const handleAddChapter = () => {
    setShowAddModal(true)
    setEditingChapter(null)
    const nextChapterNumber = Math.max(...chapters.map(c => c.number), 0) + 1
    setNewChapter({
      number: nextChapterNumber,
      title: `Bölüm ${nextChapterNumber}`,
      image: '',
      publishDate: new Date().toISOString().split('T')[0]
    })
  }

  const handleEditChapter = (chapter: Chapter) => {
    setEditingChapter(chapter)
    setNewChapter({
      number: chapter.number,
      title: chapter.title || '',
      image: chapter.image || '',
      publishDate: chapter.publishDate
    })
    setShowAddModal(true)
  }

  const handleSaveChapter = () => {
    if (editingChapter) {

      setChapters(chapters.map(c => 
        c.id === editingChapter.id 
          ? { ...c, ...newChapter, title: newChapter.title || `Bölüm ${newChapter.number}` }
          : c
      ))
    } else {
    
      const newId = Math.max(...chapters.map(c => c.id), 0) + 1
      setChapters([...chapters, {
        id: newId,
        ...newChapter,
        title: newChapter.title || `Bölüm ${newChapter.number}`,
        isNew: true
      }])
    }
    setShowAddModal(false)
  }

  const handleDeleteChapter = (id: number) => {
    if (confirm('Bu bölümü silmek istediğinizden emin misiniz?')) {
      setChapters(chapters.filter(c => c.id !== id))
    }
  }

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-purple-500"></div>
      </div>
    )
  }

  if (!series) {
    return (
      <div className="text-center py-12">
        <h3 className="text-xl font-semibold text-gray-400 mb-2">Seri bulunamadı</h3>
        <button
          onClick={() => router.back()}
          className="text-purple-400 hover:text-purple-300"
        >
          Geri dön
        </button>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gray-900 text-white">
      <div className="container mx-auto px-0 sm:px-6 py-2 sm:py-6">
        {/* Header */}
        <div className="flex items-center gap-4 mb-6">
          <button
            onClick={() => router.back()}
            className="p-2 text-gray-400 hover:text-white hover:bg-gray-800 rounded-lg transition-colors"
          >
            <ArrowLeft className="w-5 h-5" />
          </button>
          <h1 className="text-2xl font-bold text-white">Bölüm Yönetimi</h1>
        </div>

        {/* Seri Bilgileri */}
        <div className="flex flex-col lg:flex-row gap-8 mb-8">
          {/* Sol: Seri Kapağı */}
          <div className="lg:w-1/4">
            <img
              src={series.image}
              alt={series.title}
              className="w-full mx-auto lg:mx-0 rounded-lg shadow-lg"
            />
          </div>

          {/* Sağ: Seri Detayları */}
          <div className="lg:w-3/4">
            <h2 className="text-3xl font-bold text-white mb-4">{series.title}</h2>
            
            <div className="flex flex-wrap gap-4 mb-6">
              <div className="flex items-center gap-2 text-purple-400">
                <Calendar className="w-4 h-4" />
                <span className="text-sm">Son Güncelleme: {series.lastUpdated}</span>
              </div>
              <div className="flex items-center gap-2 text-purple-400">
                <BookOpen className="w-4 h-4" />
                <span className="text-sm">Toplam Bölüm: {chapters.length}</span>
              </div>
            </div>

            {/* Kaynaklar */}
            <div className="bg-gray-800 rounded-lg p-4 mb-6">
              <h3 className="text-white font-medium mb-3">Kaynaklar</h3>
              <div className="flex gap-3">
                <button className="flex items-center gap-2 bg-gray-700 hover:bg-gray-600 text-white px-4 py-2 rounded-lg transition-colors">
                  <Upload className="w-4 h-4" />
                  Türkçe Kaynak
                </button>
                <button className="flex items-center gap-2 bg-gray-700 hover:bg-gray-600 text-white px-4 py-2 rounded-lg transition-colors">
                  <Upload className="w-4 h-4" />
                  Raw Kaynak
                </button>
              </div>
            </div>

            {/* Terimler */}
            <div className="mb-6">
              <div className="flex items-center justify-between mb-3">
                <h3 className="text-white font-medium">Terimler</h3>
                <button className="bg-purple-600 hover:bg-purple-700 text-white px-4 py-2 rounded-lg text-sm transition-colors">
                  Terimleri İndir
                </button>
              </div>
              <div className="flex gap-2">
                <span className="bg-gray-700 text-gray-300 px-3 py-1 rounded-full text-sm">Sensei</span>
                <span className="bg-gray-700 text-gray-300 px-3 py-1 rounded-full text-sm">Öğretmen</span>
              </div>
            </div>
          </div>
        </div>

        {/* Bölümler Bölümü */}
        <div className="bg-gray-800 rounded-lg px-2 sm:px-6 py-2 sm:py-6">
          <div className="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 mb-6">
            <h3 className="text-xl font-bold text-white">Bölümler</h3>
            <button
              onClick={handleAddChapter}
              className="bg-purple-600 hover:bg-purple-700 text-white font-medium py-2 px-4 rounded-lg flex items-center gap-2 transition-colors"
            >
              <Plus className="w-5 h-5" />
              Yeni Bölüm Ekle
            </button>
          </div>

          {/* Arama ve Sıralama */}
          <div className="flex flex-col sm:flex-row gap-4 mb-6">
            <div className="relative flex-1">
              <input
                type="text"
                placeholder="Bölüm ara..."
                value={searchTerm}
                onChange={(e) => setSearchTerm(e.target.value)}
                className="w-full bg-gray-700 text-white placeholder-gray-400 px-4 py-3 pl-12 rounded-lg border-2 border-transparent focus:border-purple-500 focus:outline-none transition-colors"
              />
              <Search className="absolute left-4 top-3.5 w-5 h-5 text-gray-400" />
            </div>
            <select
              value={sortOrder}
              onChange={(e) => setSortOrder(e.target.value as 'newest' | 'oldest')}
              className="bg-gray-700 text-white px-4 py-3 rounded-lg border-2 border-transparent focus:border-purple-500 focus:outline-none"
            >
              <option value="newest">En Yeni</option>
              <option value="oldest">En Eski</option>
            </select>
          </div>

          {/* Bölümler Grid */}
          <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-1 sm:gap-4">
            {filteredChapters.map((chapter) => (
              <div
                key={chapter.id}
                className="bg-gray-700 rounded-lg p-1 sm:p-4 hover:bg-gray-600 transition-colors group relative"
              >
                {/* Bölüm Kapağı */}
                <div className="aspect-[3/4] bg-gray-600 rounded-lg mb-3 overflow-hidden">
                  {chapter.image ? (
                    <img
                      src={chapter.image}
                      alt={`Bölüm ${chapter.number}`}
                      className="w-full h-full object-cover object-center"
                    />
                  ) : (
                    <div className="w-full h-full flex items-center justify-center text-gray-400">
                      <BookOpen className="w-8 h-8" />
                    </div>
                  )}
                </div>

                {/* Bölüm Bilgileri */}
                <div className="mb-3">
                  <div className="flex items-center justify-between">
                    <h4 className="text-white font-medium text-sm mb-1">
                      Bölüm {chapter.number}
                    </h4>
                    {/* Sağdaki Ok - Bölüm Linkini Göster */}
                    <button
                      onClick={() => {
                        // Bölüm linkini göster
                        const chapterLink = `/seri/${series?.slug}/bolum/${chapter.number}`;
                        // Link'i clipboard'a kopyala ve kullanıcıya göster
                        navigator.clipboard.writeText(window.location.origin + chapterLink);
                        alert(`Bölüm linki kopyalandı:\n${window.location.origin + chapterLink}`);
                      }}
                      className="text-gray-400 hover:text-white transition-colors p-1 rounded hover:bg-gray-600"
                      title="Bölüm linkini kopyala"
                    >
                      <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                      </svg>
                    </button>
                  </div>
                  {chapter.title && chapter.title !== `Bölüm ${chapter.number}` && (
                    <p className="text-gray-400 text-xs">{chapter.title}</p>
                  )}
                  <p className="text-gray-500 text-xs mt-1">{chapter.publishDate}</p>
                  
                  {/* Bölüm Linki - Ok'a basınca görünür */}
                  <div className="mt-2 opacity-0 group-hover:opacity-100 transition-opacity">
                    <div className="bg-gray-800 rounded p-2 text-xs">
                      <span className="text-gray-400">Link: </span>
                      <span className="text-purple-400 break-all">
                        /seri/{series?.slug}/bolum/{chapter.number}
                      </span>
                    </div>
                  </div>
                </div>

                {/* İşlem Butonları */}
                <div className="flex gap-2 opacity-0 group-hover:opacity-100 transition-opacity">
                  <button
                    onClick={() => handleEditChapter(chapter)}
                    className="flex-1 bg-blue-600 hover:bg-blue-700 text-white py-1 px-2 rounded text-xs transition-colors"
                  >
                    <Edit className="w-3 h-3 mx-auto" />
                  </button>
                  <button
                    onClick={() => handleDeleteChapter(chapter.id)}
                    className="flex-1 bg-red-600 hover:bg-red-700 text-white py-1 px-2 rounded text-xs transition-colors"
                  >
                    <Trash2 className="w-3 h-3 mx-auto" />
                  </button>
                </div>
              </div>
            ))}
          </div>

          {filteredChapters.length === 0 && (
            <div className="text-center py-12">
              <BookOpen className="w-16 h-16 text-gray-600 mx-auto mb-4" />
              <h3 className="text-xl font-semibold text-gray-400 mb-2">Bölüm bulunamadı</h3>
              <p className="text-gray-500">Henüz bölüm eklenmemiş veya arama kriterlerinize uygun bölüm yok.</p>
            </div>
          )}
        </div>
      </div>

     
      {showAddModal && (
        <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50 p-4">
          <div className="bg-gray-800 rounded-lg w-full max-w-2xl">
            <div className="flex items-center justify-between p-6 border-b border-gray-700">
              <h2 className="text-2xl font-bold text-white">
                {editingChapter ? 'Bölüm Düzenle' : 'Yeni Bölüm Ekle'}
              </h2>
              <button
                onClick={() => setShowAddModal(false)}
                className="text-gray-400 hover:text-white"
              >
                <X className="w-6 h-6" />
              </button>
            </div>

            <div className="p-6 space-y-6">
              <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
                <div>
                  <label className="block text-white font-medium mb-2">Bölüm Numarası</label>
                  <input
                    type="number"
                    min="1"
                    value={newChapter.number}
                    onChange={(e) => setNewChapter({...newChapter, number: parseInt(e.target.value)})}
                    className="w-full bg-gray-700 text-white px-4 py-2 rounded-lg border-2 border-transparent focus:border-purple-500 focus:outline-none"
                  />
                </div>

                <div>
                  <label className="block text-white font-medium mb-2">Yayın Tarihi</label>
                  <input
                    type="date"
                    value={newChapter.publishDate}
                    onChange={(e) => setNewChapter({...newChapter, publishDate: e.target.value})}
                    className="w-full bg-gray-700 text-white px-4 py-2 rounded-lg border-2 border-transparent focus:border-purple-500 focus:outline-none"
                  />
                </div>
              </div>

              <div>
                <label className="block text-white font-medium mb-2">Bölüm Başlığı (İsteğe Bağlı)</label>
                <input
                  type="text"
                  value={newChapter.title}
                  onChange={(e) => setNewChapter({...newChapter, title: e.target.value})}
                  className="w-full bg-gray-700 text-white px-4 py-2 rounded-lg border-2 border-transparent focus:border-purple-500 focus:outline-none"
                  placeholder={`Bölüm ${newChapter.number}`}
                />
              </div>

              <div>
                <label className="block text-white font-medium mb-2">Bölüm Kapağı (İsteğe Bağlı)</label>
                <div className="relative">
                  <input
                    type="file"
                    accept="image/*"
                    onChange={(e) => {
                      const file = e.target.files?.[0]
                      if (file) {
                        const reader = new FileReader()
                        reader.onload = (e) => {
                          setNewChapter({...newChapter, image: e.target?.result as string})
                        }
                        reader.readAsDataURL(file)
                      }
                    }}
                    className="hidden"
                    id="chapter-image"
                  />
                  <label
                    htmlFor="chapter-image"
                    className="w-full bg-gray-700 text-white px-4 py-2 rounded-lg border-2 border-dashed border-gray-600 hover:border-purple-500 cursor-pointer flex items-center justify-center gap-2 transition-colors min-h-[100px]"
                  >
                    {newChapter.image ? (
                      <img src={newChapter.image} alt="Bölüm kapağı" className="max-h-20 rounded" />
                    ) : (
                      <>
                        <Upload className="w-5 h-5" />
                        <span>Bölüm kapağı seçin</span>
                      </>
                    )}
                  </label>
                </div>
              </div>
            </div>

            <div className="flex justify-end gap-4 p-6 border-t border-gray-700">
              <button
                onClick={() => setShowAddModal(false)}
                className="px-6 py-2 text-gray-400 hover:text-white transition-colors"
              >
                İptal
              </button>
              <button
                onClick={handleSaveChapter}
                className="bg-purple-600 hover:bg-purple-700 text-white font-bold py-2 px-6 rounded-lg flex items-center gap-2 transition-colors"
              >
                <Save className="w-5 h-5" />
                {editingChapter ? 'Güncelle' : 'Kaydet'}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}
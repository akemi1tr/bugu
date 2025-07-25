'use client';

import { useState, useEffect } from 'react';
import { Search, Plus, Edit, Trash2, Upload, X, Filter, Grid, List, Star, Eye, Heart } from 'lucide-react';
import { useRouter } from 'next/navigation';

interface Series {
  id: number;
  title: string;
  author: string;
  genre: string;
  status: string;
  rating: number;
  country: string;
  coverImage: string;
  bannerImage: string;
  tags: string[];
  description: string;
  slug: string;
  views?: number;
  likes?: number;
  chapters?: number;
}

export default function SeriesManagement() {
  const router = useRouter();
  const [series, setSeries] = useState<Series[]>([]);
  const [searchTerm, setSearchTerm] = useState('');
  const [showAddModal, setShowAddModal] = useState(false);
  const [showSliderModal, setShowSliderModal] = useState(false);
  const [availableTags, setAvailableTags] = useState<string[]>([]);
  const [viewMode, setViewMode] = useState<'grid' | 'list'>('grid');
  const [filterStatus, setFilterStatus] = useState<string>('all');
  const [sortBy, setSortBy] = useState<string>('newest');
  
  const [newSeries, setNewSeries] = useState({
    title: '',
    author: '',
    genre: '',
    status: 'Devam Ediyor',
    rating: 0,
    country: 'Türkiye',
    coverImage: '',
    bannerImage: '',
    tags: [] as string[],
    description: ''
  });


  useEffect(() => {
    const mockSeries: Series[] = [
      {
        id: 1,
        title: "Tanrının Elçisi",
        author: "Yazar Adı",
        genre: "Aksiyon",
        status: "Devam Ediyor",
        rating: 4.8,
        country: "Türkiye",
        coverImage: "/api/placeholder/300/400",
        bannerImage: "/api/placeholder/800/300",
        tags: ["Aksiyon", "Fantastik", "Macera"],
        description: "Epik bir macera hikayesi...",
        slug: "tanrinin-elcisi",
        views: 125000,
        likes: 8500,
        chapters: 45
      },
      {
        id: 2,
        title: "Karanlık Prens",
        author: "Başka Yazar",
        genre: "Drama",
        status: "Tamamlandı",
        rating: 4.5,
        country: "Kore",
        coverImage: "/api/placeholder/300/400",
        bannerImage: "/api/placeholder/800/300",
        tags: ["Drama", "Romantik", "Okul"],
        description: "Romantik drama hikayesi...",
        slug: "karanlik-prens",
        views: 89000,
        likes: 6200,
        chapters: 78
      },
      {
        id: 3,
        title: "Sihirli Dünya",
        author: "Üçüncü Yazar",
        genre: "Fantastik",
        status: "Devam Ediyor",
        rating: 4.2,
        country: "Japonya",
        coverImage: "/api/placeholder/300/400",
        bannerImage: "/api/placeholder/800/300",
        tags: ["Fantastik", "Büyü", "Macera"],
        description: "Büyülü bir dünyada geçen hikaye...",
        slug: "sihirli-dunya",
        views: 67000,
        likes: 4800,
        chapters: 23
      }
    ];
    setSeries(mockSeries);

   
    const allTags = mockSeries.flatMap(s => s.tags);
    const uniqueTags = Array.from(new Set(allTags));
    setAvailableTags(uniqueTags);
  }, []);

  
  const getFilteredAndSortedSeries = () => {
    let filtered = series.filter(s => {
      const matchesSearch = s.title.toLowerCase().includes(searchTerm.toLowerCase()) ||
        s.author.toLowerCase().includes(searchTerm.toLowerCase()) ||
        s.tags.some(tag => tag.toLowerCase().includes(searchTerm.toLowerCase()));
      
      const matchesStatus = filterStatus === 'all' || s.status === filterStatus;
      
      return matchesSearch && matchesStatus;
    });

    
    filtered.sort((a, b) => {
      switch (sortBy) {
        case 'newest':
          return b.id - a.id;
        case 'oldest':
          return a.id - b.id;
        case 'rating':
          return b.rating - a.rating;
        case 'views':
          return (b.views || 0) - (a.views || 0);
        case 'alphabetical':
          return a.title.localeCompare(b.title);
        default:
          return 0;
      }
    });

    return filtered;
  };

  const filteredSeries = getFilteredAndSortedSeries();

  const handleSeriesClick = (seriesItem: Series) => {
   
    router.push(`/admin-panel/seriler/${seriesItem.id}`);
  };

  const handleFileUpload = (file: File, field: 'coverImage' | 'bannerImage') => {
    const reader = new FileReader();
    reader.onload = (e) => {
      const result = e.target?.result as string;
      setNewSeries(prev => ({ ...prev, [field]: result }));
    };
    reader.readAsDataURL(file);
  };

  const handleAddSeries = () => {
    const newSeriesItem: Series = {
      id: Date.now(),
      ...newSeries,
      slug: newSeries.title.toLowerCase().replace(/\s+/g, '-').replace(/[^a-z0-9-]/g, ''),
      views: 0,
      likes: 0,
      chapters: 0
    };
    setSeries(prev => [...prev, newSeriesItem]);
    setNewSeries({
      title: '',
      author: '',
      genre: '',
      status: 'Devam Ediyor',
      rating: 0,
      country: 'Türkiye',
      coverImage: '',
      bannerImage: '',
      tags: [],
      description: ''
    });
    setShowAddModal(false);
  };

  const handleDeleteSeries = (id: number, e: React.MouseEvent) => {
    e.stopPropagation();
    if (confirm('Bu seriyi silmek istediğinizden emin misiniz?')) {
      setSeries(prev => prev.filter(s => s.id !== id));
    }
  };

  const addTag = (tag: string) => {
    if (tag && !newSeries.tags.includes(tag)) {
      setNewSeries(prev => ({ ...prev, tags: [...prev.tags, tag] }));
    }
  };

  const removeTag = (tagToRemove: string) => {
    setNewSeries(prev => ({ ...prev, tags: prev.tags.filter(tag => tag !== tagToRemove) }));
  };

  const handleAddToSlider = () => {
   
    setShowSliderModal(false);
    
   
    const popup = document.createElement('div');
    popup.className = 'fixed top-4 right-4 bg-green-500 text-white px-6 py-3 rounded-xl shadow-lg z-[70] flex items-center gap-2';
    popup.innerHTML = `
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7"></path>
      </svg>
      Slider'a eklendi!
    `;
    document.body.appendChild(popup);
    
    
    setTimeout(() => {
      if (popup.parentNode) {
        popup.parentNode.removeChild(popup);
      }
    }, 3000);
  };

  return (
    <div className="space-y-6">
     
      <div className="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4">
        <div>
          <h1 className="text-3xl font-bold text-[var(--text-primary)] mb-2">Seri Yönetimi</h1>
          <p className="text-[var(--text-secondary)]">Tüm serileri buradan yönetebilirsiniz</p>
        </div>
        <button
          onClick={() => setShowAddModal(true)}
          className="bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] hover:from-[var(--accent-hover)] hover:to-[var(--accent)] px-6 py-3 rounded-xl flex items-center gap-2 font-medium transition-all duration-300 shadow-lg hover:shadow-[var(--accent)]/25 text-white"
        >
          <Plus size={20} />
          Yeni Seri Ekle
        </button>
      </div>

      
      <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
        <div className="flex flex-col lg:flex-row gap-4">
          
          <div className="relative flex-1">
            <Search className="absolute left-4 top-1/2 transform -translate-y-1/2 text-[var(--text-passive)]" size={20} />
            <input
              type="text"
              placeholder="Seri, yazar veya etiket ara..."
              value={searchTerm}
              onChange={(e) => setSearchTerm(e.target.value)}
              className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl pl-12 pr-4 py-3 focus:outline-none focus:border-[var(--accent)] focus:bg-[var(--bg-quaternary)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
            />
          </div>

          {/* Filtreler */}
          <div className="flex gap-3">
            <select
              value={filterStatus}
              onChange={(e) => setFilterStatus(e.target.value)}
              className="bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] min-w-[140px] text-[var(--text-primary)]"
            >
              <option value="all">Tüm Durumlar</option>
              <option value="Devam Ediyor">Devam Ediyor</option>
              <option value="Tamamlandı">Tamamlandı</option>
              <option value="Durduruldu">Durduruldu</option>
            </select>

            <select
              value={sortBy}
              onChange={(e) => setSortBy(e.target.value)}
              className="bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] min-w-[140px] text-[var(--text-primary)]"
            >
              <option value="newest">En Yeni</option>
              <option value="oldest">En Eski</option>
              <option value="rating">En Yüksek Puan</option>
              <option value="views">En Çok İzlenen</option>
              <option value="alphabetical">Alfabetik</option>
            </select>

          
         <div className="flex bg-[var(--bg-tertiary)] rounded-xl border border-[var(--border-primary)] p-1">
              <button
                onClick={() => setViewMode('grid')}
                className={`p-2 rounded-lg transition-all duration-200 ${
                  viewMode === 'grid'
                    ? 'bg-[var(--accent)] text-white'
                    : 'text-[var(--text-passive)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-quaternary)]'
                }`}
              >
                <Grid size={18} />
              </button>
              <button
                onClick={() => setViewMode('list')}
                className={`p-2 rounded-lg transition-all duration-200 ${
                  viewMode === 'list'
                    ? 'bg-[var(--accent)] text-white'
                    : 'text-[var(--text-passive)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-quaternary)]'
                }`}
              >
                <List size={18} />
              </button>
            </div>
          </div>
        </div>

        {/* Sonuç sayısı */}
        <div className="mt-4 text-sm text-[var(--text-secondary)]">
          {filteredSeries.length} seri bulundu
        </div>
      </div>

      {/* Seriler Grid/List */}
      {viewMode === 'grid' ? (
        <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-6">
          {filteredSeries.map((seriesItem) => (
            <div
              key={seriesItem.id}
              onClick={() => handleSeriesClick(seriesItem)}
              className="bg-[var(--bg-secondary)] rounded-xl overflow-hidden cursor-pointer transition-all duration-300 hover:scale-105 hover:shadow-xl hover:shadow-[var(--accent)]/10 group relative border border-[var(--border-primary)] hover:border-[var(--accent)]/30"
            >
              <div className="aspect-[3/4] relative">
                <img
                  src={seriesItem.coverImage}
                  alt={seriesItem.title}
                  className="w-full h-full object-cover"
                />
                
                {/* Overlay */}
                <div className="absolute inset-0 bg-gradient-to-t from-black/80 via-transparent to-transparent opacity-0 group-hover:opacity-100 transition-all duration-300">
                  <div className="absolute bottom-0 left-0 right-0 p-3">
                    <h3 className="font-semibold text-sm mb-1 text-white">{seriesItem.title}</h3>
                    <p className="text-xs text-gray-300">{seriesItem.author}</p>
                    <div className="flex items-center gap-2 mt-2">
                      <span className={`text-xs px-2 py-1 rounded-full ${
                        seriesItem.status === 'Devam Ediyor' ? 'bg-green-500/20 text-green-400' :
                        seriesItem.status === 'Tamamlandı' ? 'bg-blue-500/20 text-blue-400' :
                        'bg-red-500/20 text-red-400'
                      }`}>
                        {seriesItem.status}
                      </span>
                    </div>
                  </div>
                </div>

                {/* Rating Badge */}
                <div className="absolute top-2 left-2 bg-black/70 backdrop-blur-sm rounded-lg px-2 py-1 flex items-center gap-1">
                  <Star className="w-3 h-3 text-yellow-400 fill-current" />
                  <span className="text-xs text-white font-medium">{seriesItem.rating}</span>
                </div>
                
              </div>

              {/* Alt bilgiler */}
              <div className="p-3">
                <div className="flex items-center justify-between text-xs text-[var(--text-secondary)]">
                  <div className="flex items-center gap-3">
                    <div className="flex items-center gap-1">
                      <Eye size={12} />
                      <span>{seriesItem.views?.toLocaleString() || '0'}</span>
                    </div>
                    <div className="flex items-center gap-1">
                      <Heart size={12} />
                      <span>{seriesItem.likes?.toLocaleString() || '0'}</span>
                    </div>
                  </div>
                  <span>{seriesItem.chapters || 0} bölüm</span>
                </div>
              </div>
            </div>
          ))}
        </div>
      ) : (
        
        <div className="space-y-3">
          {filteredSeries.map((seriesItem) => (
            <div
              key={seriesItem.id}
              onClick={() => handleSeriesClick(seriesItem)}
              className="bg-[var(--bg-secondary)] rounded-xl p-4 cursor-pointer transition-all duration-300 hover:bg-[var(--bg-tertiary)] group border border-[var(--border-primary)] hover:border-[var(--accent)]/30"
            >
              <div className="flex items-center gap-4">
                <img
                  src={seriesItem.coverImage}
                  alt={seriesItem.title}
                  className="w-16 h-20 object-cover rounded-lg"
                />
                
                <div className="flex-1 min-w-0">
                  <div className="flex items-start justify-between">
                    <div>
                      <h3 className="font-semibold text-[var(--text-primary)] mb-1">{seriesItem.title}</h3>
                      <p className="text-sm text-[var(--text-secondary)] mb-2">{seriesItem.author}</p>
                      <div className="flex items-center gap-4 text-xs text-[var(--text-passive)]">
                        <span>{seriesItem.genre}</span>
                        <span>{seriesItem.country}</span>
                        <span>{seriesItem.chapters || 0} bölüm</span>
                      </div>
                    </div>
                    
                    <div className="flex items-center gap-4">
                      <div className="text-right">
                        <div className="flex items-center gap-1 mb-1">
                          <Star className="w-4 h-4 text-yellow-400 fill-current" />
                          <span className="text-sm font-medium text-[var(--text-primary)]">{seriesItem.rating}</span>
                        </div>
                        <div className="flex items-center gap-3 text-xs text-[var(--text-secondary)]">
                          <div className="flex items-center gap-1">
                            <Eye size={12} />
                            <span>{seriesItem.views?.toLocaleString() || '0'}</span>
                          </div>
                          <div className="flex items-center gap-1">
                            <Heart size={12} />
                            <span>{seriesItem.likes?.toLocaleString() || '0'}</span>
                          </div>
                        </div>
                      </div>
                      
                      <span className={`px-3 py-1 rounded-full text-xs font-medium ${
                        seriesItem.status === 'Devam Ediyor' ? 'bg-green-500/20 text-green-400' :
                        seriesItem.status === 'Tamamlandı' ? 'bg-blue-500/20 text-blue-400' :
                        'bg-red-500/20 text-red-400'
                      }`}>
                        {seriesItem.status}
                      </span>
                      
                    </div>
                  </div>
                </div>
              </div>
            </div>
          ))}
        </div>
      )}

      {/* Boş durum */}
      {filteredSeries.length === 0 && (
        <div className="text-center py-12">
          <div className="w-24 h-24 bg-[var(--bg-tertiary)] rounded-full flex items-center justify-center mx-auto mb-4">
            <Search className="w-12 h-12 text-[var(--text-passive)]" />
          </div>
          <h3 className="text-xl font-semibold text-[var(--text-secondary)] mb-2">Seri bulunamadı</h3>
          <p className="text-[var(--text-passive)] mb-4">Arama kriterlerinize uygun seri bulunmuyor.</p>
          <button
            onClick={() => {
              setSearchTerm('');
              setFilterStatus('all');
            }}
            className="bg-[var(--accent)] hover:bg-[var(--accent-hover)] px-4 py-2 rounded-lg transition-colors text-white"
          >
            Filtreleri Temizle
          </button>
        </div>
      )}

      {showAddModal && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-[60] p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-4xl max-h-[90vh] overflow-hidden shadow-2xl border border-[var(--border-primary)]">
            {/* Modal Header */}
            <div className="flex justify-between items-center p-6 border-b border-[var(--border-primary)] bg-gradient-to-r from-[var(--accent)]/10 to-[var(--accent)]/5">
              <div>
                <h2 className="text-2xl font-bold text-[var(--text-primary)]">Yeni Seri Ekle</h2>
                <p className="text-[var(--text-secondary)] text-sm mt-1">Yeni bir seri oluşturun ve detaylarını girin</p>
              </div>
              <button
                onClick={() => setShowAddModal(false)}
                className="text-[var(--text-passive)] hover:text-[var(--text-primary)] p-2 hover:bg-[var(--bg-tertiary)] rounded-xl transition-all duration-200"
              >
                <X size={24} />
              </button>
            </div>

     
            <div className="p-6 overflow-y-auto max-h-[calc(90vh-200px)]">
              <div className="space-y-6">
               
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-6 border border-[var(--border-primary)]">
                  <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
                    <div className="w-2 h-2 bg-blue-500 rounded-full"></div>
                    Temel Bilgiler
                  </h3>
                  
                  <div className="space-y-4">
                    <div>
                      <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Seri Başlığı *</label>
                      <input
                        type="text"
                        value={newSeries.title}
                        onChange={(e) => setNewSeries(prev => ({ ...prev, title: e.target.value }))}
                        className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
                        placeholder="Seri başlığını girin..."
                      />
                    </div>

                    <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                      <div>
                        <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Yazar *</label>
                        <input
                          type="text"
                          value={newSeries.author}
                          onChange={(e) => setNewSeries(prev => ({ ...prev, author: e.target.value }))}
                          className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
                          placeholder="Yazar adını girin..."
                        />
                      </div>
                      <div>
                        <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Tür *</label>
                        <select
                          value={newSeries.genre}
                          onChange={(e) => setNewSeries(prev => ({ ...prev, genre: e.target.value }))}
                          className="w-full border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300"
                          style={{
                            backgroundColor: 'var(--bg-quaternary) !important',
                            color: 'var(--text-primary) !important',
                            appearance: 'none',
                            backgroundImage: `url("data:image/svg+xml,%3csvg xmlns='http://www.w3.org/2000/svg' fill='none' viewBox='0 0 20 20'%3e%3cpath stroke='%236b7280' stroke-linecap='round' stroke-linejoin='round' stroke-width='1.5' d='m6 8 4 4 4-4'/%3e%3c/svg%3e")`,
                            backgroundPosition: 'right 0.5rem center',
                            backgroundRepeat: 'no-repeat',
                            backgroundSize: '1.5em 1.5em',
                            paddingRight: '2.5rem'
                          }}
                        >
                          <option value="">Tür seçin...</option>
                          <option value="Manga">Manga</option>
                          <option value="Manhwa">Manhwa</option>
                          <option value="Manhua">Manhua</option>
                          <option value="Webtoon">Webtoon</option>
                          <option value="Comic">Comic</option>
                          <option value="Light Novel">Light Novel</option>
                          <option value="Web Novel">Web Novel</option>
                          <option value="Novel">Novel</option>
                          <option value="Doujinshi">Doujinshi</option>
                          <option value="One Shot">One Shot</option>
                        </select>
                      </div>
                    </div>

                    <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                      <div>
                        <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Durum</label>
                        <select
                          value={newSeries.status}
                          onChange={(e) => setNewSeries(prev => ({ ...prev, status: e.target.value }))}
                          className="w-full border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300"
                          style={{
                            backgroundColor: 'var(--bg-quaternary) !important',
                            color: 'var(--text-primary) !important',
                            appearance: 'none',
                            backgroundImage: `url("data:image/svg+xml,%3csvg xmlns='http://www.w3.org/2000/svg' fill='none' viewBox='0 0 20 20'%3e%3cpath stroke='%236b7280' stroke-linecap='round' stroke-linejoin='round' stroke-width='1.5' d='m6 8 4 4 4-4'/%3e%3c/svg%3e")`,
                            backgroundPosition: 'right 0.5rem center',
                            backgroundRepeat: 'no-repeat',
                            backgroundSize: '1.5em 1.5em',
                            paddingRight: '2.5rem'
                          }}
                        >
                          <option value="Devam Ediyor">Devam Ediyor</option>
                          <option value="Tamamlandı">Tamamlandı</option>
                          <option value="Durduruldu">Durduruldu</option>
                        </select>
                      </div>
                      <div>
                        <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Puan (0-5)</label>
                        <input
                          type="number"
                          min="0"
                          max="5"
                          step="0.1"
                          value={newSeries.rating}
                          onChange={(e) => setNewSeries(prev => ({ ...prev, rating: parseFloat(e.target.value) }))}
                          className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
                        />
                      </div>
                      <div>
                        <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Ülke</label>
                        <select
                          value={newSeries.country}
                          onChange={(e) => setNewSeries(prev => ({ ...prev, country: e.target.value }))}
                          className="w-full border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300"
                          style={{
                            backgroundColor: 'var(--bg-quaternary) !important',
                            color: 'var(--text-primary) !important',
                            appearance: 'none',
                            backgroundImage: `url("data:image/svg+xml,%3csvg xmlns='http://www.w3.org/2000/svg' fill='none' viewBox='0 0 20 20'%3e%3cpath stroke='%236b7280' stroke-linecap='round' stroke-linejoin='round' stroke-width='1.5' d='m6 8 4 4 4-4'/%3e%3c/svg%3e")`,
                            backgroundPosition: 'right 0.5rem center',
                            backgroundRepeat: 'no-repeat',
                            backgroundSize: '1.5em 1.5em',
                            paddingRight: '2.5rem'
                          }}
                        >
                          <option value="Türkiye">Türkiye</option>
                          <option value="Kore">Kore</option>
                          <option value="Japonya">Japonya</option>
                          <option value="Çin">Çin</option>
                          <option value="ABD">ABD</option>
                        </select>
                      </div>
                    </div>
                  </div>
                </div>

                {/* Etiketler */}
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-6 border border-[var(--border-primary)]">
                  <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
                    <div className="w-2 h-2 bg-purple-500 rounded-full"></div>
                    Etiketler
                  </h3>
                  
                  <div className="space-y-4">
                    <div className="flex flex-wrap gap-2">
                      {newSeries.tags.map((tag, index) => (
                        <span
                          key={index}
                          className="bg-gradient-to-r from-purple-600 to-purple-700 text-white px-3 py-2 rounded-xl text-sm flex items-center gap-2 shadow-lg"
                        >
                          {tag}
                          <button
                            onClick={() => removeTag(tag)}
                            className="hover:bg-purple-800 rounded-full p-1 transition-colors"
                          >
                            <X size={12} />
                          </button>
                        </span>
                      ))}
                    </div>
                    
                    <div className="flex gap-3">
                      <select
                        onChange={(e) => {
                          if (e.target.value) {
                            addTag(e.target.value);
                            e.target.value = '';
                          }
                        }}
                        className="w-full border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-purple-500/50 transition-all duration-300"
                        style={{
                          backgroundColor: 'var(--bg-quaternary) !important',
                          color: 'var(--text-primary) !important',
                          appearance: 'none',
                          backgroundImage: `url("data:image/svg+xml,%3csvg xmlns='http://www.w3.org/2000/svg' fill='none' viewBox='0 0 20 20'%3e%3cpath stroke='%236b7280' stroke-linecap='round' stroke-linejoin='round' stroke-width='1.5' d='m6 8 4 4 4-4'/%3e%3c/svg%3e")`,
                          backgroundPosition: 'right 0.5rem center',
                          backgroundRepeat: 'no-repeat',
                          backgroundSize: '1.5em 1.5em',
                          paddingRight: '2.5rem'
                        }}
                      >
                        <option value="">Mevcut etiketlerden seçin...</option>
                        {availableTags.filter(tag => !newSeries.tags.includes(tag)).map((tag, index) => (
                          <option key={index} value={tag}>{tag}</option>
                        ))}
                      </select>
                    </div>
                  </div>
                </div>

                {/* Görsel Yükleme */}
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-6 border border-[var(--border-primary)]">
                  <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
                    <div className="w-2 h-2 bg-green-500 rounded-full"></div>
                    Seri Görselleri
                  </h3>
                  
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
                    {/* Kapak Resmi */}
                    <div>
                      <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Seri Kapağı *</label>
                      <div className="border-2 border-dashed border-[var(--border-primary)] rounded-xl p-4 text-center hover:border-green-500/50 transition-colors">
                        <input
                          type="file"
                          accept="image/*"
                          onChange={(e) => e.target.files?.[0] && handleFileUpload(e.target.files[0], 'coverImage')}
                          className="hidden"
                          id="cover-image-upload"
                        />
                        <label htmlFor="cover-image-upload" className="cursor-pointer">
                          {newSeries.coverImage ? (
                            <img
                              src={newSeries.coverImage}
                              alt="Kapak önizleme"
                              className="w-24 h-32 object-cover rounded-lg mx-auto mb-3"
                            />
                          ) : (
                            <div className="w-24 h-32 bg-[var(--bg-quaternary)] rounded-lg mx-auto mb-3 flex items-center justify-center">
                              <Upload className="w-8 h-8 text-[var(--text-passive)]" />
                            </div>
                          )}
                          <p className="text-[var(--text-primary)] font-medium mb-1">
                            {newSeries.coverImage ? 'Kapak seçildi' : 'Kapak resmi seçin'}
                          </p>
                          <p className="text-xs text-[var(--text-secondary)]">
                            Önerilen boyut: 300x400px
                          </p>
                        </label>
                      </div>
                    </div>

                    {/* Banner Resmi */}
                    <div>
                      <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Seri Bannerı</label>
                      <div className="border-2 border-dashed border-[var(--border-primary)] rounded-xl p-4 text-center hover:border-green-500/50 transition-colors">
                        <input
                          type="file"
                          accept="image/*"
                          onChange={(e) => e.target.files?.[0] && handleFileUpload(e.target.files[0], 'bannerImage')}
                          className="hidden"
                          id="banner-image-upload"
                        />
                        <label htmlFor="banner-image-upload" className="cursor-pointer">
                          {newSeries.bannerImage ? (
                            <img
                              src={newSeries.bannerImage}
                              alt="Banner önizleme"
                              className="w-full h-20 object-cover rounded-lg mx-auto mb-3"
                            />
                          ) : (
                            <div className="w-full h-20 bg-[var(--bg-quaternary)] rounded-lg mx-auto mb-3 flex items-center justify-center">
                              <Upload className="w-8 h-8 text-[var(--text-passive)]" />
                            </div>
                          )}
                          <p className="text-[var(--text-primary)] font-medium mb-1">
                            {newSeries.bannerImage ? 'Banner seçildi' : 'Banner resmi seçin'}
                          </p>
                          <p className="text-xs text-[var(--text-secondary)]">
                            Önerilen boyut: 800x300px
                          </p>
                        </label>
                      </div>
                    </div>
                  </div>
                </div>

                {/* Açıklama */}
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-6 border border-[var(--border-primary)]">
                  <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
                    <div className="w-2 h-2 bg-orange-500 rounded-full"></div>
                    Açıklama
                  </h3>
                  
                  <textarea
                    value={newSeries.description}
                    onChange={(e) => setNewSeries(prev => ({ ...prev, description: e.target.value }))}
                    rows={4}
                    className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-orange-500/50 transition-all duration-300 resize-none text-[var(--text-primary)] placeholder-[var(--text-passive)]"
                    placeholder="Seri hakkında detaylı açıklama yazın..."
                  />
                  <div className="text-xs text-[var(--text-passive)] mt-2">
                    {newSeries.description.length}/500 karakter
                  </div>
                </div>
              </div>
            </div>

            {/* Modal Footer - Sticky */}
            <div className="sticky bottom-0 flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-secondary)] z-10">
              <button
                onClick={() => setShowAddModal(false)}
                className="px-6 py-3 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] rounded-xl transition-all duration-200 font-medium border border-[var(--border-primary)]"
              >
                İptal
              </button>
              <button
                onClick={handleAddSeries}
                disabled={!newSeries.title || !newSeries.author || !newSeries.coverImage}
                className="bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] hover:from-[var(--accent-hover)] hover:to-[var(--accent)] disabled:from-gray-600 disabled:to-gray-700 disabled:cursor-not-allowed px-6 py-3 rounded-xl font-medium transition-all duration-300 shadow-lg hover:shadow-[var(--accent)]/25 text-white"
              >
                Seri Ekle
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

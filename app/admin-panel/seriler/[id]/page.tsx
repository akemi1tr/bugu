'use client';

import { useState, useEffect } from 'react';
import { useParams, useRouter } from 'next/navigation';
import {
  ArrowLeft,
  Upload,
  Download,
  Plus,
  Edit,
  Trash2,
  X,
  FileArchive,
  Calendar,
  Image as ImageIcon,
  ChevronDown,
  Star,
  Eye,
  Heart,
  BookOpen,
  Settings,
  Save,
  Users
} from 'lucide-react';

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
  lastUpdate: string;
  totalChapters: number;
  price: string;
}

interface Chapter {
  id: number;
  seriesId: number;
  chapterNumber: number;
  title: string;
  publishDate: string;
  coverImage?: string;
  zipFile?: string;
  pages: string[];
  isNew?: boolean;
}

export default function SeriesDetailPage() {
  const params = useParams();
  const router = useRouter();
  const seriesId = parseInt(params.id as string);

  const [series, setSeries] = useState<Series | null>(null);
  const [chapters, setChapters] = useState<Chapter[]>([]);
  const [showChapterModal, setShowChapterModal] = useState(false);
  const [editingChapter, setEditingChapter] = useState<Chapter | null>(null);
  const [chapterSortOrder, setChapterSortOrder] = useState<'newest' | 'oldest'>('newest');
  const [loading, setLoading] = useState(true);
  const [showEditSeriesModal, setShowEditSeriesModal] = useState(false);
  const [showDeleteModal, setShowDeleteModal] = useState(false);
  const [chapterToDelete, setChapterToDelete] = useState<Chapter | null>(null);
  const [showDeleteSeriesModal, setShowDeleteSeriesModal] = useState(false);
  const [showSliderModal, setShowSliderModal] = useState(false);

  const [newChapter, setNewChapter] = useState({
    chapterNumber: 1,
    title: '',
    publishDate: new Date().toISOString().split('T')[0],
    coverImage: '',
    zipFile: null as File | null,
    pages: [] as string[]
  });

  const [editingSeries, setEditingSeries] = useState({
    title: '',
    author: '',
    genre: '',
    status: '',
    rating: 0,
    country: '',
    tags: [] as string[],
    description: ''
  });


  useEffect(() => {
    
    setTimeout(() => {
      const mockSeries: Series = {
        id: seriesId,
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
        lastUpdate: "20 Şubat 2024",
        totalChapters: 45,
        price: "31.99 ₺"
      };
      setSeries(mockSeries);

     
      const mockChapters: Chapter[] = Array.from({ length: 45 }, (_, i) => ({
        id: i + 1,
        seriesId: seriesId,
        chapterNumber: i + 1,
        title: `Bölüm ${i + 1}`,
        publishDate: new Date(Date.now() - i * 24 * 60 * 60 * 1000).toISOString().split('T')[0],
        coverImage: i % 3 === 0 ? "/api/placeholder/100/120" : undefined,
        pages: Array.from({ length: 20 }, (_, j) => `/api/placeholder/800/1200?page=${j + 1}`),
        isNew: i < 2
      }));
      setChapters(mockChapters);
      setNewChapter(prev => ({ ...prev, chapterNumber: mockChapters.length + 1 }));
      setLoading(false);
    }, 500);
  }, [seriesId]);

  const handleZipUpload = async (file: File) => {
    if (!file.name.toLowerCase().endsWith('.zip')) {
      alert('Lütfen sadece ZIP dosyası yükleyin!');
      return;
    }

   
    const pages: string[] = [];
    
   
    const pageCount = Math.floor(Math.random() * 30) + 15; 
    for (let i = 1; i <= pageCount; i++) {
      pages.push(`/api/placeholder/800/1200?chapter=${newChapter.chapterNumber}&page=${i}`);
    }
    
    setNewChapter(prev => ({ 
      ...prev, 
      zipFile: file,
      pages: pages
    }));

    
    alert(`ZIP dosyası başarıyla yüklendi! ${pageCount} sayfa işlendi.`);
  };

  const handleCoverUpload = (file: File) => {
    const reader = new FileReader();
    reader.onload = (e) => {
      const result = e.target?.result as string;
      setNewChapter(prev => ({ ...prev, coverImage: result }));
    };
    reader.readAsDataURL(file);
  };

  const handleAddChapter = () => {
    if (!newChapter.zipFile) {
      alert('Lütfen bölüm ZIP dosyasını yükleyin!');
      return;
    }

    const chapter: Chapter = {
      id: Date.now(),
      seriesId: seriesId,
      chapterNumber: newChapter.chapterNumber,
      title: newChapter.title || `Bölüm ${newChapter.chapterNumber}`,
      publishDate: newChapter.publishDate,
      coverImage: newChapter.coverImage,
      pages: newChapter.pages,
      isNew: true
    };

    setChapters(prev => [...prev, chapter]);
    setNewChapter({
      chapterNumber: newChapter.chapterNumber + 1,
      title: '',
      publishDate: new Date().toISOString().split('T')[0],
      coverImage: '',
      zipFile: null,
      pages: []
    });
    setShowChapterModal(false);
  };

  const handleEditChapter = () => {
    if (editingChapter) {
      setChapters(prev => prev.map(c => 
        c.id === editingChapter.id 
          ? { 
              ...c, 
              title: newChapter.title || `Bölüm ${newChapter.chapterNumber}`,
              publishDate: newChapter.publishDate,
              coverImage: newChapter.coverImage || c.coverImage,
              pages: newChapter.pages.length > 0 ? newChapter.pages : c.pages
            }
          : c
      ));
      setEditingChapter(null);
      setShowChapterModal(false);
    }
  };

  const handleDeleteChapter = (chapter: Chapter) => {
    setChapterToDelete(chapter);
    setShowDeleteModal(true);
  };

  const confirmDeleteChapter = () => {
    if (chapterToDelete) {
      setChapters(prev => prev.filter(c => c.id !== chapterToDelete.id));
      setShowDeleteModal(false);
      setChapterToDelete(null);
    }
  };

  const cancelDeleteChapter = () => {
    setShowDeleteModal(false);
    setChapterToDelete(null);
  };

  const handleDeleteSeries = () => {
    setShowDeleteSeriesModal(true);
  };

  const confirmDeleteSeries = () => {
    
    alert('Seri başarıyla silindi!');
    router.push('/admin-panel/seriler');
  };

  const cancelDeleteSeries = () => {
    setShowDeleteSeriesModal(false);
  };

  const openChapterModal = (chapter?: Chapter) => {
    if (chapter) {
      setEditingChapter(chapter);
      setNewChapter({
        chapterNumber: chapter.chapterNumber,
        title: chapter.title,
        publishDate: chapter.publishDate,
        coverImage: chapter.coverImage || '',
        zipFile: null,
        pages: chapter.pages
      });
    } else {
      setEditingChapter(null);
      setNewChapter({
        chapterNumber: chapters.length + 1,
        title: '',
        publishDate: new Date().toISOString().split('T')[0],
        coverImage: '',
        zipFile: null,
        pages: []
      });
    }
    setShowChapterModal(true);
  };

  const handleEditSeries = () => {
    if (series) {
      setEditingSeries({
        title: series.title,
        author: series.author,
        genre: series.genre,
        status: series.status,
        rating: series.rating,
        country: series.country,
        tags: series.tags,
        description: series.description
      });
      setShowEditSeriesModal(true);
    }
  };

  const handleSaveSeriesEdit = () => {
    if (series) {
      setSeries({
        ...series,
        title: editingSeries.title,
        author: editingSeries.author,
        genre: editingSeries.genre,
        status: editingSeries.status,
        rating: editingSeries.rating,
        country: editingSeries.country,
        tags: editingSeries.tags,
        description: editingSeries.description
      });
      setShowEditSeriesModal(false);
    }
  };

  const addTag = (tag: string) => {
    if (tag && !editingSeries.tags.includes(tag)) {
      setEditingSeries(prev => ({ ...prev, tags: [...prev.tags, tag] }));
    }
  };

  const removeTag = (tagToRemove: string) => {
    setEditingSeries(prev => ({ ...prev, tags: prev.tags.filter(tag => tag !== tagToRemove) }));
  };

  const handleAddToSlider = () => {
    setShowSliderModal(false);
    
    const popup = document.createElement('div');
    popup.className = 'fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-gradient-to-r from-green-500 to-emerald-600 text-white px-10 py-6 rounded-2xl shadow-2xl z-[100] flex items-center gap-4 backdrop-blur-sm border border-green-400/30';
    popup.style.animation = 'fadeInScale 0.3s ease-out';
    popup.innerHTML = `
      <div class="w-10 h-10 bg-white/20 rounded-full flex items-center justify-center">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M5 13l4 4L19 7"></path>
        </svg>
      </div>
      <span class="text-xl font-semibold">Slider'a eklendi!</span>
    `;
    
    const style = document.createElement('style');
    style.textContent = `
      @keyframes fadeInScale {
        0% { opacity: 0; transform: translate(-50%, -50%) scale(0.8); }
        100% { opacity: 1; transform: translate(-50%, -50%) scale(1); }
      }
    `;
    document.head.appendChild(style);
    document.body.appendChild(popup);
    
    setTimeout(() => {
      if (popup.parentNode) {
        popup.parentNode.removeChild(popup);
      }
      if (style.parentNode) {
        style.parentNode.removeChild(style);
      }
    }, 2000);
  };

  const sortedChapters = [...chapters].sort((a, b) => {
    if (chapterSortOrder === 'newest') {
      return b.chapterNumber - a.chapterNumber;
    }
    return a.chapterNumber - b.chapterNumber;
  });

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-[var(--accent)]"></div>
      </div>
    );
  }

  if (!series) {
    return (
      <div className="text-center py-12">
        <h3 className="text-xl font-semibold text-[var(--text-secondary)] mb-2">Seri bulunamadı</h3>
        <button
          onClick={() => router.back()}
          className="bg-[var(--accent)] hover:bg-[var(--accent-hover)] px-4 py-2 rounded-lg text-white"
        >
          Geri Dön
        </button>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-[var(--bg-primary)] text-[var(--text-primary)]">
      {/* Geliştirilmiş Header */}
      <div className="bg-[var(--bg-primary)] border-b border-[var(--border-primary)] p-6 shadow-lg">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-4">
            <button
              onClick={() => router.back()}
              className="p-3 hover:bg-[var(--bg-secondary)] rounded-xl transition-all duration-200 group"
            >
              <ArrowLeft size={20} className="group-hover:transform group-hover:-translate-x-1 transition-transform duration-200" />
            </button>
            <div>
              <h1 className="text-2xl font-bold text-[var(--text-primary)]">Seri Yönetimi</h1>
              <p className="text-[var(--text-secondary)] text-sm">{series.title}</p>
            </div>
          </div>
          
          {/* Header Actions */}
          <div className="flex items-center gap-3">
            <button
              onClick={() => setShowSliderModal(true)}
              className="bg-gradient-to-r from-purple-600 to-purple-700 hover:from-purple-700 hover:to-purple-800 px-4 py-2 rounded-xl flex items-center gap-2 transition-all duration-300 shadow-lg hover:shadow-purple-500/25 text-white"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth="2" d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" />
              </svg>
              Slider'a Ekle
            </button>
            <button
              onClick={handleEditSeries}
              className="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded-xl flex items-center gap-2 transition-all duration-300 shadow-lg hover:shadow-blue-500/25 text-white"
            >
              <Settings size={18} />
              Seri Ayarları
            </button>
            <button
              onClick={handleDeleteSeries}
              className="bg-red-600 hover:bg-red-700 px-4 py-2 rounded-xl flex items-center gap-2 transition-all duration-300 shadow-lg hover:shadow-red-500/25 text-white"
            >
              <Trash2 size={18} />
              Seriyi Sil
            </button>
          </div>
        </div>
      </div>

      <div className="flex">
        {/* Sol Panel - Seri Bilgileri - Tema sistemine uygun */}
        <div className="w-96 bg-[var(--bg-secondary)] border-r border-[var(--border-primary)]">
          <div className="p-6 space-y-6">
            {/* Seri Bannerı */}
            <div className="relative group">
              <img
                src={series.bannerImage}
                alt={`${series.title} Banner`}
                className="w-full aspect-[8/3] object-cover rounded-2xl shadow-2xl"
              />
              <div className="absolute inset-0 bg-black/40 opacity-0 group-hover:opacity-100 transition-all duration-300 rounded-2xl flex items-center justify-center">
                <input
                  type="file"
                  accept="image/*"
                  onChange={(e) => {
                    const file = e.target.files?.[0];
                    if (file) {
                      const reader = new FileReader();
                      reader.onload = (event) => {
                        const result = event.target?.result as string;
                        setSeries(prev => prev ? { ...prev, bannerImage: result } : null);
                      };
                      reader.readAsDataURL(file);
                    }
                  }}
                  className="hidden"
                  id="banner-image-upload"
                />
                <label
                  htmlFor="banner-image-upload"
                  className="bg-white/20 backdrop-blur-sm p-3 rounded-xl hover:bg-white/30 transition-colors cursor-pointer flex items-center gap-2"
                  title="Banner resmini değiştir"
                >
                  <Edit size={20} className="text-white" />
                  <span className="text-white text-sm font-medium">Banner Değiştir</span>
                </label>
              </div>
            </div>

            {/* Seri Kapağı */}
            <div className="relative group">
              <img
                src={series.coverImage}
                alt={series.title}
                className="w-full aspect-[3/4] object-cover rounded-2xl shadow-2xl"
              />
              <div className="absolute inset-0 bg-black/40 opacity-0 group-hover:opacity-100 transition-all duration-300 rounded-2xl flex items-center justify-center">
                <input
                  type="file"
                  accept="image/*"
                  onChange={(e) => {
                    const file = e.target.files?.[0];
                    if (file) {
                      const reader = new FileReader();
                      reader.onload = (event) => {
                        const result = event.target?.result as string;
                        setSeries(prev => prev ? { ...prev, coverImage: result } : null);
                      };
                      reader.readAsDataURL(file);
                    }
                  }}
                  className="hidden"
                  id="cover-image-upload"
                />
                <label
                  htmlFor="cover-image-upload"
                  className="bg-white/20 backdrop-blur-sm p-3 rounded-xl hover:bg-white/30 transition-colors cursor-pointer flex items-center gap-2"
                  title="Kapak resmini değiştir"
                >
                  <Edit size={20} className="text-white" />
                  <span className="text-white text-sm font-medium">Kapak Değiştir</span>
                </label>
              </div>
            </div>

            {/* Seri Başlığı ve Temel Bilgiler */}
            <div className="text-center">
              <h2 className="text-2xl font-bold mb-2 text-[var(--text-primary)]">{series.title}</h2>
              <p className="text-[var(--text-secondary)] mb-4">{series.author}</p>
              
              {/* Rating */}
              <div className="flex items-center justify-center gap-2 mb-4">
                <div className="flex items-center gap-1">
                  <Star className="w-5 h-5 text-yellow-400 fill-current" />
                  <span className="text-lg font-semibold text-[var(--text-primary)]">{series.rating}</span>
                </div>
                <span className="text-[var(--text-passive)]">/5</span>
              </div>

              {/* İstatistikler */}
              <div className="grid grid-cols-3 gap-4 mb-6">
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-3 text-center">
                  <BookOpen className="w-5 h-5 text-blue-400 mx-auto mb-1" />
                  <div className="text-lg font-bold text-[var(--text-primary)]">{series.totalChapters}</div>
                  <div className="text-xs text-[var(--text-secondary)]">Bölüm</div>
                </div>
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-3 text-center">
                  <Eye className="w-5 h-5 text-green-400 mx-auto mb-1" />
                  <div className="text-lg font-bold text-[var(--text-primary)]">125K</div>
                  <div className="text-xs text-[var(--text-secondary)]">Görüntülenme</div>
                </div>
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-3 text-center">
                  <Heart className="w-5 h-5 text-red-400 mx-auto mb-1" />
                  <div className="text-lg font-bold text-[var(--text-primary)]">8.5K</div>
                  <div className="text-xs text-[var(--text-secondary)]">Beğeni</div>
                </div>
              </div>
            </div>

            {/* Detaylı Bilgiler */}
            <div className="bg-[var(--bg-tertiary)] rounded-xl p-4 border border-[var(--border-primary)]">
              <h3 className="font-semibold mb-4 flex items-center gap-2 text-[var(--text-primary)]">
                <div className="w-2 h-2 bg-[var(--accent)] rounded-full"></div>
                Seri Detayları
              </h3>
              
              <div className="space-y-3 text-sm">
                <div className="flex justify-between items-center">
                  <span className="text-[var(--text-secondary)] flex items-center gap-2">
                    <Users className="w-4 h-4" />
                    Yazar:
                  </span>
                  <span className="text-[var(--text-primary)] font-medium">{series.author}</span>
                </div>
                <div className="flex justify-between items-center">
                  <span className="text-[var(--text-secondary)] flex items-center gap-2">
                    <BookOpen className="w-4 h-4" />
                    Tür:
                  </span>
                  <span className="text-[var(--text-primary)] font-medium">{series.genre}</span>
                </div>
                <div className="flex justify-between items-center">
                  <span className="text-[var(--text-secondary)] flex items-center gap-2">
                    <div className="w-4 h-4 rounded-full bg-green-500"></div>
                    Durum:
                  </span>
                  <span className={`px-2 py-1 rounded-full text-xs font-medium ${
                    series.status === 'Devam Ediyor' ? 'bg-green-500/20 text-green-400' :
                    series.status === 'Tamamlandı' ? 'bg-blue-500/20 text-blue-400' :
                    'bg-red-500/20 text-red-400'
                  }`}>
                    {series.status}
                  </span>
                </div>
                <div className="flex justify-between items-center">
                  <span className="text-[var(--text-secondary)] flex items-center gap-2">
                    <Calendar className="w-4 h-4" />
                    Güncelleme Tarihi:
                  </span>
                  <span className="text-[var(--text-primary)] font-medium">2025-06-30</span>
                </div>
                <div className="flex justify-between items-center">
                  <span className="text-[var(--text-secondary)] flex items-center gap-2">
                    <Calendar className="w-4 h-4" />
                    Oluşturulma Tarihi:
                  </span>
                  <span className="text-[var(--text-primary)] font-medium">2025-01-15</span>
                </div>
              </div>
            </div>
              
            {/* Etiketler */}
            <div className="bg-[var(--bg-tertiary)] rounded-xl p-4 border border-[var(--border-primary)]">
              <h4 className="font-semibold mb-3 flex items-center gap-2 text-[var(--text-primary)]">
                <div className="w-2 h-2 bg-[var(--accent)] rounded-full"></div>
                Etiketler
              </h4>
              <div className="flex flex-wrap gap-2">
                {series.tags.map((tag, index) => (
                  <span
                    key={index}
                    className="bg-[var(--accent)] text-white px-3 py-1 rounded-xl text-xs font-medium shadow-lg"
                  >
                    {tag}
                  </span>
                ))}
              </div>
            </div>

            {/* Açıklama */}
            <div className="bg-[var(--bg-tertiary)] rounded-xl p-4 border border-[var(--border-primary)]">
              <h4 className="font-semibold mb-3 flex items-center gap-2 text-[var(--text-primary)]">
                <div className="w-2 h-2 bg-[var(--accent)] rounded-full"></div>
                Açıklama
              </h4>
              <p className="text-sm text-[var(--text-secondary)] leading-relaxed">
                {series.description}
              </p>
            </div>
          </div>
        </div>

        {/* Sağ Panel - Bölümler - Tema sistemine uygun */}
        <div className="flex-1 p-6 space-y-6">
          {/* Bölümler Header */}
          <div className="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4">
            <div>
              <h2 className="text-3xl font-bold text-[var(--text-primary)] mb-2">Bölüm Yönetimi</h2>
              <p className="text-[var(--text-secondary)]">Seri bölümlerini buradan yönetebilirsiniz</p>
            </div>
            <div className="flex gap-3">
              <select
                value={chapterSortOrder}
                onChange={(e) => setChapterSortOrder(e.target.value as 'newest' | 'oldest')}
                className="bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-2 text-sm focus:outline-none focus:border-[var(--accent)] min-w-[120px] text-[var(--text-primary)]"
              >
                <option value="newest">En Yeni</option>
                <option value="oldest">En Eski</option>
              </select>
              <button
                onClick={() => openChapterModal()}
                className="bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] hover:from-[var(--accent-hover)] hover:to-[var(--accent)] px-6 py-2 rounded-xl flex items-center gap-2 font-medium transition-all duration-300 shadow-lg hover:shadow-[var(--accent)]/25 text-white"
              >
                <Plus size={20} />
                Yeni Bölüm Ekle
              </button>
            </div>
          </div>

          {/* Arama ve Filtreler */}
          <div className="bg-[var(--bg-secondary)] rounded-xl p-4 border border-[var(--border-primary)]">
            <div className="relative">
              <input
                type="text"
                placeholder="Bölüm ara..."
                className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl pl-4 pr-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
              />
            </div>
          </div>

          {/* Bölümler Listesi */}
          <div className="space-y-3">
            {sortedChapters.map((chapter) => (
              <div
                key={chapter.id}
                className="bg-[var(--bg-secondary)] rounded-xl p-4 hover:bg-[var(--bg-tertiary)] transition-all duration-300 group border border-[var(--border-primary)] hover:border-[var(--accent)]/30"
              >
                <div className="flex items-center gap-4">
                  {/* Bölüm Kapağı */}
                  <div className="w-20 h-24 rounded-xl overflow-hidden flex-shrink-0 bg-[var(--bg-tertiary)]">
                    {chapter.coverImage ? (
                      <img
                        src={chapter.coverImage}
                        alt={chapter.title}
                        className="w-full h-full object-cover"
                      />
                    ) : (
                      <div className="w-full h-full flex items-center justify-center">
                        <ImageIcon size={28} className="text-[var(--text-passive)]" />
                      </div>
                    )}
                  </div>

                  {/* Bölüm Bilgileri */}
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center justify-between mb-2">
                      <h3 className="font-semibold text-lg text-[var(--text-primary)] truncate">{chapter.title}</h3>
                      <button
                        onClick={() => {
                          
                          const chapterLink = `/seri/${series?.slug}/bolum/${chapter.chapterNumber}`;
                          
                          navigator.clipboard.writeText(window.location.origin + chapterLink);
                          alert(`Bölüm linki kopyalandı:\n${window.location.origin + chapterLink}`);
                        }}
                        className="text-[var(--text-passive)] hover:text-[var(--text-primary)] transition-colors p-2 rounded-lg hover:bg-[var(--bg-quaternary)]"
                        title="Bölüm linkini kopyala"
                      >
                        <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                        </svg>
                      </button>
                    </div>
                    
                    <div className="flex items-center gap-4 text-sm text-[var(--text-secondary)]">
                      <div className="flex items-center gap-1">
                        <Calendar size={14} />
                        <span>{Math.floor((Date.now() - new Date(chapter.publishDate).getTime()) / (1000 * 60 * 60 * 24))} gün önce</span>
                      </div>
                      <div className="flex items-center gap-1">
                        <FileArchive size={14} />
                        <span>{chapter.pages.length} sayfa</span>
                      </div>
                      <div className="flex items-center gap-1">
                        <Eye size={14} />
                        <span>1.2K görüntülenme</span>
                      </div>
                    </div>

                    {/* Bölüm Linki - Hover'da görünür */}
                    <div className="mt-2 opacity-0 group-hover:opacity-100 transition-opacity">
                      <div className="bg-[var(--bg-quaternary)] rounded-lg p-2 text-xs border border-[var(--border-primary)]">
                        <span className="text-[var(--text-secondary)]">Bölüm Linki: </span>
                        <span className="text-[var(--accent)] break-all font-mono">
                          /seri/{series?.slug}/bolum/{chapter.chapterNumber}
                        </span>
                      </div>
                    </div>

                    {/* Progress Bar */}
                    <div className="mt-3">
                      <div className="flex justify-between text-xs text-[var(--text-passive)] mb-1">
                        <span>Yükleme Durumu</span>
                        <span>100%</span>
                      </div>
                      <div className="w-full bg-[var(--bg-tertiary)] rounded-full h-2">
                        <div className="bg-gradient-to-r from-green-500 to-green-600 h-2 rounded-full" style={{width: '100%'}}></div>
                      </div>
                    </div>
                  </div>

                  {/* İşlem Butonları */}
                  <div className="flex items-center gap-2">
                    <button
                      onClick={() => openChapterModal(chapter)}
                      className="opacity-0 group-hover:opacity-100 transition-all duration-200 bg-blue-600 hover:bg-blue-700 p-3 rounded-xl shadow-lg"
                      title="Bölümü Düzenle"
                    >
                      <Edit size={16} />
                    </button>
                    <button
                      onClick={() => handleDeleteChapter(chapter)}
                      className="opacity-0 group-hover:opacity-100 transition-all duration-200 bg-red-600 hover:bg-red-700 p-3 rounded-xl shadow-lg"
                      title="Bölümü Sil"
                    >
                      <Trash2 size={16} />
                    </button>
                  </div>
                </div>
              </div>
            ))}
          </div>

          {/* Boş Durum */}
          {chapters.length === 0 && (
            <div className="text-center py-16">
              <div className="w-24 h-24 bg-[var(--bg-tertiary)] rounded-full flex items-center justify-center mx-auto mb-6">
                <FileArchive className="w-12 h-12 text-[var(--text-passive)]" />
              </div>
              <h3 className="text-2xl font-semibold text-[var(--text-secondary)] mb-3">Henüz bölüm yok</h3>
              <p className="text-[var(--text-passive)] mb-6 max-w-md mx-auto">Bu seriye ilk bölümü ekleyerek başlayın. Bölümler ZIP dosyası olarak yüklenebilir.</p>
              <button
                onClick={() => openChapterModal()}
                className="bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] hover:from-[var(--accent-hover)] hover:to-[var(--accent)] px-8 py-3 rounded-xl font-medium transition-all duration-300 shadow-lg hover:shadow-[var(--accent)]/25 text-white"
              >
                İlk Bölümü Ekle
              </button>
            </div>
          )}
        </div>
      </div>

      {/* Seri Düzenleme Modalı */}
      {showEditSeriesModal && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-2xl max-h-[90vh] overflow-hidden shadow-2xl border border-[var(--border-primary)]">
            {/* Modal Header */}
            <div className="flex justify-between items-center p-6 border-b border-[var(--border-primary)] bg-gradient-to-r from-[var(--accent)]/10 to-[var(--accent)]/5">
              <div>
                <h2 className="text-2xl font-bold text-[var(--text-primary)]">Seri Düzenle</h2>
                <p className="text-[var(--text-secondary)] text-sm mt-1">Seri bilgilerini güncelleyin</p>
              </div>
              <button
                onClick={() => setShowEditSeriesModal(false)}
                className="text-[var(--text-passive)] hover:text-[var(--text-primary)] p-2 hover:bg-[var(--bg-tertiary)] rounded-xl transition-all duration-200"
              >
                <X size={24} />
              </button>
            </div>

            {/* Modal Content */}
            <div className="p-6 overflow-y-auto max-h-[calc(90vh-140px)]">
              <div className="space-y-6">
                {/* Temel Bilgiler */}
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
                        value={editingSeries.title}
                        onChange={(e) => setEditingSeries(prev => ({ ...prev, title: e.target.value }))}
                        className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
                        placeholder="Seri başlığını girin..."
                      />
                    </div>

                    <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                      <div>
                        <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Yazar *</label>
                        <input
                          type="text"
                          value={editingSeries.author}
                          onChange={(e) => setEditingSeries(prev => ({ ...prev, author: e.target.value }))}
                          className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
                          placeholder="Yazar adını girin..."
                        />
                      </div>
                      <div>
                        <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Tür *</label>
                        <select
                          value={editingSeries.genre}
                          onChange={(e) => setEditingSeries(prev => ({ ...prev, genre: e.target.value }))}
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
                          <option value="Light Novel">Light Novel</option>
                          <option value="Web Novel">Web Novel</option>
                        </select>
                      </div>
                    </div>

                    <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                      <div>
                        <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Durum</label>
                        <select
                          value={editingSeries.status}
                          onChange={(e) => setEditingSeries(prev => ({ ...prev, status: e.target.value }))}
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
                          value={editingSeries.rating}
                          onChange={(e) => setEditingSeries(prev => ({ ...prev, rating: parseFloat(e.target.value) }))}
                          className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
                        />
                      </div>
                      <div>
                        <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Ülke</label>
                        <select
                          value={editingSeries.country}
                          onChange={(e) => setEditingSeries(prev => ({ ...prev, country: e.target.value }))}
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

                {/* Görsel Yükleme */}
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-6 border border-[var(--border-primary)]">
                  <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
                    <div className="w-2 h-2 bg-green-500 rounded-full"></div>
                    Seri Görselleri
                  </h3>
                  
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
                    {/* Kapak Resmi */}
                    <div>
                      <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Seri Kapağı</label>
                      <div className="border-2 border-dashed border-[var(--border-primary)] rounded-xl p-4 text-center hover:border-green-500/50 transition-colors">
                        <input
                          type="file"
                          accept="image/*"
                          onChange={(e) => {
                            const file = e.target.files?.[0];
                            if (file) {
                              const reader = new FileReader();
                              reader.onload = (event) => {
                                const result = event.target?.result as string;
                                setSeries(prev => prev ? { ...prev, coverImage: result } : null);
                              };
                              reader.readAsDataURL(file);
                            }
                          }}
                          className="hidden"
                          id="edit-cover-image-upload"
                        />
                        <label htmlFor="edit-cover-image-upload" className="cursor-pointer">
                          {series?.coverImage ? (
                            <img
                              src={series.coverImage}
                              alt="Kapak önizleme"
                              className="w-24 h-32 object-cover rounded-lg mx-auto mb-3"
                            />
                          ) : (
                            <div className="w-24 h-32 bg-[var(--bg-quaternary)] rounded-lg mx-auto mb-3 flex items-center justify-center">
                              <Upload className="w-8 h-8 text-[var(--text-passive)]" />
                            </div>
                          )}
                          <p className="text-[var(--text-primary)] font-medium mb-1">
                            {series?.coverImage ? 'Kapak değiştir' : 'Kapak resmi seçin'}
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
                          onChange={(e) => {
                            const file = e.target.files?.[0];
                            if (file) {
                              const reader = new FileReader();
                              reader.onload = (event) => {
                                const result = event.target?.result as string;
                                setSeries(prev => prev ? { ...prev, bannerImage: result } : null);
                              };
                              reader.readAsDataURL(file);
                            }
                          }}
                          className="hidden"
                          id="edit-banner-image-upload"
                        />
                        <label htmlFor="edit-banner-image-upload" className="cursor-pointer">
                          {series?.bannerImage ? (
                            <img
                              src={series.bannerImage}
                              alt="Banner önizleme"
                              className="w-full h-20 object-cover rounded-lg mx-auto mb-3"
                            />
                          ) : (
                            <div className="w-full h-20 bg-[var(--bg-quaternary)] rounded-lg mx-auto mb-3 flex items-center justify-center">
                              <Upload className="w-8 h-8 text-[var(--text-passive)]" />
                            </div>
                          )}
                          <p className="text-[var(--text-primary)] font-medium mb-1">
                            {series?.bannerImage ? 'Banner değiştir' : 'Banner resmi seçin'}
                          </p>
                          <p className="text-xs text-[var(--text-secondary)]">
                            Önerilen boyut: 800x300px
                          </p>
                        </label>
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
                      {editingSeries.tags.map((tag, index) => (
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
                    
                    {/* Etiket Ekleme */}
                    <div className="flex gap-3">
                      <select
                        onChange={(e) => {
                          if (e.target.value) {
                            addTag(e.target.value);
                            e.target.value = '';
                          }
                        }}
                        className="flex-1 rounded-xl px-4 py-3 focus:outline-none focus:border-purple-500/50 transition-all duration-300"
                      >
                        <option value="">Etiket seçin veya ekleyin...</option>
                        <option value="Aksiyon">Aksiyon</option>
                        <option value="Fantastik">Fantastik</option>
                        <option value="Macera">Macera</option>
                        <option value="Drama">Drama</option>
                        <option value="Romantik">Romantik</option>
                        <option value="Komedi">Komedi</option>
                        <option value="Gerilim">Gerilim</option>
                        <option value="Korku">Korku</option>
                        <option value="Bilim Kurgu">Bilim Kurgu</option>
                        <option value="Tarih">Tarih</option>
                        <option value="Okul">Okul</option>
                        <option value="Spor">Spor</option>
                        <option value="Müzik">Müzik</option>
                        <option value="Sanat">Sanat</option>
                        <option value="Psikolojik">Psikolojik</option>
                      </select>
                      <button
                        onClick={() => {
                          const customTag = prompt('Özel etiket girin:');
                          if (customTag && customTag.trim()) {
                            addTag(customTag.trim());
                          }
                        }}
                        className="bg-gradient-to-r from-purple-600 to-purple-700 hover:from-purple-700 hover:to-purple-800 px-4 py-3 rounded-xl text-white font-medium transition-all duration-300 shadow-lg flex items-center gap-2"
                      >
                        <Plus size={16} />
                        Özel Etiket
                      </button>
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
                    value={editingSeries.description}
                    onChange={(e) => setEditingSeries(prev => ({ ...prev, description: e.target.value }))}
                    rows={4}
                    className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-orange-500/50 transition-all duration-300 resize-none text-[var(--text-primary)] placeholder-[var(--text-passive)]"
                    placeholder="Seri hakkında detaylı açıklama yazın..."
                  />
                  <div className="text-xs text-[var(--text-passive)] mt-2">
                    {editingSeries.description.length}/500 karakter
                  </div>
                </div>
              </div>
            </div>

            {/* Modal Footer */}
            <div className="flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-secondary)] sticky bottom-0">
              <button
                onClick={() => setShowEditSeriesModal(false)}
                className="px-6 py-3 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] rounded-xl transition-all duration-200 font-medium border border-[var(--border-primary)]"
              >
                İptal
              </button>
              <button
                onClick={handleSaveSeriesEdit}
                className="bg-gradient-to-r from-blue-600 to-blue-700 hover:from-blue-700 hover:to-blue-800 px-6 py-3 rounded-xl font-medium transition-all duration-300 shadow-lg text-white"
              >
                <Save size={18} className="inline mr-2" />
                Değişiklikleri Kaydet
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Bölüm Ekleme/Düzenleme Modalı */}
      {showChapterModal && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-3xl max-h-[90vh] overflow-hidden shadow-2xl border border-[var(--border-primary)]">
            {/* Modal Header */}
            <div className="flex justify-between items-center p-6 border-b border-[var(--border-primary)] bg-gradient-to-r from-[var(--accent)]/10 to-[var(--accent)]/5">
              <div>
                <h2 className="text-2xl font-bold text-[var(--text-primary)]">
                  {editingChapter ? 'Bölüm Düzenle' : 'Yeni Bölüm Ekle'}
                </h2>
                <p className="text-[var(--text-secondary)] text-sm mt-1">
                  {editingChapter ? 'Bölüm bilgilerini güncelleyin' : 'Yeni bir bölüm oluşturun'}
                </p>
              </div>
              <button
                onClick={() => setShowChapterModal(false)}
                className="text-[var(--text-passive)] hover:text-[var(--text-primary)] p-2 hover:bg-[var(--bg-tertiary)] rounded-xl transition-all duration-200"
              >
                <X size={24} />
              </button>
            </div>

            {/* Modal Content */}
            <div className="p-6 overflow-y-auto max-h-[calc(90vh-140px)]">
              <div className="space-y-6">
                {/* Temel Bilgiler */}
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-6 border border-[var(--border-primary)]">
                  <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
                    <div className="w-2 h-2 bg-blue-500 rounded-full"></div>
                    Bölüm Bilgileri
                  </h3>
                  
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                    <div>
                      <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Bölüm Numarası *</label>
                      <input
                        type="number"
                        value={newChapter.chapterNumber}
                        onChange={(e) => setNewChapter(prev => ({ ...prev, chapterNumber: parseInt(e.target.value) }))}
                        className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
                        min="1"
                      />
                    </div>
                    <div>
                      <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Yayın Tarihi</label>
                      <input
                        type="date"
                        value={newChapter.publishDate}
                        onChange={(e) => setNewChapter(prev => ({ ...prev, publishDate: e.target.value }))}
                        className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
                      />
                    </div>
                  </div>

                  <div className="mt-4">
                    <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">Bölüm Başlığı</label>
                    <input
                      type="text"
                      value={newChapter.title}
                      onChange={(e) => setNewChapter(prev => ({ ...prev, title: e.target.value }))}
                      className="w-full bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
                      placeholder="Bölüm başlığını girin (opsiyonel)"
                    />
                  </div>
                </div>

                {/* Dosya Yükleme */}
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-6 border border-[var(--border-primary)]">
                  <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4 flex items-center gap-2">
                    <div className="w-2 h-2 bg-green-500 rounded-full"></div>
                    Dosya Yükleme
                  </h3>
                  
                  <div className="space-y-4">
                    {/* ZIP Dosyası */}
                    <div>
                      <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">
                        Bölüm ZIP Dosyası * {!editingChapter && '(Gerekli)'}
                      </label>
                      <div className="border-2 border-dashed border-[var(--border-primary)] rounded-xl p-6 text-center hover:border-[var(--accent)]/50 transition-colors">
                        <input
                          type="file"
                          accept=".zip"
                          onChange={(e) => e.target.files?.[0] && handleZipUpload(e.target.files[0])}
                          className="hidden"
                          id="zip-upload"
                        />
                        <label htmlFor="zip-upload" className="cursor-pointer">
                          <FileArchive className="w-12 h-12 text-[var(--text-passive)] mx-auto mb-3" />
                          <p className="text-[var(--text-primary)] font-medium mb-1">
                            {newChapter.zipFile ? newChapter.zipFile.name : 'ZIP dosyası seçin'}
                          </p>
                          <p className="text-sm text-[var(--text-secondary)]">
                            Bölüm sayfalarını içeren ZIP dosyasını yükleyin
                          </p>
                        </label>
                      </div>
                      {newChapter.pages.length > 0 && (
                        <p className="text-sm text-green-400 mt-2">
                          ✓ {newChapter.pages.length} sayfa yüklendi
                        </p>
                      )}
                    </div>

                    {/* Kapak Resmi */}
                    <div>
                      <label className="block text-sm font-medium mb-2 text-[var(--text-secondary)]">
                        Bölüm Kapak Resmi (Opsiyonel)
                      </label>
                      <div className="border-2 border-dashed border-[var(--border-primary)] rounded-xl p-6 text-center hover:border-[var(--accent)]/50 transition-colors">
                        <input
                          type="file"
                          accept="image/*"
                          onChange={(e) => e.target.files?.[0] && handleCoverUpload(e.target.files[0])}
                          className="hidden"
                          id="cover-upload"
                        />
                        <label htmlFor="cover-upload" className="cursor-pointer">
                          {newChapter.coverImage ? (
                            <img
                              src={newChapter.coverImage}
                              alt="Kapak önizleme"
                              className="w-20 h-24 object-cover rounded-lg mx-auto mb-3"
                            />
                          ) : (
                            <ImageIcon className="w-12 h-12 text-[var(--text-passive)] mx-auto mb-3" />
                          )}
                          <p className="text-[var(--text-primary)] font-medium mb-1">
                            {newChapter.coverImage ? 'Kapak resmi seçildi' : 'Kapak resmi seçin'}
                          </p>
                          <p className="text-sm text-[var(--text-secondary)]">
                            Bölüm için özel kapak resmi (opsiyonel)
                          </p>
                        </label>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>

            {/* Modal Footer */}
            <div className="flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-secondary)] sticky bottom-0">
              <button
                onClick={() => setShowChapterModal(false)}
                className="px-6 py-3 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] rounded-xl transition-all duration-200 font-medium border border-[var(--border-primary)]"
              >
                İptal
              </button>
              <button
                onClick={editingChapter ? handleEditChapter : handleAddChapter}
                disabled={!editingChapter && !newChapter.zipFile}
                className="bg-gradient-to-r from-blue-600 to-blue-700 hover:from-blue-700 hover:to-blue-800 disabled:from-gray-600 disabled:to-gray-700 disabled:cursor-not-allowed px-6 py-3 rounded-xl font-medium transition-all duration-300 shadow-lg text-white"
              >
                {editingChapter ? 'Değişiklikleri Kaydet' : 'Bölüm Ekle'}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Silme Onay Modalı */}
      {showDeleteModal && chapterToDelete && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-md shadow-2xl border border-[var(--border-primary)]">
            {/* Modal Header */}
            <div className="p-6 border-b border-[var(--border-primary)]">
              <div className="flex items-center gap-3">
                <div className="p-2 bg-red-500/20 rounded-lg">
                  <Trash2 className="w-6 h-6 text-red-400" />
                </div>
                <div>
                  <h2 className="text-xl font-bold text-[var(--text-primary)]">Bölümü Sil</h2>
                  <p className="text-[var(--text-secondary)] text-sm">Bu işlem geri alınamaz</p>
                </div>
              </div>
            </div>

            {/* Modal Content */}
            <div className="p-6">
              <p className="text-[var(--text-primary)] mb-2">
                <span className="font-semibold">{chapterToDelete.title}</span> bölümünü silmek istediğinizden emin misiniz?
              </p>
              <p className="text-[var(--text-secondary)] text-sm">
                Bu bölüme ait tüm sayfalar ve veriler kalıcı olarak silinecektir.
              </p>
            </div>

            {/* Modal Footer */}
            <div className="flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-tertiary)]">
              <button
                onClick={cancelDeleteChapter}
                className="px-6 py-3 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-quaternary)] rounded-xl transition-all duration-200 font-medium border border-[var(--border-primary)]"
              >
                İptal
              </button>
              <button
                onClick={confirmDeleteChapter}
                className="bg-gradient-to-r from-red-600 to-red-700 hover:from-red-700 hover:to-red-800 px-6 py-3 rounded-xl font-medium transition-all duration-300 shadow-lg text-white"
              >
                Sil
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Seri Silme Onay Modalı */}
      {showDeleteSeriesModal && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-md shadow-2xl border border-[var(--border-primary)]">
            {/* Modal Header */}
            <div className="p-6 border-b border-[var(--border-primary)]">
              <div className="flex items-center gap-3">
                <div className="p-2 bg-red-500/20 rounded-lg">
                  <Trash2 className="w-6 h-6 text-red-400" />
                </div>
                <div>
                  <h2 className="text-xl font-bold text-[var(--text-primary)]">Seriyi Sil</h2>
                  <p className="text-[var(--text-secondary)] text-sm">Bu işlem geri alınamaz</p>
                </div>
              </div>
            </div>

            {/* Modal Content */}
            <div className="p-6">
              <p className="text-[var(--text-primary)] mb-2">
                <span className="font-semibold">"{series?.title}"</span> serisini silmek istediğinizden emin misiniz?
              </p>
              <p className="text-[var(--text-secondary)] text-sm mb-3">
                Bu seriye ait tüm bölümler, sayfalar ve veriler kalıcı olarak silinecektir.
              </p>
              <div className="bg-red-500/10 border border-red-500/20 rounded-lg p-3">
                <p className="text-red-400 text-sm font-medium">
                  ⚠️ Dikkat: Bu işlem geri alınamaz!
                </p>
              </div>
            </div>

            {/* Modal Footer */}
            <div className="flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-tertiary)]">
              <button
                onClick={cancelDeleteSeries}
                className="px-6 py-3 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-quaternary)] rounded-xl transition-all duration-200 font-medium border border-[var(--border-primary)]"
              >
                İptal
              </button>
              <button
                onClick={confirmDeleteSeries}
                className="bg-gradient-to-r from-red-600 to-red-700 hover:from-red-700 hover:to-red-800 px-6 py-3 rounded-xl font-medium transition-all duration-300 shadow-lg text-white"
              >
                Seriyi Sil
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Slider Modal */}
      {showSliderModal && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-[60] p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-md max-h-[90vh] overflow-hidden shadow-2xl border border-[var(--border-primary)]">
            {/* Modal Header */}
            <div className="flex justify-between items-center p-6 border-b border-[var(--border-primary)] bg-gradient-to-r from-purple-600/10 to-purple-700/5">
              <div>
                <h2 className="text-2xl font-bold text-[var(--text-primary)]">Slider'a Ekle</h2>
                <p className="text-[var(--text-secondary)] text-sm mt-1">Bu seriyi ana sayfa slider'ına ekle</p>
              </div>
              <button
                onClick={() => setShowSliderModal(false)}
                className="text-[var(--text-passive)] hover:text-[var(--text-primary)] p-2 hover:bg-[var(--bg-tertiary)] rounded-xl transition-all duration-200"
              >
                <X size={24} />
              </button>
            </div>

            {/* Modal Content */}
            <div className="p-6">
              <div className="bg-[var(--bg-tertiary)] rounded-xl p-4 border border-[var(--border-primary)]">
                <div className="flex items-center gap-4">
                  <img
                    src={series?.coverImage}
                    alt={series?.title}
                    className="w-16 h-20 object-cover rounded-lg"
                  />
                  <div className="flex-1">
                    <h3 className="font-semibold text-[var(--text-primary)] mb-1">{series?.title}</h3>
                    <p className="text-sm text-[var(--text-secondary)] mb-2">{series?.author}</p>
                    <div className="flex items-center gap-2">
                      <span className="text-xs bg-purple-500/20 text-purple-400 px-2 py-1 rounded-full">
                        {series?.genre}
                      </span>
                      <span className="text-xs text-[var(--text-passive)]">
                        {series?.totalChapters} bölüm
                      </span>
                    </div>
                  </div>
                  <div className="text-right">
                    <div className="flex items-center gap-1 mb-1">
                      <Star className="w-4 h-4 text-yellow-400 fill-current" />
                      <span className="text-sm font-medium text-[var(--text-primary)]">{series?.rating}</span>
                    </div>
                  </div>
                </div>
              </div>
              
              <div className="mt-4 text-center">
                <p className="text-[var(--text-secondary)] text-sm mb-4">
                  Bu seri ana sayfa slider'ında öne çıkarılacak ve daha fazla görünürlük kazanacak.
                </p>
              </div>
            </div>

            {/* Modal Footer */}
            <div className="flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-secondary)]">
              <button
                onClick={() => setShowSliderModal(false)}
                className="px-6 py-3 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] rounded-xl transition-all duration-200 font-medium"
              >
                İptal
              </button>
              <button
                onClick={handleAddToSlider}
                className="bg-gradient-to-r from-purple-600 to-purple-700 hover:from-purple-700 hover:to-purple-800 px-6 py-3 rounded-xl font-medium transition-all duration-300 shadow-lg text-white"
              >
                Slider'a Ekle
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
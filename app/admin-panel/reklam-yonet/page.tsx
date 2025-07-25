'use client'

import { useState } from 'react'

interface Advertisement {
  id: string
  title: string
  imageUrl: string
  clickUrl: string
  position: 'home-left' | 'home-right'
  isActive: boolean
  clicks: number
  impressions: number
}

export default function ReklamYonetPage() {
  const [advertisements, setAdvertisements] = useState<Advertisement[]>([
    {
      id: '1',
      title: 'Ana Sayfa Sol Reklam',
      imageUrl: 'https://picsum.photos/556/250?random=1',
      clickUrl: 'https://example.com',
      position: 'home-left',
      isActive: true,
      clicks: 1250,
      impressions: 15600
    },
    {
      id: '2',
      title: 'Ana Sayfa Sağ Reklam',
      imageUrl: 'https://picsum.photos/556/250?random=2',
      clickUrl: 'https://example2.com',
      position: 'home-right',
      isActive: true,
      clicks: 890,
      impressions: 12300
    },
    {
      id: '3',
      title: 'Test Reklam Başlığı',
      imageUrl: 'https://picsum.photos/556/250?random=3',
      clickUrl: 'https://google.com',
      position: 'home-left',
      isActive: true,
      clicks: 45,
      impressions: 320
    }
  ])

  const [showAddModal, setShowAddModal] = useState(false)
  const [newAd, setNewAd] = useState({
    title: '',
    imageUrl: '',
    clickUrl: '',
    position: 'home-left' as 'home-left' | 'home-right'
  })

  const handleAddAd = () => {
    if (!newAd.title || !newAd.imageUrl || !newAd.clickUrl) return

    const advertisement: Advertisement = {
      id: Date.now().toString(),
      title: newAd.title,
      imageUrl: newAd.imageUrl,
      clickUrl: newAd.clickUrl,
      position: newAd.position,
      isActive: true,
      clicks: 0,
      impressions: 0
    }

    setAdvertisements([...advertisements, advertisement])
    setNewAd({ title: '', imageUrl: '', clickUrl: '', position: 'home-left' })
    setShowAddModal(false)
  }

  const toggleAdStatus = (id: string) => {
    setAdvertisements(advertisements.map(ad => 
      ad.id === id ? { ...ad, isActive: !ad.isActive } : ad
    ))
  }

  const deleteAd = (id: string) => {
    setAdvertisements(advertisements.filter(ad => ad.id !== id))
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold text-[var(--text-primary)] mb-2">Reklam Yönetimi</h1>
          <p className="text-[var(--text-secondary)]">Ana sayfa reklam alanlarını yönetin ve AdBanner bileşenini kontrol edin</p>
        </div>
        <button
          onClick={() => setShowAddModal(true)}
          className="px-6 py-3 bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] text-white rounded-2xl hover:shadow-lg transition-all duration-300"
        >
          + Reklam Ekle
        </button>
      </div>

      <div className="bg-[var(--bg-secondary)] rounded-2xl p-6 border border-[var(--border-primary)]/30">
        <h2 className="text-xl font-bold text-[var(--text-primary)] mb-4">AdBanner Bileşeni Bilgisi</h2>
        <div className="bg-[var(--bg-tertiary)] rounded-xl p-4 mb-4">
          <p className="text-[var(--text-secondary)] text-sm mb-2">
            <strong>Dosya Konumu:</strong> components/AdBanner.tsx
          </p>
          <p className="text-[var(--text-secondary)] text-sm mb-2">
            <strong>Kullanım:</strong> Ana sayfada sol ve sağ reklam alanları için kullanılıyor
          </p>
          <p className="text-[var(--text-secondary)] text-sm">
            <strong>Özellikler:</strong> Dinamik reklam yükleme, tıklama takibi, hover efektleri, hata yönetimi
          </p>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        {advertisements.map((ad) => (
          <div
            key={ad.id}
            className="bg-[var(--bg-secondary)] rounded-2xl p-6 border border-[var(--border-primary)]/30 shadow-lg"
          >
            <div className="relative mb-4">
              <div className="aspect-video bg-[var(--bg-tertiary)] rounded-xl overflow-hidden">
                <img 
                  src={ad.imageUrl} 
                  alt={ad.title}
                  className="w-full h-full object-cover"
                />
              </div>
              <div className={`absolute top-2 right-2 px-2 py-1 rounded-lg text-xs font-medium ${
                ad.isActive 
                  ? 'bg-green-500/20 text-green-400 border border-green-500/30' 
                  : 'bg-red-500/20 text-red-400 border border-red-500/30'
              }`}>
                {ad.isActive ? 'Aktif' : 'Pasif'}
              </div>
            </div>

            <div className="space-y-3">
              <h3 className="font-semibold text-[var(--text-primary)] truncate">{ad.title}</h3>
              <p className="text-sm text-[var(--text-secondary)] truncate">{ad.clickUrl}</p>
              <p className="text-xs text-[var(--text-passive)]">
                Konum: {ad.position === 'home-left' ? 'Ana Sayfa - Sol' : 'Ana Sayfa - Sağ'}
              </p>
              
              <div className="flex items-center justify-between text-sm">
                <div className="text-[var(--text-passive)]">
                  <span className="font-medium text-[var(--text-primary)]">{ad.clicks}</span> tık
                </div>
                <div className="text-[var(--text-passive)]">
                  <span className="font-medium text-[var(--text-primary)]">{ad.impressions}</span> gösterim
                </div>
              </div>

              <div className="flex gap-2 pt-3 border-t border-[var(--border-primary)]/20">
                <button
                  onClick={() => toggleAdStatus(ad.id)}
                  className={`flex-1 px-3 py-2 rounded-xl text-xs font-medium transition-all duration-200 ${
                    ad.isActive
                      ? 'bg-red-500/20 text-red-400 hover:bg-red-500/30'
                      : 'bg-green-500/20 text-green-400 hover:bg-green-500/30'
                  }`}
                >
                  {ad.isActive ? 'Gizle' : 'Göster'}
                </button>
                
                <button
                  onClick={() => deleteAd(ad.id)}
                  className="flex-1 px-3 py-2 bg-red-500/20 text-red-400 hover:bg-red-500/30 rounded-xl text-xs font-medium transition-all duration-200"
                >
                  Sil
                </button>
              </div>
            </div>
          </div>
        ))}
      </div>

      {showAddModal && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm z-50 flex items-center justify-center p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl p-6 w-full max-w-md border border-[var(--border-primary)]/30 shadow-2xl">
            <h2 className="text-xl font-bold text-[var(--text-primary)] mb-4">Yeni Reklam Ekle</h2>
            
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Reklam Başlığı
                </label>
                <input
                  type="text"
                  value={newAd.title}
                  onChange={(e) => setNewAd({ ...newAd, title: e.target.value })}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                  placeholder="Reklam başlığını girin"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Resim URL'si
                </label>
                <input
                  type="url"
                  value={newAd.imageUrl}
                  onChange={(e) => setNewAd({ ...newAd, imageUrl: e.target.value })}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                  placeholder="https://example.com/image.jpg"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Tıklama Linki
                </label>
                <input
                  type="url"
                  value={newAd.clickUrl}
                  onChange={(e) => setNewAd({ ...newAd, clickUrl: e.target.value })}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                  placeholder="https://example.com"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Reklam Konumu
                </label>
                <select
                  value={newAd.position}
                  onChange={(e) => setNewAd({ ...newAd, position: e.target.value as 'home-left' | 'home-right' })}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                >
                  <option value="home-left">Ana Sayfa - Sol</option>
                  <option value="home-right">Ana Sayfa - Sağ</option>
                </select>
              </div>
            </div>

            <div className="flex gap-3 mt-6">
              <button
                onClick={() => setShowAddModal(false)}
                className="flex-1 px-4 py-3 bg-[var(--bg-tertiary)] text-[var(--text-secondary)] rounded-xl hover:bg-[var(--bg-tertiary)]/80 transition-colors"
              >
                İptal
              </button>
              <button
                onClick={handleAddAd}
                className="flex-1 px-4 py-3 bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] text-white rounded-xl hover:shadow-lg transition-all duration-300"
              >
                Ekle
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}
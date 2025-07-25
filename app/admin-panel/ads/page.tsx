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

interface SliderBottomButton {
  id: string
  name: string
  color: string
  link: string
  type: 'discord' | 'kofi'
  icon?: string
}

export default function AdsPage() {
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
    }
  ])

  const [showEditModal, setShowEditModal] = useState(false)
  const [editingAd, setEditingAd] = useState<Advertisement | null>(null)
  const [selectedFile, setSelectedFile] = useState<File | null>(null)
  
  const [showButtonModal, setShowButtonModal] = useState(false)
  const [editingButton, setEditingButton] = useState<SliderBottomButton | null>(null)
  const [sliderButtons, setSliderButtons] = useState<SliderBottomButton[]>([
    {
      id: '1',
      name: 'Discord',
      color: '#5865F2',
      link: '#',
      type: 'discord'
    },
    {
      id: '2',
      name: 'Ko-fi',
      color: '#00b9fe',
      link: '#',
      type: 'kofi'
    }
  ])
  const [selectedIconFile, setSelectedIconFile] = useState<File | null>(null)

  const handleEditAd = () => {
    if (!editingAd) return

    let imageUrl = editingAd.imageUrl
    if (selectedFile) {
      imageUrl = URL.createObjectURL(selectedFile)
    }

    setAdvertisements(advertisements.map(ad =>
      ad.id === editingAd.id
        ? { ...editingAd, imageUrl }
        : ad
    ))
    
    setShowEditModal(false)
    setEditingAd(null)
    setSelectedFile(null)
  }

  const openEditModal = (ad: Advertisement) => {
    setEditingAd({ ...ad })
    setShowEditModal(true)
  }

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (file) {
      setSelectedFile(file)
    }
  }

  const openButtonModal = (button: SliderBottomButton) => {
    setEditingButton({ ...button })
    setShowButtonModal(true)
  }

  const handleEditButton = () => {
    if (!editingButton) return

    let updatedButton = { ...editingButton }
    if (selectedIconFile) {
      updatedButton.icon = URL.createObjectURL(selectedIconFile)
    }

    setSliderButtons(sliderButtons.map(button =>
      button.id === editingButton.id ? updatedButton : button
    ))
    
    setShowButtonModal(false)
    setEditingButton(null)
    setSelectedIconFile(null)
  }

  const handleIconFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (file) {
      setSelectedIconFile(file)
    }
  }

  const toggleAdStatus = (id: string) => {
    setAdvertisements(advertisements.map(ad => 
      ad.id === id ? { ...ad, isActive: !ad.isActive } : ad
    ))
  }


  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-3xl font-bold text-[var(--text-primary)] mb-2">Reklam Yönetimi</h1>
        <p className="text-[var(--text-secondary)]">Ana sayfa reklam alanlarını yönetin ve AdBanner bileşenini kontrol edin</p>
      </div>

      <div className="bg-[var(--bg-secondary)] rounded-2xl p-6 border border-[var(--border-primary)]/30 mb-6 shadow-lg">
        <div className="flex items-center gap-3 mb-6">
          <div className="w-10 h-10 bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] rounded-xl flex items-center justify-center">
            <svg className="w-5 h-5 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.899a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1" />
            </svg>
          </div>
          <div>
            <h2 className="text-xl font-bold text-[var(--text-primary)]">SliderBottom Buton Yönetimi</h2>
            <p className="text-sm text-[var(--text-secondary)]">Ana sayfa alt butonlarını düzenleyin</p>
          </div>
        </div>
        
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
          {sliderButtons.map((button) => (
            <div
              key={button.id}
              className="bg-[var(--bg-tertiary)] rounded-xl p-5 border border-[var(--border-primary)]/20 hover:border-[var(--border-primary)]/40 transition-all duration-300 group"
            >
              <div className="flex items-center justify-between mb-4">
                <div className="flex items-center gap-3">
                  <div
                    className="w-8 h-8 rounded-lg shadow-md flex items-center justify-center overflow-hidden"
                    style={{ backgroundColor: button.color }}
                  >
                    {button.icon ? (
                      <img
                        src={button.icon}
                        alt={button.name}
                        className="w-full h-full object-cover"
                      />
                    ) : button.type === 'discord' ? (
                      <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 24 24">
                        <path d="M20.317 4.37a19.791 19.791 0 0 0-4.885-1.515.074.074 0 0 0-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 0 0-5.487 0 12.64 12.64 0 0 0-.617-1.25.077.077 0 0 0-.079-.037A19.736 19.736 0 0 0 3.677 4.37a.07.07 0 0 0-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 0 0 .031.057 19.9 19.9 0 0 0 5.993 3.03.078.078 0 0 0 .084-.028 14.09 14.09 0 0 0 1.226-1.994.076.076 0 0 0-.041-.106 13.107 13.107 0 0 1-1.872-.892.077.077 0 0 1-.008-.128 10.2 10.2 0 0 0 .372-.292.074.074 0 0 1 .077-.01c3.928 1.793 8.18 1.793 12.062 0a.074.074 0 0 1 .078.01c.12.098.246.198.373.292a.077.077 0 0 1-.006.127 12.299 12.299 0 0 1-1.873.892.077.077 0 0 0-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 0 0 .084.028 19.839 19.839 0 0 0 6.002-3.03.077.077 0 0 0 .032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 0 0-.031-.03zM8.02 15.33c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.956-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.956 2.418-2.157 2.418zm7.975 0c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.955-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.946 2.418-2.157 2.418z"/>
                      </svg>
                    ) : (
                      <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 24 24">
                        <path d="M23.881 8.948c-.773-4.085-4.859-4.593-4.859-4.593H.723c-.604 0-.679.798-.679.798s-.082 7.324-.022 11.822c.164 2.424 2.586 2.672 2.586 2.672s8.267-.023 11.966-.049c2.438-.426 2.683-2.566 2.658-3.734 4.352.24 7.422-2.831 6.649-6.916zm-11.062 3.511c-1.246 1.453-4.011 3.976-4.011 3.976s-.121.119-.31.023c-.076-.057-.108-.09-.108-.09-.443-.441-3.368-3.049-4.034-3.954-.709-.965-1.041-2.7-.091-3.71.951-1.01 3.005-1.086 4.363.407 0 0 1.565-1.782 3.468-.963 1.904.82 1.832 3.011.723 4.311zm6.173.478c-.928.116-1.682.028-1.682.028V7.284h1.77s1.971.551 1.971 2.638c0 1.913-.985 2.667-2.059 3.015z"/>
                      </svg>
                    )}
                  </div>
                  <h3 className="font-semibold text-[var(--text-primary)]">
                    {button.type === 'discord' ? 'Discord Butonu' : 'Ko-fi Butonu'}
                  </h3>
                </div>
                <div className="flex items-center gap-2">
                  <div
                    className="w-3 h-3 rounded-full border border-white/30 shadow-sm"
                    style={{ backgroundColor: button.color }}
                  ></div>
                  <span className="text-xs text-[var(--text-passive)] font-mono">{button.color}</span>
                </div>
              </div>
              
              <div className="space-y-3 mb-4">
                <div className="flex items-center justify-between">
                  <span className="text-sm text-[var(--text-secondary)]">Buton Adı:</span>
                  <span className="text-sm font-medium text-[var(--text-primary)] bg-[var(--bg-secondary)] px-2 py-1 rounded-lg">
                    {button.name}
                  </span>
                </div>
                <div className="flex items-center justify-between">
                  <span className="text-sm text-[var(--text-secondary)]">Link:</span>
                  <span className="text-xs text-[var(--text-passive)] truncate max-w-[120px] bg-[var(--bg-secondary)] px-2 py-1 rounded-lg">
                    {button.link}
                  </span>
                </div>
              </div>

              <div className="pt-3 border-t border-[var(--border-primary)]/20">
                <button
                  onClick={() => openButtonModal(button)}
                  className="w-full px-4 py-2.5 bg-gradient-to-r from-blue-500/20 to-blue-600/20 text-blue-400 hover:from-blue-500/30 hover:to-blue-600/30 rounded-xl text-sm font-medium transition-all duration-300 group-hover:shadow-md flex items-center justify-center gap-2"
                >
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
                  </svg>
                  Düzenle
                </button>
              </div>
            </div>
          ))}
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
                  onClick={() => openEditModal(ad)}
                  className="flex-1 px-3 py-2 bg-blue-500/20 text-blue-400 hover:bg-blue-500/30 rounded-xl text-xs font-medium transition-all duration-200"
                >
                  Düzenle
                </button>
              </div>
            </div>
          </div>
        ))}
      </div>

      {showEditModal && editingAd && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm z-50 flex items-center justify-center p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl p-6 w-full max-w-md border border-[var(--border-primary)]/30 shadow-2xl">
            <h2 className="text-xl font-bold text-[var(--text-primary)] mb-4">Reklam Düzenle</h2>
            
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Reklam Başlığı
                </label>
                <input
                  type="text"
                  value={editingAd.title}
                  onChange={(e) => setEditingAd({ ...editingAd, title: e.target.value })}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                  placeholder="Reklam başlığını girin"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Resim Seç
                </label>
                <input
                  type="file"
                  accept="image/*"
                  onChange={handleFileChange}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors file:mr-4 file:py-2 file:px-4 file:rounded-lg file:border-0 file:text-sm file:font-medium file:bg-[var(--accent)] file:text-white hover:file:bg-[var(--accent-hover)]"
                />
                {selectedFile && (
                  <p className="text-sm text-[var(--text-secondary)] mt-2">
                    Seçilen dosya: {selectedFile.name}
                  </p>
                )}
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Tıklama Linki (Domain)
                </label>
                <input
                  type="url"
                  value={editingAd.clickUrl}
                  onChange={(e) => setEditingAd({ ...editingAd, clickUrl: e.target.value })}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                  placeholder="https://example.com"
                />
              </div>

              {(selectedFile || editingAd.imageUrl) && (
                <div>
                  <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                    Önizleme
                  </label>
                  <div className="aspect-video bg-[var(--bg-tertiary)] rounded-xl overflow-hidden">
                    <img
                      src={selectedFile ? URL.createObjectURL(selectedFile) : editingAd.imageUrl}
                      alt="Önizleme"
                      className="w-full h-full object-cover"
                    />
                  </div>
                </div>
              )}
            </div>

            <div className="flex gap-3 mt-6">
              <button
                onClick={() => {
                  setShowEditModal(false)
                  setEditingAd(null)
                  setSelectedFile(null)
                }}
                className="flex-1 px-4 py-3 bg-[var(--bg-tertiary)] text-[var(--text-secondary)] rounded-xl hover:bg-[var(--bg-tertiary)]/80 transition-colors"
              >
                İptal
              </button>
              <button
                onClick={handleEditAd}
                className="flex-1 px-4 py-3 bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] text-white rounded-xl hover:shadow-lg transition-all duration-300"
              >
                Kaydet
              </button>
            </div>
          </div>
        </div>
      )}

      {showButtonModal && editingButton && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm z-50 flex items-center justify-center p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl p-6 w-full max-w-md border border-[var(--border-primary)]/30 shadow-2xl">
            <h2 className="text-xl font-bold text-[var(--text-primary)] mb-4">
              {editingButton.type === 'discord' ? 'Discord' : 'Ko-fi'} Butonu Düzenle
            </h2>
            
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Buton Adı
                </label>
                <input
                  type="text"
                  value={editingButton.name}
                  onChange={(e) => setEditingButton({ ...editingButton, name: e.target.value })}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                  placeholder="Buton adını girin"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Buton Rengi
                </label>
                <div className="flex gap-2">
                  <input
                    type="color"
                    value={editingButton.color}
                    onChange={(e) => setEditingButton({ ...editingButton, color: e.target.value })}
                    className="w-12 h-12 rounded-lg border border-[var(--border-primary)]/30 bg-[var(--bg-tertiary)] cursor-pointer"
                  />
                  <input
                    type="text"
                    value={editingButton.color}
                    onChange={(e) => setEditingButton({ ...editingButton, color: e.target.value })}
                    className="flex-1 px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                    placeholder="#5865F2"
                  />
                </div>
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Buton İkonu
                </label>
                <input
                  type="file"
                  accept="image/*"
                  onChange={handleIconFileChange}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors file:mr-4 file:py-2 file:px-4 file:rounded-lg file:border-0 file:text-sm file:font-medium file:bg-[var(--accent)] file:text-white hover:file:bg-[var(--accent-hover)]"
                />
                {selectedIconFile && (
                  <p className="text-sm text-[var(--text-secondary)] mt-2">
                    Seçilen ikon: {selectedIconFile.name}
                  </p>
                )}
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Buton Linki
                </label>
                <input
                  type="url"
                  value={editingButton.link}
                  onChange={(e) => setEditingButton({ ...editingButton, link: e.target.value })}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                  placeholder="https://discord.gg/example"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Önizleme
                </label>
                <div className="bg-[var(--bg-tertiary)] rounded-xl p-4 border border-[var(--border-primary)]/20">
                  <button
                    style={{ backgroundColor: editingButton.color }}
                    className="text-white px-6 py-2 rounded-full text-sm font-medium"
                  >
                    {editingButton.name}
                  </button>
                </div>
              </div>
            </div>

            <div className="flex gap-3 mt-6">
              <button
                onClick={() => {
                  setShowButtonModal(false)
                  setEditingButton(null)
                }}
                className="flex-1 px-4 py-3 bg-[var(--bg-tertiary)] text-[var(--text-secondary)] rounded-xl hover:bg-[var(--bg-tertiary)]/80 transition-colors"
              >
                İptal
              </button>
              <button
                onClick={handleEditButton}
                className="flex-1 px-4 py-3 bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] text-white rounded-xl hover:shadow-lg transition-all duration-300"
              >
                Kaydet
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}
'use client'
import { useState, useEffect } from 'react'

export default function SettingsPage() {
  const [activeTab, setActiveTab] = useState('profil')
  const [currentTheme, setCurrentTheme] = useState('blackpink')

  const themes = {
    blackpink: {
      name: 'Siyah & Pembe',
      icon: <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M12,21.35L10.55,20.03C5.4,15.36 2,12.27 2,8.5C2,5.41 4.42,3 7.5,3C9.24,3 10.91,3.81 12,5.08C13.09,3.81 14.76,3 16.5,3C19.58,3 22,5.41 22,8.5C22,12.27 18.6,15.36 13.45,20.03L12,21.35Z"/></svg>,
      colors: ['#000000', '#ff69b4', '#ffffff', '#1a1a1a'],
      description: 'Siyah arka plan, pembe vurgular ve beyaz yazılar'
    },
    purple: {
      name: 'Galaksi Moru',
      icon: <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M12 2L13.09 8.26L22 9L17 14L18.18 22L12 19L5.82 22L7 14L2 9L10.91 8.26L12 2Z"/></svg>,
      colors: ['#0f0f23', '#6366f1', '#eee6ff', '#1a1a2e'],
      description: 'Koyu mor arka plan ve parlak mor vurgular'
    },
    emerald: {
      name: 'Orman Yeşili',
      icon: <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M17,8C8,10 5.9,16.17 3.82,21.34L5.71,22L6.66,19.7C7.14,19.87 7.64,20 8,20C19,20 22,3 22,3C21,5 14,5.25 9,6.25C4,7.25 2,11.5 2,13.5C2,15.5 3.75,17.25 3.75,17.25C7,8 17,8 17,8Z"/></svg>,
      colors: ['#0c1910', '#10b981', '#e6ffe6', '#1a2e1a'],
      description: 'Doğa temalı yeşil tonlar'
    },
    rose: {
      name: 'Gül Pembesi',
      icon: <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M12,21.35L10.55,20.03C5.4,15.36 2,12.27 2,8.5C2,5.41 4.42,3 7.5,3C9.24,3 10.91,3.81 12,5.08C13.09,3.81 14.76,3 16.5,3C19.58,3 22,5.41 22,8.5C22,12.27 18.6,15.36 13.45,20.03L12,21.35Z"/></svg>,
      colors: ['#190c14', '#f43f5e', '#ffe6f0', '#2e1a1a'],
      description: 'Romantik pembe ve gül tonları'
    },
    orange: {
      name: 'Gün Batımı',
      icon: <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M12,5.5L10,8H14L12,5.5M12,2A1,1 0 0,1 13,3V5.5A1,1 0 0,1 11,5.5V3A1,1 0 0,1 12,2M6,10.5V12.5H8V10.5H6M16,10.5V12.5H18V10.5H16M7.5,6L6,7.5L7.5,9L9,7.5L7.5,6M16.5,6L15,7.5L16.5,9L18,7.5L16.5,6M12,15A3,3 0 0,1 9,12A3,3 0 0,1 12,9A3,3 0 0,1 15,12A3,3 0 0,1 12,15M12,18.5A0.5,0.5 0 0,1 12.5,19H11.5A0.5,0.5 0 0,1 11,18.5V17A0.5,0.5 0 0,1 11.5,16.5H12.5A0.5,0.5 0 0,1 13,17V18.5Z"/></svg>,
      colors: ['#1a0c05', '#f97316', '#fff2e6', '#2e1a0c'],
      description: 'Sıcak turuncu ve sarı tonlar'
    },
    cyan: {
      name: 'Okyanus Mavisi',
      icon: <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M12,2A10,10 0 0,1 22,12A10,10 0 0,1 12,22A10,10 0 0,1 2,12A10,10 0 0,1 12,2M12,8A4,4 0 0,0 8,12A4,4 0 0,0 12,16A4,4 0 0,0 16,12A4,4 0 0,0 12,8Z"/></svg>,
      colors: ['#051419', '#06b6d4', '#e6fdff', '#0c2328'],
      description: 'Okyanus mavisi ve turkuaz tonlar'
    },
    violet: {
      name: 'Mistik Menekşe',
      icon: <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M12,2L15,9L22,9L17,14L19,22L12,18L5,22L7,14L2,9L9,9L12,2Z"/></svg>,
      colors: ['#1e0a2e', '#8b5cf6', '#f3e8ff', '#2d1b42'],
      description: 'Mistik violet ve mor tonlar'
    },
    teal: {
      name: 'Turkuaz Denizi',
      icon: <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M19,13H13V19H11V13H5V11H11V5H13V11H19V13Z"/></svg>,
      colors: ['#051914', '#2dd4bf', '#e6fffa', '#0c2d26'],
      description: 'Turkuaz ve deniz yeşili tonlar'
    },
    red: {
      name: 'Ateş Kırmızısı',
      icon: <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M17.66,11.2C17.43,10.9 17.15,10.64 16.89,10.38C16.22,9.78 15.46,9.35 14.82,8.72C13.33,7.26 13,4.85 13.95,3C13.78,3.04 13.6,3.09 13.42,3.16C11.13,4.05 9.25,5.87 8.29,8.24C7.32,10.62 7.33,13.26 8.31,15.63C8.5,16.13 8.75,16.61 9.04,17.06C9.32,17.5 9.63,17.93 9.97,18.33C10.66,19.13 11.54,19.75 12.5,20.07C12.72,20.14 12.95,20.2 13.18,20.24C13.22,20.25 13.27,20.26 13.31,20.26C13.44,20.28 13.57,20.28 13.7,20.28C14.09,20.28 14.48,20.22 14.85,20.1C15.2,19.99 15.53,19.84 15.84,19.65C16.45,19.27 16.96,18.77 17.33,18.16C17.7,17.56 17.92,16.87 17.97,16.16C18.02,15.45 17.9,14.74 17.66,14.09C17.43,13.43 17.06,12.83 16.6,12.32L17.66,11.2Z"/></svg>,
      colors: ['#1a0505', '#ef4444', '#ffe6e6', '#2e0c0c'],
      description: 'Ateş kırmızısı ve sıcak tonlar'
    },
    wine: {
      name: 'Koyu Şarap',
      icon: <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M11,19.5C11,19.5 12.5,18.17 12.5,16.5C12.5,14.83 11,13.5 11,13.5V10.5H13V13.5C13,13.5 14.5,14.83 14.5,16.5C14.5,18.17 16,19.5 16,19.5V20H8V19.5C8,19.5 9.5,18.17 9.5,16.5C9.5,14.83 8,13.5 8,13.5V10.5H10V13.5C10,13.5 11,14.83 11,16.5V19.5M6,2H18A2,2 0 0,1 20,4V9H4V4A2,2 0 0,1 6,2Z"/></svg>,
      colors: ['#200414', '#c73b80', '#fceef5', '#381c2c'],
      description: 'Koyu şarap ve pembe tonları'
    }
  }

  const changeTheme = (themeName: string) => {
    const theme = themes[themeName as keyof typeof themes]
    if (theme) {
      document.body.className = `theme-${themeName}`
      setCurrentTheme(themeName)
      localStorage.setItem('wikie-theme', themeName)
    }
  }

  useEffect(() => {
    const savedTheme = localStorage.getItem('wikie-theme') || 'blackpink'
    if (savedTheme && themes[savedTheme as keyof typeof themes]) {
      changeTheme(savedTheme)
    } else {
      changeTheme('blackpink')
    }
  }, [])
  
  const [formData, setFormData] = useState({
    displayName: 'Atilla',
    email: 'atilla@example.com',
    bio: 'Manga ve webtoon tutkunuyum. Özellikle aksiyon, fantastik ve dram türlerini tercih ediyorum.',
    currentPassword: '',
    newPassword: '',
    confirmPassword: ''
  })

  const [showPasswords, setShowPasswords] = useState({
    current: false,
    new: false,
    confirm: false
  })

  const [bannerImage, setBannerImage] = useState('https://images.unsplash.com/photo-1578662996442-48f60103fc96?w=800&h=300&fit=crop')
  const [profileImage, setProfileImage] = useState('/mascot.png')
  const [isUploading, setIsUploading] = useState(false)
  const [showToast, setShowToast] = useState(false)
  const [toastMessage, setToastMessage] = useState('')

  const handleInputChange = (field: string, value: string) => {
    setFormData(prev => ({
      ...prev,
      [field]: value
    }))
  }

  const showToastMessage = (message: string) => {
    setToastMessage(message)
    setShowToast(true)
    setTimeout(() => setShowToast(false), 3000)
  }

  const handleBannerUpload = () => {
    const input = document.createElement('input')
    input.type = 'file'
    input.accept = 'image/*'
    input.onchange = (e) => {
      const file = (e.target as HTMLInputElement).files?.[0]
      if (file) {
        if (file.size > 5 * 1024 * 1024) {
          showToastMessage('Dosya boyutu 5MB\'dan büyük olamaz!')
          return
        }
        setIsUploading(true)
        const reader = new FileReader()
        reader.onload = (e) => {
          setBannerImage(e.target?.result as string)
          setIsUploading(false)
          showToastMessage('Banner başarıyla güncellendi!')
        }
        reader.readAsDataURL(file)
      }
    }
    input.click()
  }

  const handleProfileUpload = () => {
    const input = document.createElement('input')
    input.type = 'file'
    input.accept = 'image/*'
    input.onchange = (e) => {
      const file = (e.target as HTMLInputElement).files?.[0]
      if (file) {
        if (file.size > 2 * 1024 * 1024) {
          showToastMessage('Dosya boyutu 2MB\'dan büyük olamaz!')
          return
        }
        setIsUploading(true)
        const reader = new FileReader()
        reader.onload = (e) => {
          setProfileImage(e.target?.result as string)
          setIsUploading(false)
          showToastMessage('Profil fotoğrafı başarıyla güncellendi!')
        }
        reader.readAsDataURL(file)
      }
    }
    input.click()
  }

  const handleRemoveBanner = () => {
    setBannerImage('')
    showToastMessage('Banner kaldırıldı!')
  }

  const handleRemoveProfile = () => {
    setProfileImage('/mascot.png')
    showToastMessage('Profil fotoğrafı varsayılana döndürüldü!')
  }

  const handleSaveProfile = () => {
    if (!formData.displayName.trim()) {
      showToastMessage('Görünen ad boş olamaz!')
      return
    }
    if (!formData.email.trim() || !formData.email.includes('@')) {
      showToastMessage('Geçerli bir e-posta adresi girin!')
      return
    }
    setIsUploading(true)
    setTimeout(() => {
      setIsUploading(false)
      showToastMessage('Profil bilgileri başarıyla kaydedildi!')
    }, 1500)
  }

  const handleChangePassword = () => {
    if (!formData.currentPassword) {
      showToastMessage('Mevcut şifrenizi girin!')
      return
    }
    if (formData.newPassword !== formData.confirmPassword) {
      showToastMessage('Yeni şifreler eşleşmiyor!')
      return
    }
    if (formData.newPassword.length < 8) {
      showToastMessage('Yeni şifre en az 8 karakter olmalı!')
      return
    }
    setIsUploading(true)
    setTimeout(() => {
      setIsUploading(false)
      setFormData(prev => ({
        ...prev,
        currentPassword: '',
        newPassword: '',
        confirmPassword: ''
      }))
      showToastMessage('Şifre başarıyla güncellendi!')
    }, 2000)
  }

  const handle2FA = () => {
    showToastMessage('İki faktörlü kimlik doğrulama etkinleştiriliyor...')
  }

  const handleManageSessions = () => {
    showToastMessage('Aktif oturumlar yönetim sayfası açılıyor...')
  }

  const validatePassword = (password: string) => {
    const requirements = {
      length: password.length >= 8,
      lowercase: /[a-z]/.test(password),
      number: /\d/.test(password)
    }
    return requirements
  }

  const passwordRequirements = validatePassword(formData.newPassword)

  return (
    <div className="min-h-screen bg-[var(--bg-primary)]">
      {/* Toast Notification */}
      {showToast && (
        <div className="fixed top-4 right-4 z-50 bg-gradient-to-r from-green-500 to-emerald-600 text-white px-6 py-4 rounded-2xl shadow-2xl backdrop-blur-sm border border-green-400/20 animate-in slide-in-from-right-5 duration-300">
          <div className="flex items-center gap-3">
            <div className="w-5 h-5 bg-white/20 rounded-full flex items-center justify-center">
              <svg className="w-3 h-3" fill="currentColor" viewBox="0 0 20 20">
                <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" />
              </svg>
            </div>
            <span className="font-medium">{toastMessage}</span>
          </div>
        </div>
      )}
      
      {/* Loading Overlay */}
      {isUploading && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm z-40 flex items-center justify-center">
          <div className="bg-[var(--bg-secondary)] rounded-2xl p-8 flex items-center gap-4 shadow-2xl border border-[var(--border-primary)]/20">
            <div className="relative">
              <div className="animate-spin rounded-full h-8 w-8 border-3 border-[var(--accent)]/30"></div>
              <div className="animate-spin rounded-full h-8 w-8 border-3 border-[var(--accent)] border-t-transparent absolute top-0 left-0"></div>
            </div>
            <span className="text-[var(--text-primary)] font-medium text-lg">İşleniyor...</span>
          </div>
        </div>
      )}
      
      <div className="relative h-56 overflow-hidden">
        <div
          className="absolute inset-0 bg-cover bg-center transform scale-105"
          style={{ backgroundImage: 'url(https://images.unsplash.com/photo-1578662996442-48f60103fc96?w=1920&h=400&fit=crop)' }}
        />
        <div className="absolute inset-0 bg-gradient-to-t from-[var(--bg-primary)] via-[var(--bg-primary)]/70 to-transparent" />
        <div className="absolute inset-0 bg-gradient-to-r from-[var(--accent)]/20 to-transparent" />
        <div className="absolute inset-0 bg-black/30" />
        
        <div className="absolute bottom-0 left-0 right-0">
          <div className="container mx-auto px-6 pb-8">
            <div className="flex items-center gap-4 mb-4">
              <div className="w-12 h-12 bg-[var(--accent)]/20 backdrop-blur-sm rounded-2xl flex items-center justify-center border border-white/20">
                <svg className="w-6 h-6 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
                </svg>
              </div>
              <div>
                <h1 className="text-5xl font-bold text-white mb-2 tracking-tight">Hesap Ayarları</h1>
                <p className="text-white/90 text-lg">Hesap bilgilerinizi ve tercihlerinizi yönetin</p>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div className="container mx-auto px-6 py-12">
        <div className="max-w-6xl mx-auto">
          <div className="border-b border-[var(--border-primary)]/20 mb-8">
            <nav className="flex space-x-8 overflow-x-auto">
              {[
                { id: 'profil', label: 'Profil', icon: '👤' },
                { id: 'hesap', label: 'Hesap', icon: '🔐' },
                { id: 'tercihler', label: 'Tercihler', icon: '⚙️' },
                { id: 'bildirimler', label: 'Bildirimler', icon: '🔔' }
              ].map((tab) => (
                <button
                  key={tab.id}
                  onClick={() => setActiveTab(tab.id)}
                  className={`flex items-center gap-3 py-4 text-lg font-medium border-b-2 transition-colors whitespace-nowrap ${
                    activeTab === tab.id
                      ? 'text-[var(--text-primary)] border-[var(--accent)]'
                      : 'text-[var(--text-passive)] border-transparent hover:text-[var(--text-secondary)]'
                  }`}
                >
                  <span className="text-xl">{tab.icon}</span>
                  {tab.label}
                </button>
              ))}
            </nav>
          </div>

          {activeTab === 'profil' && (
            <div className="space-y-8">
              <div className="bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-secondary)]/80 rounded-2xl overflow-hidden shadow-xl border border-[var(--border-primary)]/10 backdrop-blur-sm">
                <div className="p-8 border-b border-[var(--border-primary)]/10 bg-gradient-to-r from-[var(--accent)]/5 to-transparent">
                  <div className="flex items-center gap-4">
                    <div className="w-12 h-12 bg-[var(--accent)]/20 rounded-2xl flex items-center justify-center">
                      <svg className="w-6 h-6 text-[var(--accent)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" />
                      </svg>
                    </div>
                    <div>
                      <h2 className="text-3xl font-bold text-[var(--text-primary)] mb-1">Banner Resmi</h2>
                      <p className="text-[var(--text-secondary)] text-lg">Profilinizin üstünde görünür</p>
                    </div>
                  </div>
                </div>
                
                <div className="p-6">
                  <div className="relative h-48 rounded-xl overflow-hidden mb-4 bg-[var(--bg-tertiary)]">
                    {bannerImage ? (
                      <>
                        <div
                          className="absolute inset-0 bg-cover bg-center"
                          style={{ backgroundImage: `url(${bannerImage})` }}
                        />
                        <div className="absolute inset-0 bg-black/20" />
                        <div className="absolute bottom-4 left-4">
                          <p className="text-white font-semibold">Mevcut Banner</p>
                        </div>
                      </>
                    ) : (
                      <div className="absolute inset-0 flex items-center justify-center">
                        <div className="text-center">
                          <div className="w-16 h-16 bg-[var(--bg-secondary)] rounded-full flex items-center justify-center mx-auto mb-3">
                            <svg className="w-8 h-8 text-[var(--text-passive)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" />
                            </svg>
                          </div>
                          <p className="text-[var(--text-passive)] text-sm">Banner yüklenmedi</p>
                        </div>
                      </div>
                    )}
                  </div>
                  
                  <div className="flex gap-3">
                    <button
                      onClick={handleBannerUpload}
                      disabled={isUploading}
                      className="px-6 py-3 bg-[var(--accent)] text-white rounded-lg font-medium hover:bg-[var(--accent-hover)] transition-all duration-300 disabled:opacity-50 disabled:cursor-not-allowed"
                    >
                      Banner Değiştir
                    </button>
                    <button
                      onClick={handleRemoveBanner}
                      disabled={isUploading || !bannerImage}
                      className="px-6 py-3 bg-red-600 text-white rounded-lg font-medium hover:bg-red-700 transition-all duration-300 disabled:opacity-50 disabled:cursor-not-allowed"
                    >
                      Banner Sil
                    </button>
                  </div>
                  <p className="text-sm text-[var(--text-passive)] mt-2">
                    Önerilen: 1920x600px. JPG veya PNG. Maksimum 5MB
                  </p>
                </div>
              </div>

              <div className="bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-secondary)]/80 rounded-2xl overflow-hidden shadow-xl border border-[var(--border-primary)]/10 backdrop-blur-sm">
                <div className="p-8 border-b border-[var(--border-primary)]/10 bg-gradient-to-r from-[var(--accent)]/5 to-transparent">
                  <div className="flex items-center gap-4">
                    <div className="w-12 h-12 bg-[var(--accent)]/20 rounded-2xl flex items-center justify-center">
                      <svg className="w-6 h-6 text-[var(--accent)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z" />
                      </svg>
                    </div>
                    <div>
                      <h2 className="text-3xl font-bold text-[var(--text-primary)] mb-1">Profil Fotoğrafı</h2>
                      <p className="text-[var(--text-secondary)] text-lg">Profilinizde ve gönderilerinizde görüntülenir</p>
                    </div>
                  </div>
                </div>
                
                <div className="p-6">
                  <div className="flex flex-col md:flex-row md:items-start gap-6">
                    <div className="flex flex-col items-center space-y-4">
                      <div className="w-32 h-32 rounded-xl overflow-hidden bg-[var(--bg-tertiary)] border-2 border-[var(--border-primary)]/20">
                        <img
                          src={profileImage}
                          alt="Profil"
                          className="w-full h-full object-cover"
                        />
                      </div>
                      <div className="flex gap-3">
                        <button
                          onClick={handleProfileUpload}
                          disabled={isUploading}
                          className="px-6 py-3 bg-[var(--accent)] text-white rounded-lg font-medium hover:bg-[var(--accent-hover)] transition-all duration-300 disabled:opacity-50 disabled:cursor-not-allowed"
                        >
                          Fotoğraf Değiştir
                        </button>
                        <button
                          onClick={handleRemoveProfile}
                          disabled={isUploading}
                          className="px-6 py-3 bg-red-600 text-white rounded-lg font-medium hover:bg-red-700 transition-all duration-300 disabled:opacity-50 disabled:cursor-not-allowed"
                        >
                          Kaldır
                        </button>
                      </div>
                      <p className="text-xs text-[var(--text-passive)] text-center">
                        JPG veya PNG. Maksimum 2MB
                      </p>
                    </div>

                    <div className="flex-1 space-y-6">
                      <div>
                        <label className="block text-[var(--text-secondary)] font-medium mb-3">
                          Görünen Ad
                        </label>
                        <input
                          type="text"
                          value={formData.displayName}
                          onChange={(e) => handleInputChange('displayName', e.target.value)}
                          className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/20 rounded-xl text-[var(--text-primary)] placeholder-[var(--text-passive)] focus:border-[var(--accent)] focus:ring-2 focus:ring-[var(--accent)]/20 transition-all duration-200"
                          placeholder="Görünen adınız"
                        />
                      </div>

                      <div>
                        <label className="block text-[var(--text-secondary)] font-medium mb-3">
                          E-posta Adresi
                        </label>
                        <input
                          type="email"
                          value={formData.email}
                          onChange={(e) => handleInputChange('email', e.target.value)}
                          className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/20 rounded-xl text-[var(--text-primary)] placeholder-[var(--text-passive)] focus:border-[var(--accent)] focus:ring-2 focus:ring-[var(--accent)]/20 transition-all duration-200"
                          placeholder="email@ornek.com"
                        />
                      </div>

                      <div>
                        <label className="block text-[var(--text-secondary)] font-medium mb-3">
                          Hakkında
                        </label>
                        <textarea
                          value={formData.bio}
                          onChange={(e) => handleInputChange('bio', e.target.value)}
                          rows={4}
                          placeholder="Kendinizi tanıtın..."
                          className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/20 rounded-xl text-[var(--text-primary)] placeholder-[var(--text-passive)] focus:border-[var(--accent)] focus:ring-2 focus:ring-[var(--accent)]/20 transition-all duration-200 resize-none"
                        />
                        <p className="text-sm text-[var(--text-passive)] mt-2">
                          {formData.bio.length}/500 karakter
                        </p>
                      </div>

                      <button
                        onClick={handleSaveProfile}
                        disabled={isUploading}
                        className="px-8 py-3 bg-[var(--accent)] text-white rounded-xl font-semibold hover:bg-[var(--accent-hover)] hover:scale-105 transition-all duration-300 disabled:opacity-50 disabled:cursor-not-allowed disabled:hover:scale-100"
                      >
                        {isUploading ? 'Kaydediliyor...' : 'Değişiklikleri Kaydet'}
                      </button>
                    </div>
                  </div>
                </div>
              </div>

              {/* Password Section */}
              <div className="bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-secondary)]/80 rounded-2xl overflow-hidden shadow-xl border border-[var(--border-primary)]/10 backdrop-blur-sm">
                <div className="p-8 border-b border-[var(--border-primary)]/10 bg-gradient-to-r from-red-500/5 to-transparent">
                  <div className="flex items-center gap-4">
                    <div className="w-12 h-12 bg-red-500/20 rounded-2xl flex items-center justify-center">
                      <svg className="w-6 h-6 text-red-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
                      </svg>
                    </div>
                    <div>
                      <h2 className="text-3xl font-bold text-[var(--text-primary)] mb-1">Şifre Değiştir</h2>
                      <p className="text-[var(--text-secondary)] text-lg">Hesabınızı güvende tutmak için şifrenizi güncelleyin</p>
                    </div>
                  </div>
                </div>
                
                <div className="p-6">
                  <div className="space-y-6 max-w-2xl">
                    <div>
                      <label className="block text-[var(--text-secondary)] font-medium mb-3">
                        Mevcut Şifre
                      </label>
                      <div className="relative">
                        <input
                          type={showPasswords.current ? 'text' : 'password'}
                          value={formData.currentPassword}
                          onChange={(e) => handleInputChange('currentPassword', e.target.value)}
                          className="w-full px-4 py-3 pr-12 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/20 rounded-xl text-[var(--text-primary)] focus:border-[var(--accent)] focus:ring-2 focus:ring-[var(--accent)]/20 transition-all duration-200"
                          placeholder="Mevcut şifrenizi girin"
                        />
                        <button
                          type="button"
                          onClick={() => setShowPasswords(prev => ({ ...prev, current: !prev.current }))}
                          className="absolute right-3 top-1/2 -translate-y-1/2 text-[var(--text-passive)] hover:text-[var(--text-secondary)] transition-colors"
                        >
                          {showPasswords.current ? '👁️' : '👁️‍🗨️'}
                        </button>
                      </div>
                    </div>

                    <div className="grid md:grid-cols-2 gap-6">
                      <div>
                        <label className="block text-[var(--text-secondary)] font-medium mb-3">
                          Yeni Şifre
                        </label>
                        <div className="relative">
                          <input
                            type={showPasswords.new ? 'text' : 'password'}
                            value={formData.newPassword}
                            onChange={(e) => handleInputChange('newPassword', e.target.value)}
                            className="w-full px-4 py-3 pr-12 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/20 rounded-xl text-[var(--text-primary)] focus:border-[var(--accent)] focus:ring-2 focus:ring-[var(--accent)]/20 transition-all duration-200"
                            placeholder="Yeni şifrenizi girin"
                          />
                          <button
                            type="button"
                            onClick={() => setShowPasswords(prev => ({ ...prev, new: !prev.new }))}
                            className="absolute right-3 top-1/2 -translate-y-1/2 text-[var(--text-passive)] hover:text-[var(--text-secondary)] transition-colors"
                          >
                            {showPasswords.new ? '👁️' : '👁️‍🗨️'}
                          </button>
                        </div>
                      </div>

                      <div>
                        <label className="block text-[var(--text-secondary)] font-medium mb-3">
                          Şifreyi Onayla
                        </label>
                        <div className="relative">
                          <input
                            type={showPasswords.confirm ? 'text' : 'password'}
                            value={formData.confirmPassword}
                            onChange={(e) => handleInputChange('confirmPassword', e.target.value)}
                            className="w-full px-4 py-3 pr-12 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/20 rounded-xl text-[var(--text-primary)] focus:border-[var(--accent)] focus:ring-2 focus:ring-[var(--accent)]/20 transition-all duration-200"
                            placeholder="Yeni şifrenizi onaylayın"
                          />
                          <button
                            type="button"
                            onClick={() => setShowPasswords(prev => ({ ...prev, confirm: !prev.confirm }))}
                            className="absolute right-3 top-1/2 -translate-y-1/2 text-[var(--text-passive)] hover:text-[var(--text-secondary)] transition-colors"
                          >
                            {showPasswords.confirm ? '👁️' : '👁️‍🗨️'}
                          </button>
                        </div>
                      </div>
                    </div>

                    {formData.newPassword && (
                      <div className="bg-[var(--bg-tertiary)]/50 rounded-xl p-4 border border-[var(--border-primary)]/10">
                        <h4 className="text-[var(--text-secondary)] font-medium mb-3">Şifre Gereksinimleri</h4>
                        <div className="grid sm:grid-cols-3 gap-3">
                          <div className={`flex items-center gap-2 text-sm ${passwordRequirements.length ? 'text-green-400' : 'text-[var(--text-passive)]'}`}>
                            <span>{passwordRequirements.length ? '✅' : '❌'}</span>
                            <span>8+ karakter</span>
                          </div>
                          <div className={`flex items-center gap-2 text-sm ${passwordRequirements.lowercase ? 'text-green-400' : 'text-[var(--text-passive)]'}`}>
                            <span>{passwordRequirements.lowercase ? '✅' : '❌'}</span>
                            <span>Küçük harf</span>
                          </div>
                          <div className={`flex items-center gap-2 text-sm ${passwordRequirements.number ? 'text-green-400' : 'text-[var(--text-passive)]'}`}>
                            <span>{passwordRequirements.number ? '✅' : '❌'}</span>
                            <span>Rakam/sembol</span>
                          </div>
                        </div>
                      </div>
                    )}

                    <button
                      onClick={handleChangePassword}
                      disabled={!formData.currentPassword || !formData.newPassword || !formData.confirmPassword || isUploading}
                      className="px-8 py-3 bg-[var(--accent)] text-white rounded-xl font-semibold hover:bg-[var(--accent-hover)] hover:scale-105 transition-all duration-300 disabled:opacity-50 disabled:cursor-not-allowed disabled:hover:scale-100"
                    >
                      {isUploading ? 'Güncelleniyor...' : 'Şifreyi Güncelle'}
                    </button>
                  </div>
                </div>
              </div>
            </div>
          )}

          {activeTab === 'hesap' && (
            <div className="space-y-8">
              <div className="bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-secondary)]/80 rounded-2xl overflow-hidden shadow-xl border border-[var(--border-primary)]/10 backdrop-blur-sm">
                <div className="p-8 border-b border-[var(--border-primary)]/10 bg-gradient-to-r from-green-500/5 to-transparent">
                  <div className="flex items-center gap-4">
                    <div className="w-12 h-12 bg-green-500/20 rounded-2xl flex items-center justify-center">
                      <svg className="w-6 h-6 text-green-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" />
                      </svg>
                    </div>
                    <div>
                      <h2 className="text-3xl font-bold text-[var(--text-primary)] mb-1">Hesap Güvenliği</h2>
                      <p className="text-[var(--text-secondary)] text-lg">Hesabınızı korumak için güvenlik ayarlarınızı yönetin</p>
                    </div>
                  </div>
                </div>
                
                <div className="p-8">
                  <div className="grid gap-6">
                    <div className="group relative overflow-hidden bg-gradient-to-r from-green-500/10 to-emerald-500/10 border border-green-500/20 rounded-2xl p-6 hover:shadow-lg hover:shadow-green-500/10 transition-all duration-300 hover:scale-[1.02]">
                      <div className="absolute top-0 right-0 w-32 h-32 bg-gradient-to-br from-green-400/10 to-transparent rounded-full -translate-y-16 translate-x-16"></div>
                      <div className="relative z-10">
                        <div className="flex items-start justify-between">
                          <div className="flex items-start gap-4">
                            <div className="w-14 h-14 bg-green-500/20 rounded-2xl flex items-center justify-center group-hover:scale-110 transition-transform duration-300">
                              <svg className="w-7 h-7 text-green-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
                              </svg>
                            </div>
                            <div>
                              <h3 className="text-xl font-bold text-[var(--text-primary)] mb-2">İki Faktörlü Kimlik Doğrulama</h3>
                              <p className="text-[var(--text-secondary)] leading-relaxed">Hesabınıza ekstra güvenlik katmanı ekleyin. SMS veya authenticator uygulaması ile hesabınızı koruyun.</p>
                              <div className="flex items-center gap-2 mt-3">
                                <div className="w-2 h-2 bg-orange-400 rounded-full animate-pulse"></div>
                                <span className="text-sm text-orange-400 font-medium">Henüz etkinleştirilmedi</span>
                              </div>
                            </div>
                          </div>
                          <button
                            onClick={handle2FA}
                            className="px-6 py-3 bg-gradient-to-r from-green-500 to-emerald-600 text-white rounded-xl font-semibold hover:from-green-600 hover:to-emerald-700 hover:scale-105 transition-all duration-300 shadow-lg shadow-green-500/25"
                          >
                            Etkinleştir
                          </button>
                        </div>
                      </div>
                    </div>
                    
                    <div className="group relative overflow-hidden bg-gradient-to-r from-blue-500/10 to-cyan-500/10 border border-blue-500/20 rounded-2xl p-6 hover:shadow-lg hover:shadow-blue-500/10 transition-all duration-300 hover:scale-[1.02]">
                      <div className="absolute top-0 right-0 w-32 h-32 bg-gradient-to-br from-blue-400/10 to-transparent rounded-full -translate-y-16 translate-x-16"></div>
                      <div className="relative z-10">
                        <div className="flex items-start justify-between">
                          <div className="flex items-start gap-4">
                            <div className="w-14 h-14 bg-blue-500/20 rounded-2xl flex items-center justify-center group-hover:scale-110 transition-transform duration-300">
                              <svg className="w-7 h-7 text-blue-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />
                              </svg>
                            </div>
                            <div>
                              <h3 className="text-xl font-bold text-[var(--text-primary)] mb-2">Aktif Oturumlar</h3>
                              <p className="text-[var(--text-secondary)] leading-relaxed">Hesabınıza erişim sağlayan cihazları görüntüleyin ve yönetin. Şüpheli aktiviteleri tespit edin.</p>
                              <div className="flex items-center gap-2 mt-3">
                                <div className="w-2 h-2 bg-green-400 rounded-full"></div>
                                <span className="text-sm text-green-400 font-medium">3 aktif oturum</span>
                              </div>
                            </div>
                          </div>
                          <button
                            onClick={handleManageSessions}
                            className="px-6 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 text-[var(--text-primary)] rounded-xl font-semibold hover:bg-[var(--bg-secondary)] hover:scale-105 transition-all duration-300 shadow-lg"
                          >
                            Yönet
                          </button>
                        </div>
                      </div>
                    </div>

                    <div className="group relative overflow-hidden bg-gradient-to-r from-purple-500/10 to-pink-500/10 border border-purple-500/20 rounded-2xl p-6 hover:shadow-lg hover:shadow-purple-500/10 transition-all duration-300 hover:scale-[1.02]">
                      <div className="absolute top-0 right-0 w-32 h-32 bg-gradient-to-br from-purple-400/10 to-transparent rounded-full -translate-y-16 translate-x-16"></div>
                      <div className="relative z-10">
                        <div className="flex items-start justify-between">
                          <div className="flex items-start gap-4">
                            <div className="w-14 h-14 bg-purple-500/20 rounded-2xl flex items-center justify-center group-hover:scale-110 transition-transform duration-300">
                              <svg className="w-7 h-7 text-purple-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z" />
                              </svg>
                            </div>
                            <div>
                              <h3 className="text-xl font-bold text-[var(--text-primary)] mb-2">Hesap Kurtarma</h3>
                              <p className="text-[var(--text-secondary)] leading-relaxed">Şifrenizi unuttuğunuzda hesabınıza erişim sağlamak için kurtarma seçeneklerini ayarlayın.</p>
                              <div className="flex items-center gap-2 mt-3">
                                <div className="w-2 h-2 bg-green-400 rounded-full"></div>
                                <span className="text-sm text-green-400 font-medium">E-posta kurtarma aktif</span>
                              </div>
                            </div>
                          </div>
                          <button
                            onClick={() => showToastMessage('Kurtarma seçenekleri güncelleniyor...')}
                            className="px-6 py-3 bg-gradient-to-r from-purple-500 to-pink-600 text-white rounded-xl font-semibold hover:from-purple-600 hover:to-pink-700 hover:scale-105 transition-all duration-300 shadow-lg shadow-purple-500/25"
                          >
                            Ayarla
                          </button>
                        </div>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          )}

          {activeTab === 'tercihler' && (
            <div className="space-y-8">
              <div className="bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-secondary)]/80 rounded-2xl overflow-hidden shadow-xl border border-[var(--border-primary)]/10 backdrop-blur-sm">
                <div className="p-8 border-b border-[var(--border-primary)]/10 bg-gradient-to-r from-[var(--accent)]/5 to-transparent">
                  <div className="flex items-center gap-4">
                    <div className="w-12 h-12 bg-[var(--accent)]/20 rounded-2xl flex items-center justify-center">
                      <svg className="w-6 h-6 text-[var(--accent)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M7 21a4 4 0 01-4-4V5a2 2 0 012-2h4a2 2 0 012 2v12a4 4 0 01-4 4zM21 5a2 2 0 00-2-2h-4a2 2 0 00-2 2v12a4 4 0 004 4h4a2 2 0 002-2V5z" />
                      </svg>
                    </div>
                    <div>
                      <h2 className="text-3xl font-bold text-[var(--text-primary)] mb-1">Renk Teması</h2>
                      <p className="text-[var(--text-secondary)] text-lg">Uygulamanın görünümünü kişiselleştirin</p>
                    </div>
                  </div>
                </div>
                
                <div className="p-8">
                  <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
                    {Object.entries(themes).map(([key, theme]) => (
                    <button
                      key={key}
                      onClick={() => changeTheme(key)}
                      className={`group relative p-6 rounded-2xl border-2 transition-all duration-300 hover:scale-[1.02] ${
                        currentTheme === key
                          ? 'border-[var(--accent)] bg-gradient-to-br from-[var(--accent)]/15 to-[var(--accent)]/5 shadow-xl shadow-[var(--accent)]/20'
                          : 'border-[var(--border-primary)]/20 hover:border-[var(--accent)]/50 hover:bg-[var(--bg-tertiary)]/30'
                      }`}
                    >
                      <div className="flex flex-col items-center text-center space-y-4">
                        <div className={`p-4 rounded-xl transition-all duration-300 ${
                          currentTheme === key 
                            ? 'bg-[var(--accent)]/20 text-[var(--accent)] scale-110' 
                            : 'bg-[var(--bg-tertiary)] text-[var(--text-secondary)] group-hover:scale-105'
                        }`}>
                          {theme.icon}
                        </div>
                        
                        <div className="space-y-2">
                          <h3 className={`text-lg font-bold transition-colors ${
                            currentTheme === key ? 'text-[var(--accent)]' : 'text-[var(--text-primary)]'
                          }`}>
                            {theme.name}
                          </h3>
                          
                          <p className="text-sm text-[var(--text-secondary)] leading-relaxed">
                            {theme.description}
                          </p>
                        </div>
                        
                        <div className="flex gap-2 justify-center">
                          {theme.colors.map((color, index) => (
                            <div
                              key={index}
                              className={`w-6 h-6 rounded-full border-2 transition-all duration-300 ${
                                currentTheme === key 
                                  ? 'border-white/40 scale-110' 
                                  : 'border-white/20 group-hover:scale-105'
                              }`}
                              style={{ backgroundColor: color }}
                            />
                          ))}
                        </div>
                      </div>

                      {currentTheme === key && (
                        <div className="absolute -top-2 -right-2 w-8 h-8 bg-[var(--accent)] rounded-full flex items-center justify-center shadow-lg">
                          <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 20 20">
                            <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" />
                          </svg>
                        </div>
                      )}
                    </button>
                    ))}
                  </div>
                  
                  <div className="mt-8 p-4 bg-[var(--bg-tertiary)]/30 rounded-xl border border-[var(--border-primary)]/10">
                    <div className="flex items-start gap-3">
                      <div className="w-8 h-8 bg-[var(--accent)]/20 rounded-lg flex items-center justify-center flex-shrink-0">
                        <svg className="w-4 h-4 text-[var(--accent)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                        </svg>
                      </div>
                      <div>
                        <h4 className="text-sm font-semibold text-[var(--text-primary)] mb-1">Seçili Tema</h4>
                        <p className="text-sm text-[var(--text-secondary)]">
                          <strong>{themes[currentTheme as keyof typeof themes]?.name}</strong> teması aktif.
                          Değişiklikler anında uygulanır ve otomatik olarak kaydedilir.
                        </p>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          )}

          {activeTab === 'bildirimler' && (
            <div className="space-y-8">
              <div className="bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-secondary)]/80 rounded-2xl overflow-hidden shadow-xl border border-[var(--border-primary)]/10 backdrop-blur-sm">
                <div className="p-8 border-b border-[var(--border-primary)]/10 bg-gradient-to-r from-blue-500/5 to-transparent">
                  <div className="flex items-center gap-4">
                    <div className="w-12 h-12 bg-blue-500/20 rounded-2xl flex items-center justify-center">
                      <svg className="w-6 h-6 text-blue-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 17h5l-5 5v-5zM4.828 4.828A4 4 0 015.5 4H9v1a3 3 0 006 0V4h3.5c.248 0 .494.036.736.103a3.5 3.5 0 011.789 1.789A4.002 4.002 0 0121 8v8a4 4 0 01-4 4H7a4 4 0 01-4-4V8a4 4 0 01.828-2.828z" />
                      </svg>
                    </div>
                    <div>
                      <h2 className="text-3xl font-bold text-[var(--text-primary)] mb-1">Bildirim Ayarları</h2>
                      <p className="text-[var(--text-secondary)] text-lg">Hangi bildirimleri almak istediğinizi seçin</p>
                    </div>
                  </div>
                </div>
                
                <div className="p-8">
                  <div className="grid gap-6">
                    {[
                      {
                        title: 'Yeni Bölüm Bildirimleri',
                        desc: 'Takip ettiğiniz serilerin yeni bölümleri için bildirim alın',
                        icon: '📚',
                        color: 'from-green-500/10 to-emerald-500/10',
                        borderColor: 'border-green-500/20'
                      },
                      {
                        title: 'Yorum Yanıtları',
                        desc: 'Yorumlarınıza yapılan yanıtlar için bildirim alın',
                        icon: '💬',
                        color: 'from-blue-500/10 to-cyan-500/10',
                        borderColor: 'border-blue-500/20'
                      },
                      {
                        title: 'Yeni Takipçiler',
                        desc: 'Biri sizi takip ettiğinde bildirim alın',
                        icon: '👥',
                        color: 'from-purple-500/10 to-pink-500/10',
                        borderColor: 'border-purple-500/20'
                      },
                      {
                        title: 'E-posta Güncellemeleri',
                        desc: 'Önemli güncellemeleri e-posta ile alın',
                        icon: '📧',
                        color: 'from-orange-500/10 to-red-500/10',
                        borderColor: 'border-orange-500/20'
                      }
                    ].map((item, index) => (
                      <div key={index} className={`group relative overflow-hidden bg-gradient-to-r ${item.color} border ${item.borderColor} rounded-2xl p-6 hover:shadow-lg transition-all duration-300 hover:scale-[1.02]`}>
                        <div className="absolute top-0 right-0 w-32 h-32 bg-gradient-to-br from-white/5 to-transparent rounded-full -translate-y-16 translate-x-16"></div>
                        <div className="relative z-10 flex items-center justify-between">
                          <div className="flex items-start gap-4">
                            <div className="w-12 h-12 bg-white/10 rounded-2xl flex items-center justify-center text-2xl group-hover:scale-110 transition-transform duration-300">
                              {item.icon}
                            </div>
                            <div>
                              <h3 className="text-xl font-bold text-[var(--text-primary)] mb-2">{item.title}</h3>
                              <p className="text-[var(--text-secondary)] leading-relaxed">{item.desc}</p>
                            </div>
                          </div>
                          <label className="relative inline-flex items-center cursor-pointer">
                            <input type="checkbox" defaultChecked className="sr-only peer" />
                            <div className="w-14 h-8 bg-gray-200 peer-focus:outline-none peer-focus:ring-4 peer-focus:ring-[var(--accent)]/20 rounded-full peer peer-checked:after:translate-x-6 peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-7 after:w-7 after:transition-all peer-checked:bg-[var(--accent)] shadow-lg"></div>
                          </label>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  )
}

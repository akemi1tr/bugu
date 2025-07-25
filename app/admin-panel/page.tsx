'use client'

import { useEffect, useState } from 'react'
import { useRouter } from 'next/navigation'
import { motion } from 'framer-motion'
import {
  BookOpen,
  Users,
  BarChart3,
  TrendingUp,
  Eye,
  Heart,
  MessageSquare,
  Calendar,
  Activity,
  Star,
  Zap,
  Shield,
  Megaphone,
  Mail
} from 'lucide-react'

interface Advertisement {
  id: string
  title: string
  imageUrl: string
  clickUrl: string
  position: 'home-left' | 'home-right'
  isActive: boolean
}

export default function AdminPanelPage() {
  const [isTransitioning, setIsTransitioning] = useState(true)
  const [showAdModal, setShowAdModal] = useState(false)
  const [advertisements, setAdvertisements] = useState<Advertisement[]>([
    {
      id: '1',
      title: 'Ana Sayfa Sol Reklam',
      imageUrl: '/placeholder-ad.jpg',
      clickUrl: 'https://example.com',
      position: 'home-left',
      isActive: true
    }
  ])
  const [newAd, setNewAd] = useState({
    title: '',
    imageUrl: '',
    clickUrl: '',
    position: 'home-left' as 'home-left' | 'home-right'
  })
  const [stats, setStats] = useState({
    totalSeries: 0,
    totalUsers: 0,
    totalViews: 0,
    totalLikes: 0,
    newUsersToday: 0,
    activeUsers: 0
  })
  const router = useRouter()

  const handleAddAd = () => {
    if (!newAd.title || !newAd.imageUrl || !newAd.clickUrl) return

    const advertisement: Advertisement = {
      id: Date.now().toString(),
      title: newAd.title,
      imageUrl: newAd.imageUrl,
      clickUrl: newAd.clickUrl,
      position: newAd.position,
      isActive: true
    }

    setAdvertisements([...advertisements, advertisement])
    setNewAd({ title: '', imageUrl: '', clickUrl: '', position: 'home-left' })
    setShowAdModal(false)
  }

  useEffect(() => {
   
    const timer = setTimeout(() => {
      setIsTransitioning(false)
 
      setStats({
        totalSeries: 156,
        totalUsers: 12847,
        totalViews: 2847392,
        totalLikes: 184729,
        newUsersToday: 47,
        activeUsers: 1284
      })
    }, 2000)

    return () => clearTimeout(timer)
  }, [router])

  
  if (isTransitioning) {
    return (
      <div className="min-h-screen bg-[var(--bg-primary)] flex items-center justify-center">
        <div className="text-center">
        
          <div className="relative mb-8">
            <div className="animate-spin rounded-full h-20 w-20 border-4 border-[var(--border-primary)] mx-auto"></div>
            <div className="animate-spin rounded-full h-20 w-20 border-t-4 border-[var(--accent)] absolute top-0 left-1/2 transform -translate-x-1/2"></div>
            <div className="absolute top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2">
              <Activity className="w-8 h-8 text-[var(--accent)] animate-pulse" />
            </div>
          </div>
          
          <h2 className="text-3xl font-bold text-[var(--text-primary)] mb-3">Admin Paneline Geçiş Yapılıyor</h2>
          <p className="text-[var(--text-secondary)] text-lg">Sistem hazırlanıyor, lütfen bekleyiniz...</p>
          
          {/* Loading progress bar */}
          <div className="mt-6 w-64 mx-auto">
            <div className="bg-[var(--bg-tertiary)] rounded-full h-2">
              <div className="bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] h-2 rounded-full animate-pulse" style={{width: '70%'}}></div>
            </div>
          </div>
        </div>
      </div>
    )
  }


  return (
    <div className="space-y-8">
      {/* Hoş geldin başlığı ve özet - Geliştirilmiş */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.6 }}
        className="relative bg-gradient-to-br from-[var(--bg-secondary)] via-[var(--bg-secondary)] to-[var(--bg-tertiary)] rounded-3xl p-8 border border-[var(--border-primary)]/50 overflow-hidden"
      >
        {/* Background Pattern */}
        <div className="absolute inset-0 opacity-5">
          <div className="absolute top-0 right-0 w-64 h-64 bg-[var(--accent)] rounded-full blur-3xl transform translate-x-32 -translate-y-32"></div>
          <div className="absolute bottom-0 left-0 w-48 h-48 bg-[var(--accent-hover)] rounded-full blur-3xl transform -translate-x-24 translate-y-24"></div>
        </div>
        
        <div className="relative flex items-center justify-between">
          <div>
            <motion.h1
              initial={{ opacity: 0, x: -20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
              className="text-4xl font-bold bg-gradient-to-r from-[var(--text-primary)] to-[var(--accent)] bg-clip-text text-transparent mb-3"
            >
              Admin Dashboard
            </motion.h1>
            <motion.p
              initial={{ opacity: 0, x: -20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.4 }}
              className="text-[var(--text-secondary)] text-lg"
            >
              Yönetim paneline hoş geldiniz! Sistem durumu ve istatistikler aşağıda.
            </motion.p>
          </div>
          <motion.div
            initial={{ opacity: 0, scale: 0.8, rotate: -10 }}
            animate={{ opacity: 1, scale: 1, rotate: 0 }}
            transition={{ duration: 0.8, delay: 0.3, type: "spring", stiffness: 100 }}
            className="hidden md:block"
          >
            <div className="relative">
              <div className="w-24 h-24 bg-gradient-to-br from-[var(--accent)] to-[var(--accent-hover)] rounded-2xl flex items-center justify-center shadow-2xl">
                <BarChart3 className="w-12 h-12 text-white" />
              </div>
              {/* Pulse Effect */}
              <motion.div
                animate={{ scale: [1, 1.1, 1], opacity: [0.5, 0.8, 0.5] }}
                transition={{ duration: 2, repeat: Infinity, ease: "easeInOut" }}
                className="absolute inset-0 w-24 h-24 bg-[var(--accent)]/30 rounded-2xl"
              />
            </div>
          </motion.div>
        </div>
      </motion.div>

      {/* İstatistik kartları - Geliştirilmiş */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-6">
        {/* Toplam Seri Sayısı */}
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.1 }}
          className="relative bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-tertiary)] rounded-2xl p-6 border border-[var(--border-primary)]/50 hover:border-blue-400/50 transition-all duration-300 group overflow-hidden"
        >
          <div className="absolute top-0 right-0 w-20 h-20 bg-blue-400/10 rounded-full blur-xl"></div>
          <div className="relative">
            <div className="flex items-center justify-between mb-4">
              <div className="p-3 bg-gradient-to-br from-blue-400/20 to-blue-500/20 rounded-xl group-hover:from-blue-400/30 group-hover:to-blue-500/30 transition-all duration-300">
                <BookOpen className="w-6 h-6 text-blue-400" />
              </div>
              <span className="text-xs text-blue-400 font-medium tracking-wider">TOPLAM</span>
            </div>
            <div className="space-y-1">
              <motion.div
                initial={{ opacity: 0, scale: 0.5 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.8, delay: 0.3 }}
                className="text-3xl font-bold text-[var(--text-primary)]"
              >
                {stats.totalSeries.toLocaleString()}
              </motion.div>
              <div className="text-sm text-[var(--text-secondary)]">Aktif Seri</div>
            </div>
          </div>
        </motion.div>

        {/* Toplam Kullanıcı */}
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.2 }}
          className="relative bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-tertiary)] rounded-2xl p-6 border border-[var(--border-primary)]/50 hover:border-green-400/50 transition-all duration-300 group overflow-hidden"
        >
          <div className="absolute top-0 right-0 w-20 h-20 bg-green-400/10 rounded-full blur-xl"></div>
          <div className="relative">
            <div className="flex items-center justify-between mb-4">
              <div className="p-3 bg-gradient-to-br from-green-400/20 to-green-500/20 rounded-xl group-hover:from-green-400/30 group-hover:to-green-500/30 transition-all duration-300">
                <Users className="w-6 h-6 text-green-400" />
              </div>
              <span className="text-xs text-green-400 font-medium tracking-wider">KULLANICI</span>
            </div>
            <div className="space-y-1">
              <motion.div
                initial={{ opacity: 0, scale: 0.5 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.8, delay: 0.4 }}
                className="text-3xl font-bold text-[var(--text-primary)]"
              >
                {stats.totalUsers.toLocaleString()}
              </motion.div>
              <div className="text-sm text-[var(--text-secondary)]">Kayıtlı Üye</div>
            </div>
          </div>
        </motion.div>

        {/* Toplam Görüntülenme */}
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.3 }}
          className="relative bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-tertiary)] rounded-2xl p-6 border border-[var(--border-primary)]/50 hover:border-purple-400/50 transition-all duration-300 group overflow-hidden"
        >
          <div className="absolute top-0 right-0 w-20 h-20 bg-purple-400/10 rounded-full blur-xl"></div>
          <div className="relative">
            <div className="flex items-center justify-between mb-4">
              <div className="p-3 bg-gradient-to-br from-purple-400/20 to-purple-500/20 rounded-xl group-hover:from-purple-400/30 group-hover:to-purple-500/30 transition-all duration-300">
                <Eye className="w-6 h-6 text-purple-400" />
              </div>
              <span className="text-xs text-purple-400 font-medium tracking-wider">GÖRÜNTÜLENME</span>
            </div>
            <div className="space-y-1">
              <motion.div
                initial={{ opacity: 0, scale: 0.5 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.8, delay: 0.5 }}
                className="text-3xl font-bold text-[var(--text-primary)]"
              >
                {(stats.totalViews / 1000000).toFixed(1)}M
              </motion.div>
              <div className="text-sm text-[var(--text-secondary)]">Toplam İzlenme</div>
            </div>
          </div>
        </motion.div>

        {/* Toplam Beğeni */}
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, delay: 0.4 }}
          className="relative bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-tertiary)] rounded-2xl p-6 border border-[var(--border-primary)]/50 hover:border-red-400/50 transition-all duration-300 group overflow-hidden"
        >
          <div className="absolute top-0 right-0 w-20 h-20 bg-red-400/10 rounded-full blur-xl"></div>
          <div className="relative">
            <div className="flex items-center justify-between mb-4">
              <div className="p-3 bg-gradient-to-br from-red-400/20 to-red-500/20 rounded-xl group-hover:from-red-400/30 group-hover:to-red-500/30 transition-all duration-300">
                <Heart className="w-6 h-6 text-red-400" />
              </div>
              <span className="text-xs text-red-400 font-medium tracking-wider">BEĞENİ</span>
            </div>
            <div className="space-y-1">
              <motion.div
                initial={{ opacity: 0, scale: 0.5 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.8, delay: 0.6 }}
                className="text-3xl font-bold text-[var(--text-primary)]"
              >
                {(stats.totalLikes / 1000).toFixed(0)}K
              </motion.div>
              <div className="text-sm text-[var(--text-secondary)]">Toplam Beğeni</div>
            </div>
          </div>
        </motion.div>
      </div>

      {/* Alt kısım - Geliştirilmiş */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
        {/* Günlük Aktivite */}
        <motion.div
          initial={{ opacity: 0, x: -20 }}
          animate={{ opacity: 1, x: 0 }}
          transition={{ duration: 0.6, delay: 0.5 }}
          className="relative bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-tertiary)] rounded-2xl p-6 border border-[var(--border-primary)]/50 overflow-hidden"
        >
          <div className="absolute top-0 right-0 w-32 h-32 bg-[var(--accent)]/5 rounded-full blur-2xl"></div>
          <div className="relative">
            <div className="flex items-center gap-3 mb-6">
              <div className="p-3 bg-gradient-to-br from-[var(--accent)] to-[var(--accent-hover)] rounded-xl shadow-lg">
                <TrendingUp className="w-5 h-5 text-white" />
              </div>
              <h3 className="text-xl font-bold text-[var(--text-primary)]">Günlük Aktivite</h3>
            </div>
            
            <div className="space-y-4">
              <motion.div
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.5, delay: 0.7 }}
                className="relative flex items-center justify-between p-4 bg-gradient-to-r from-[var(--bg-tertiary)] to-[var(--bg-quaternary)] rounded-xl border border-[var(--border-primary)]/30 group hover:border-blue-400/30 transition-all duration-300"
              >
                <div className="flex items-center gap-3">
                  <div className="p-2 bg-blue-400/20 rounded-lg">
                    <Calendar className="w-5 h-5 text-blue-400" />
                  </div>
                  <span className="text-[var(--text-primary)] font-medium">Bugün Yeni Üyeler</span>
                </div>
                <motion.span
                  initial={{ opacity: 0, scale: 0.5 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.8, delay: 0.8 }}
                  className="text-2xl font-bold text-blue-400"
                >
                  +{stats.newUsersToday}
                </motion.span>
              </motion.div>
              
              <motion.div
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.5, delay: 0.8 }}
                className="relative flex items-center justify-between p-4 bg-gradient-to-r from-[var(--bg-tertiary)] to-[var(--bg-quaternary)] rounded-xl border border-[var(--border-primary)]/30 group hover:border-green-400/30 transition-all duration-300"
              >
                <div className="flex items-center gap-3">
                  <div className="p-2 bg-green-400/20 rounded-lg">
                    <Activity className="w-5 h-5 text-green-400" />
                  </div>
                  <span className="text-[var(--text-primary)] font-medium">Aktif Kullanıcılar</span>
                </div>
                <motion.span
                  initial={{ opacity: 0, scale: 0.5 }}
                  animate={{ opacity: 1, scale: 1 }}
                  transition={{ duration: 0.8, delay: 0.9 }}
                  className="text-2xl font-bold text-green-400"
                >
                  {stats.activeUsers.toLocaleString()}
                </motion.span>
              </motion.div>
            </div>
          </div>
        </motion.div>

        {/* Hızlı Erişim Menüsü */}
        <motion.div
          initial={{ opacity: 0, x: 20 }}
          animate={{ opacity: 1, x: 0 }}
          transition={{ duration: 0.6, delay: 0.6 }}
          className="relative bg-gradient-to-br from-[var(--bg-secondary)] to-[var(--bg-tertiary)] rounded-2xl p-6 border border-[var(--border-primary)]/50 overflow-hidden"
        >
          <div className="absolute top-0 left-0 w-32 h-32 bg-[var(--accent)]/5 rounded-full blur-2xl"></div>
          <div className="relative">
            <div className="flex items-center gap-3 mb-6">
              <div className="p-3 bg-gradient-to-br from-[var(--accent)] to-[var(--accent-hover)] rounded-xl shadow-lg">
                <Star className="w-5 h-5 text-white" />
              </div>
              <h3 className="text-xl font-bold text-[var(--text-primary)]">Hızlı Erişim</h3>
            </div>
            
            <div className="grid grid-cols-2 gap-3">
              <motion.button
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.5, delay: 0.7 }}
                onClick={() => setShowAdModal(true)}
                className="p-4 bg-gradient-to-br from-[var(--bg-tertiary)] to-[var(--bg-quaternary)] rounded-xl border border-[var(--border-primary)]/30 hover:border-orange-400/50 transition-all duration-300 group text-left relative overflow-hidden"
              >
                <div className="absolute top-0 right-0 w-16 h-16 bg-orange-400/5 rounded-full blur-xl"></div>
                <div className="relative">
                  <Megaphone className="w-6 h-6 text-orange-400 mb-2 group-hover:scale-110 transition-transform duration-300" />
                  <div className="text-[var(--text-primary)] font-medium">Reklam Yönetimi</div>
                  <div className="text-xs text-[var(--text-secondary)]">Banner yönetimi</div>
                </div>
              </motion.button>
              <motion.button
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.5, delay: 0.8 }}
                onClick={() => router.push('/admin-panel/seriler')}
                className="p-4 bg-gradient-to-br from-[var(--bg-tertiary)] to-[var(--bg-quaternary)] rounded-xl border border-[var(--border-primary)]/30 hover:border-blue-400/50 transition-all duration-300 group text-left relative overflow-hidden"
              >
                <div className="absolute top-0 right-0 w-16 h-16 bg-blue-400/5 rounded-full blur-xl"></div>
                <div className="relative">
                  <BookOpen className="w-6 h-6 text-blue-400 mb-2 group-hover:scale-110 transition-transform duration-300" />
                  <div className="text-[var(--text-primary)] font-medium">Seri Yönetimi</div>
                  <div className="text-xs text-[var(--text-secondary)]">Serileri düzenle</div>
                </div>
              </motion.button>
              
              <motion.button
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.5, delay: 0.9 }}
                onClick={() => router.push('/admin-panel/kullanicilar')}
                className="p-4 bg-gradient-to-br from-[var(--bg-tertiary)] to-[var(--bg-quaternary)] rounded-xl border border-[var(--border-primary)]/30 hover:border-green-400/50 transition-all duration-300 group text-left relative overflow-hidden"
              >
                <div className="absolute top-0 right-0 w-16 h-16 bg-green-400/5 rounded-full blur-xl"></div>
                <div className="relative">
                  <Users className="w-6 h-6 text-green-400 mb-2 group-hover:scale-110 transition-transform duration-300" />
                  <div className="text-[var(--text-primary)] font-medium">Kullanıcılar</div>
                  <div className="text-xs text-[var(--text-secondary)]">Üye yönetimi</div>
                </div>
              </motion.button>
              
              <motion.button
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.5, delay: 1.0 }}
                onClick={() => router.push('/admin-panel/istatistikler')}
                className="p-4 bg-gradient-to-br from-[var(--bg-tertiary)] to-[var(--bg-quaternary)] rounded-xl border border-[var(--border-primary)]/30 hover:border-purple-400/50 transition-all duration-300 group text-left relative overflow-hidden"
              >
                <div className="absolute top-0 right-0 w-16 h-16 bg-purple-400/5 rounded-full blur-xl"></div>
                <div className="relative">
                  <BarChart3 className="w-6 h-6 text-purple-400 mb-2 group-hover:scale-110 transition-transform duration-300" />
                  <div className="text-[var(--text-primary)] font-medium">İstatistikler</div>
                  <div className="text-xs text-[var(--text-secondary)]">Detaylı analiz</div>
                </div>
              </motion.button>
              
              <motion.button
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.5, delay: 1.1 }}
                onClick={() => router.push('/admin-panel/iletisim')}
                className="p-4 bg-gradient-to-br from-[var(--bg-tertiary)] to-[var(--bg-quaternary)] rounded-xl border border-[var(--border-primary)]/30 hover:border-cyan-400/50 transition-all duration-300 group text-left relative overflow-hidden"
              >
                <div className="absolute top-0 right-0 w-16 h-16 bg-cyan-400/5 rounded-full blur-xl"></div>
                <div className="relative">
                  <Mail className="w-6 h-6 text-cyan-400 mb-2 group-hover:scale-110 transition-transform duration-300" />
                  <div className="text-[var(--text-primary)] font-medium">İletişim</div>
                  <div className="text-xs text-[var(--text-secondary)]">Mesaj yönetimi</div>
                </div>
              </motion.button>

              <motion.button
                initial={{ opacity: 0, scale: 0.9 }}
                animate={{ opacity: 1, scale: 1 }}
                transition={{ duration: 0.5, delay: 1.2 }}
                onClick={() => router.push('/admin-panel/sikayetler')}
                className="p-4 bg-gradient-to-br from-[var(--bg-tertiary)] to-[var(--bg-quaternary)] rounded-xl border border-[var(--border-primary)]/30 hover:border-red-400/50 transition-all duration-300 group text-left relative overflow-hidden"
              >
                <div className="absolute top-0 right-0 w-16 h-16 bg-red-400/5 rounded-full blur-xl"></div>
                <div className="relative">
                  <MessageSquare className="w-6 h-6 text-red-400 mb-2 group-hover:scale-110 transition-transform duration-300" />
                  <div className="text-[var(--text-primary)] font-medium">Şikayetler</div>
                  <div className="text-xs text-[var(--text-secondary)]">Geri bildirimler</div>
                </div>
              </motion.button>
            </div>
          </div>
        </motion.div>
      </div>

      {/* Reklam Yönetimi Modal */}
      {showAdModal && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm z-50 flex items-center justify-center p-4">
          <motion.div
            initial={{ opacity: 0, scale: 0.9 }}
            animate={{ opacity: 1, scale: 1 }}
            className="bg-[var(--bg-secondary)] rounded-2xl p-6 w-full max-w-4xl border border-[var(--border-primary)]/30 shadow-2xl max-h-[90vh] overflow-y-auto"
          >
            <div className="flex items-center justify-between mb-6">
              <h2 className="text-2xl font-bold text-[var(--text-primary)]">Reklam Yönetimi</h2>
              <button
                onClick={() => setShowAdModal(false)}
                className="p-2 hover:bg-[var(--bg-tertiary)] rounded-xl transition-colors"
              >
                <span className="text-2xl text-[var(--text-secondary)]">×</span>
              </button>
            </div>

            <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
              {/* Mevcut Reklamlar */}
              <div>
                <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Mevcut Reklamlar</h3>
                <div className="space-y-4">
                  {advertisements.map((ad) => (
                    <div
                      key={ad.id}
                      className="bg-[var(--bg-tertiary)] rounded-xl p-4 border border-[var(--border-primary)]/30"
                    >
                      <div className="flex items-start justify-between mb-3">
                        <h4 className="font-medium text-[var(--text-primary)]">{ad.title}</h4>
                        <div className={`px-2 py-1 rounded-lg text-xs font-medium ${
                          ad.isActive
                            ? 'bg-green-500/20 text-green-400'
                            : 'bg-red-500/20 text-red-400'
                        }`}>
                          {ad.isActive ? 'Aktif' : 'Pasif'}
                        </div>
                      </div>
                      <div className="aspect-video bg-[var(--bg-quaternary)] rounded-lg overflow-hidden mb-3">
                        <img
                          src={ad.imageUrl}
                          alt={ad.title}
                          className="w-full h-full object-cover"
                        />
                      </div>
                      <p className="text-sm text-[var(--text-secondary)] truncate">{ad.clickUrl}</p>
                      <p className="text-xs text-[var(--text-passive)] mt-1">
                        Konum: {ad.position === 'home-left' ? 'Ana Sayfa - Sol' : 'Ana Sayfa - Sağ'}
                      </p>
                    </div>
                  ))}
                </div>
              </div>

              {/* Yeni Reklam Ekle */}
              <div>
                <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Yeni Reklam Ekle</h3>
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

                  <button
                    onClick={handleAddAd}
                    className="w-full px-4 py-3 bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] text-white rounded-xl hover:shadow-lg transition-all duration-300"
                  >
                    Reklam Ekle
                  </button>
                </div>
              </div>
            </div>
          </motion.div>
        </div>
      )}
    </div>
  )
}
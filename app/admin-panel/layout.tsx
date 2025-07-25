'use client'

import { useState, useEffect } from 'react'
import Link from 'next/link'
import { usePathname } from 'next/navigation'
import { motion, AnimatePresence } from 'framer-motion'
import {
  LayoutDashboard,
  BookOpen,
  Megaphone,
  Users,
  MessageSquareWarning,
  UserPlus,
  BarChart3,
  Menu,
  X,
  ArrowLeft,
  Bell,
  Shield,
  Zap,
  Tags,
  Mail
} from 'lucide-react'

interface AdminLayoutProps {
  children: React.ReactNode
}

export default function AdminLayout({ children }: AdminLayoutProps) {
  const [sidebarOpen, setSidebarOpen] = useState(false)
  const [isLoading, setIsLoading] = useState(true)
  const pathname = usePathname()

  useEffect(() => {
    const savedTheme = localStorage.getItem('wikie-theme') || 'blackpink'
    document.body.className = `theme-${savedTheme}`
    
   
    const timer = setTimeout(() => {
      setIsLoading(false)
    }, 3000)
    
    return () => clearTimeout(timer)
  }, [])

  const menuItems = [
    {
      name: 'Serileri Yönet',
      href: '/admin-panel/seriler',
      icon: BookOpen,
      description: 'Seri ekleme, düzenleme ve silme işlemleri'
    },
    {
      name: 'Kategorileri Yönet',
      href: '/admin-panel/kategoriler',
      icon: Tags,
      description: 'Kategori ekleme, düzenleme ve silme işlemleri'
    },
    {
      name: 'Reklam Yönet',
      href: '/admin-panel/ads',
      icon: Megaphone,
      description: 'Reklam bannerları ve AdBanner bileşeni kontrolü'
    },
    {
      name: 'Kullanıcıları Yönet',
      href: '/admin-panel/kullanicilar',
      icon: Users,
      description: 'Kullanıcı hesapları ve yetkilendirme'
    },
    {
      name: 'İletişim',
      href: '/admin-panel/iletisim',
      icon: Mail,
      description: 'Kullanıcılardan gelen mesajları görüntüleyin'
    },
    {
      name: 'Şikayetler',
      href: '/admin-panel/sikayetler',
      icon: MessageSquareWarning,
      description: 'Kullanıcı şikayetleri ve geri bildirimler'
    },
    {
      name: 'İstatistikler',
      href: '/admin-panel/istatistikler',
      icon: BarChart3,
      description: 'Site istatistikleri ve analitik veriler'
    }
  ]

  const AdminLoadingScreen = () => (
    <motion.div
      initial={{ opacity: 1 }}
      exit={{ opacity: 0 }}
      transition={{ duration: 0.8, ease: "easeInOut" }}
      className="fixed inset-0 bg-gradient-to-br from-[var(--bg-primary)] via-[var(--bg-secondary)] to-[var(--bg-primary)] flex items-center justify-center z-[9999]"
    >
      <div className="text-center">
        {/* Admin Icon with Animation */}
        <motion.div
          initial={{ scale: 0, rotate: -180 }}
          animate={{ scale: 1, rotate: 0 }}
          transition={{ duration: 1.2, type: "spring", stiffness: 100 }}
          className="relative mb-8"
        >
          <div className="w-24 h-24 bg-gradient-to-br from-[var(--accent)] to-[var(--accent-hover)] rounded-2xl flex items-center justify-center mx-auto shadow-2xl">
            <Shield className="w-12 h-12 text-white" />
          </div>
          
          {/* Pulse Effect */}
          <motion.div
            animate={{ scale: [1, 1.2, 1], opacity: [0.5, 0.8, 0.5] }}
            transition={{ duration: 2, repeat: Infinity, ease: "easeInOut" }}
            className="absolute inset-0 w-24 h-24 bg-[var(--accent)]/30 rounded-2xl mx-auto"
          />
          
        </motion.div>

        {/* Title Animation */}
        <motion.h1
          initial={{ opacity: 0, y: 30 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.8, delay: 0.5 }}
          className="text-3xl font-bold text-[var(--text-primary)] mb-4"
        >
          Admin Paneline Geçiş Yapılıyor
        </motion.h1>

        {/* Subtitle Animation */}
        <motion.p
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.8, delay: 0.8 }}
          className="text-[var(--text-secondary)] mb-8"
        >
          Sistem hazırlanıyor, lütfen bekleyiniz...
        </motion.p>


        {/* Progress Bar */}
        <motion.div
          initial={{ width: 0 }}
          animate={{ width: "100%" }}
          transition={{ duration: 2.5, delay: 0.5, ease: "easeInOut" }}
          className="w-64 h-1 bg-[var(--accent)] rounded-full mx-auto relative overflow-hidden"
        >
          <motion.div
            animate={{ x: ["-100%", "100%"] }}
            transition={{ duration: 1.5, repeat: Infinity, ease: "easeInOut" }}
            className="absolute inset-0 bg-gradient-to-r from-transparent via-white/50 to-transparent"
          />
        </motion.div>

        {/* Loading Dots */}
        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          transition={{ delay: 1.5 }}
          className="flex justify-center gap-2 mt-6"
        >
          {[0, 1, 2].map((i) => (
            <motion.div
              key={i}
              animate={{ y: [0, -10, 0] }}
              transition={{
                duration: 0.8,
                repeat: Infinity,
                delay: i * 0.2,
                ease: "easeInOut"
              }}
              className="w-2 h-2 bg-[var(--accent)] rounded-full"
            />
          ))}
        </motion.div>

        {/* Security Badge */}
        <motion.div
          initial={{ opacity: 0, scale: 0.8 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ duration: 0.6, delay: 2 }}
          className="flex items-center justify-center gap-2 mt-8 text-[var(--text-passive)] text-sm"
        >
          <Zap className="w-4 h-4 text-[var(--accent)]" />
          <span>Güvenli Bağlantı Kuruldu</span>
        </motion.div>
      </div>
    </motion.div>
  )

  return (
    <>
      <AnimatePresence>
        {isLoading && <AdminLoadingScreen />}
      </AnimatePresence>
      
      <motion.div
        initial={{ opacity: 0 }}
        animate={{ opacity: isLoading ? 0 : 1 }}
        transition={{ duration: 0.5, delay: isLoading ? 0 : 0.3 }}
        className="min-h-screen bg-[var(--bg-primary)] text-[var(--text-primary)]"
      >
        <div className="flex h-screen">
          <div className={`fixed inset-y-0 left-0 z-50 w-80 bg-gradient-to-b from-[var(--bg-secondary)] to-[var(--bg-primary)] shadow-2xl transform ${sidebarOpen ? 'translate-x-0' : '-translate-x-full'} transition-all duration-300 ease-in-out lg:translate-x-0 lg:static lg:inset-0 lg:flex-shrink-0 lg:z-40`}>
            <div className="flex items-center justify-between h-20 px-6 border-b border-[var(--border-primary)]/30 bg-[var(--bg-secondary)]/50 backdrop-blur-md">
              <div className="flex items-center gap-3">
                <div className="p-3 bg-gradient-to-br from-[var(--accent)] to-[var(--accent-hover)] rounded-2xl shadow-lg">
                  <LayoutDashboard className="w-6 h-6 text-white" />
                </div>
                <div>
                  <h1 className="text-xl font-bold text-[var(--text-primary)] bg-gradient-to-r from-[var(--text-primary)] to-[var(--accent)] bg-clip-text text-transparent">Admin Panel</h1>
                  <p className="text-xs text-[var(--text-passive)]">Yönetim Merkezi</p>
                </div>
              </div>
              <button
                onClick={() => setSidebarOpen(false)}
                className="lg:hidden text-[var(--text-passive)] hover:text-[var(--text-primary)] p-2 hover:bg-[var(--bg-tertiary)] rounded-xl transition-all duration-200"
              >
                <X className="w-5 h-5" />
              </button>
            </div>
            
            <nav className="mt-6 px-4 space-y-3 overflow-y-auto h-[calc(100vh-8rem)]">
              <Link
                href="/"
                className="flex items-center gap-3 px-4 py-3 mb-6 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)]/50 rounded-2xl transition-all duration-300 border border-[var(--border-primary)]/30 hover:border-[var(--accent)]/50 group backdrop-blur-sm hover:shadow-lg hover:shadow-[var(--accent)]/10"
              >
                <div className="p-2 bg-[var(--bg-tertiary)]/50 rounded-xl group-hover:bg-[var(--accent)]/20 transition-all duration-300">
                  <ArrowLeft className="w-5 h-5 group-hover:transform group-hover:-translate-x-1 transition-transform duration-200" />
                </div>
                <span className="font-medium">Ana Siteye Dön</span>
              </Link>
              
              <div className="px-4 py-3">
                <h3 className="text-xs font-bold text-[var(--text-passive)] uppercase tracking-wider flex items-center gap-2">
                  <div className="w-2 h-2 bg-[var(--accent)] rounded-full"></div>
                  Yönetim Araçları
                </h3>
              </div>
              
              <div className="space-y-2">
                {menuItems.map((item) => {
                  const Icon = item.icon
                  const isActive = pathname === item.href
                  
                  return (
                    <Link
                      key={item.href}
                      href={item.href}
                      className={`group flex items-center gap-4 px-4 py-4 rounded-2xl transition-all duration-300 relative overflow-hidden ${
                        isActive
                          ? 'bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] text-white shadow-xl shadow-[var(--accent)]/25'
                          : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)]/50 border border-transparent hover:border-[var(--accent)]/30 hover:shadow-lg hover:shadow-[var(--accent)]/10'
                      }`}
                    >
                      {isActive && (
                        <div className="absolute left-0 top-0 bottom-0 w-1 bg-white rounded-r-full shadow-lg"></div>
                      )}
                      
                      <div className={`p-3 rounded-xl transition-all duration-300 ${
                        isActive
                          ? 'bg-white/20 shadow-lg'
                          : 'bg-[var(--bg-tertiary)]/30 group-hover:bg-[var(--accent)]/20 group-hover:shadow-md'
                      }`}>
                        <Icon className="w-5 h-5" />
                      </div>
                      
                      <div className="flex-1 min-w-0">
                        <div className="font-semibold truncate text-sm">{item.name}</div>
                        <div className={`text-xs truncate mt-1 ${
                          isActive ? 'text-white/80' : 'text-[var(--text-passive)]'
                        }`}>{item.description}</div>
                      </div>
                      
                      <div className={`transition-all duration-300 ${
                        isActive ? 'opacity-100' : 'opacity-0 group-hover:opacity-100'
                      }`}>
                        <div className={`w-3 h-3 rounded-full ${
                          isActive ? 'bg-white shadow-lg' : 'bg-[var(--accent)]'
                        }`}></div>
                      </div>
                    </Link>
                  )
                })}
              </div>
            </nav>
          </div>

          <div className="flex-1 flex flex-col h-screen">
            <header className="sticky top-0 z-30 bg-[var(--bg-primary)]/80 backdrop-blur-md border-b border-[var(--border-primary)]/30 h-20 flex items-center justify-between px-6 shadow-lg">
              <div className="flex items-center gap-4">
                <button
                  onClick={() => setSidebarOpen(true)}
                  className="lg:hidden text-[var(--text-passive)] hover:text-[var(--text-primary)] p-2 hover:bg-[var(--bg-secondary)] rounded-xl transition-all duration-200"
                >
                  <Menu className="w-6 h-6" />
                </button>
                
                <div className="hidden md:flex items-center gap-2 text-sm">
                  <span className="text-[var(--text-passive)]">Admin Panel</span>
                  <span className="text-[var(--text-passive)]">/</span>
                  <span className="text-[var(--text-primary)] font-semibold">
                    {menuItems.find(item => item.href === pathname)?.name || 'Dashboard'}
                  </span>
                </div>
              </div>
              
              <div className="flex items-center gap-3">
              </div>
            </header>

            <main className="flex-1 p-6 bg-[var(--bg-primary)] overflow-y-auto pb-32">
              <div className="max-w-7xl mx-auto">
                {children}
              </div>
            </main>
          </div>
        </div>

        {sidebarOpen && (
          <div
            className="fixed inset-0 bg-black/60 backdrop-blur-sm z-40 lg:hidden transition-all duration-300"
            onClick={() => setSidebarOpen(false)}
          />
        )}
      </motion.div>
    </>
  )
}
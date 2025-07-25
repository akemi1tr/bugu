'use client'

import Link from 'next/link'
import { useState, useEffect } from 'react'
import SearchModal from './SearchModal'
import { useRouter } from 'next/navigation'
import { getStoredAuth, logout, User } from '@/lib/auth'

export default function Header() {
  const [showProfileMenu, setShowProfileMenu] = useState(false)
  const [showNotifications, setShowNotifications] = useState(false)
  const [isSearchModalOpen, setIsSearchModalOpen] = useState(false)
  const [user, setUser] = useState<User | null>(null)
  const [notifications, setNotifications] = useState([
    {
      id: 1,
      title: "Solo Leveling",
      message: "Yeni bölüm yayınlandı - Bölüm 181", 
      time: "2 dakika önce",
      type: "chapter",
      read: false
    },
    {
      id: 2,
      title: "One Piece", 
      message: "Yeni bölüm yayınlandı - Bölüm 1090",
      time: "1 saat önce",
      type: "chapter",
      read: false
    },
    {
      id: 3,
      title: "Sistem Güncellemesi",
      message: "Yeni özellikler eklendi!",
      time: "3 saat önce", 
      type: "system",
      read: true
    }
  ])
  const router = useRouter()

  useEffect(() => {
    const auth = getStoredAuth()
    if (auth) {
      setUser(auth.user)
    }

 
    const handleStorageChange = (e: StorageEvent) => {
      if (e.key === 'wikie_auth') {
        const newAuth = getStoredAuth()
        setUser(newAuth?.user || null)
      }
    }

    window.addEventListener('storage', handleStorageChange)
    
  
    const interval = setInterval(() => {
      const currentAuth = getStoredAuth()
      const storedUser = currentAuth?.user
      setUser(prevUser => {
        if (storedUser?.username !== prevUser?.username) {
          return storedUser || null
        }
        return prevUser
      })
    }, 1000)

    return () => {
      window.removeEventListener('storage', handleStorageChange)
      clearInterval(interval)
    }
  }, [])

  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      const target = event.target as Element
      if (!target.closest('.profile-menu-container')) {
        setShowProfileMenu(false)
      }
      if (!target.closest('.notifications-container')) {
        setShowNotifications(false)
      }
    }

    document.addEventListener('click', handleClickOutside)
    return () => {
      document.removeEventListener('click', handleClickOutside)
    }
  }, [])

  const handleProfileMenuToggle = () => {
    setShowProfileMenu(!showProfileMenu)
  }

  const handleNotificationsToggle = () => {
    setShowNotifications(!showNotifications)
  }

  const markAsRead = (id: number) => {
    setNotifications(notifications.map(notif => 
      notif.id === id ? { ...notif, read: true } : notif
    ))
  }

  const markAllAsRead = () => {
    setNotifications(notifications.map(notif => ({ ...notif, read: true })))
  }

  const unreadCount = notifications.filter(n => !n.read).length

  const handleLogout = () => {
    logout()
    setUser(null)
    setShowProfileMenu(false)
    router.push('/')
  }

  const handleLogin = () => {
    router.push('/login')
  }

  return (
    <>
      <header className="bg-[var(--bg-primary)]/95 backdrop-blur-xl border-b border-[var(--border-primary)]/20 sticky top-0 z-[100]">
        <div className="container mx-auto px-4 lg:px-6">
          <div className="flex items-center justify-between h-16">
            <Link href="/" className="flex items-center space-x-3">
              <div className="w-12 h-12 rounded-xl flex items-center justify-center shadow-lg overflow-hidden">
                <img src="/logo.png" alt="Wikie Logo" className="w-full h-full object-cover" />
              </div>
              <span className="text-xl lg:text-2xl font-bold text-[var(--text-primary)]">
                Wikie<sup className="text-xs font-normal opacity-80">v1</sup>
              </span>
            </Link>

            <div className="flex items-center space-x-2 sm:space-x-4">
              
              <div className="hidden lg:flex items-center space-x-2">
                <button
                  onClick={() => setIsSearchModalOpen(true)}
                  className="flex items-center space-x-2 text-[var(--text-primary)]/80 hover:text-[var(--text-primary)] transition-all duration-200 px-4 py-2 rounded-xl hover:bg-[var(--bg-secondary)]/70 group"
                >
                  <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="w-5 h-5 group-hover:scale-110 transition-transform">
                    <path d="m21 21-4.34-4.34"/>
                    <circle cx="11" cy="11" r="8"/>
                  </svg>
                  <span className="text-sm font-medium">Arama</span>
                </button>
                <Link href="/series" className="flex items-center space-x-2 text-[var(--text-primary)]/80 hover:text-[var(--text-primary)] transition-all duration-200 px-4 py-2 rounded-xl hover:bg-[var(--bg-secondary)]/70 group">
                  <svg className="w-5 h-5 group-hover:scale-110 transition-transform" fill="currentColor" viewBox="0 0 24 24">
                    <path d="M9 3v15.5l3-2.25 3 2.25V3H9zm1 2h4v11l-2-1.5L10 16V5z"/>
                    <path d="M4 6H2v14c0 1.1.9 2 2 2h14v-2H4V6zm16-4H8c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2z" opacity="0.3"/>
                  </svg>
                  <span className="text-sm font-medium">Seriler</span>
                </Link>


                <Link href="/contact" className="flex items-center space-x-2 text-[var(--text-primary)]/80 hover:text-[var(--text-primary)] transition-all duration-200 px-4 py-2 rounded-xl hover:bg-[var(--bg-secondary)]/70 group">
                  <svg className="w-5 h-5 group-hover:scale-110 transition-transform" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth="2" d="M3 8l7.89 5.26a2 2 0 002.22 0L21 8M5 19h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />
                  </svg>
                  <span className="text-sm font-medium">İletişim</span>
                </Link>
              </div>

              

              {user && (
                <div className="relative notifications-container">
                  <button
                    onClick={handleNotificationsToggle}
                    className="relative p-2.5 text-[var(--text-primary)]/80 hover:text-[var(--text-primary)] hover:bg-[var(--bg-secondary)]/70 rounded-xl transition-all duration-200 group"
                  >
                    <svg className="w-6 h-6 group-hover:scale-110 transition-transform" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 17h5l-1.405-1.405A2.032 2.032 0 0118 14.158V11a6.002 6.002 0 00-4-5.659V5a2 2 0 10-4 0v.341C7.67 6.165 6 8.388 6 11v3.159c0 .538-.214 1.055-.595 1.436L4 17h5m6 0v1a3 3 0 11-6 0v-1m6 0H9" />
                    </svg>
                    {unreadCount > 0 && (
                      <div className="absolute -top-1 -right-1 w-5 h-5 bg-red-500 rounded-full flex items-center justify-center animate-pulse">
                        <span className="text-white text-xs font-bold">{unreadCount}</span>
                      </div>
                    )}
                  </button>

                  {showNotifications && (
                    <div className="absolute right-0 top-full mt-2 w-80 bg-[var(--bg-secondary)] border border-white/10 rounded-2xl shadow-2xl backdrop-blur-xl z-50 overflow-hidden">
                      <div className="p-4">
                        <div className="flex items-center justify-between mb-4">
                          <h3 className="text-lg font-bold text-white flex items-center gap-2">
                            <svg className="w-5 h-5 text-blue-400" fill="currentColor" viewBox="0 0 24 24">
                              <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm-1 17.93c-3.94-.49-7-3.85-7-7.93 0-.62.08-1.21.21-1.79L9 15v1c0 1.1.9 2 2 2v1.93zm6.9-2.54c-.26-.81-1-1.39-1.9-1.39h-1v-3c0-.55-.45-1-1-1H8v-2h2c.55 0 1-.45 1-1V7h2c1.1 0 2-.9 2-2v-.41c2.93 1.19 5 4.06 5 7.41 0 2.08-.8 3.97-2.1 5.39z"/>
                            </svg>
                            Bildirimler
                          </h3>
                          {unreadCount > 0 && (
                            <button
                              onClick={markAllAsRead}
                              className="text-sm text-blue-400 hover:text-blue-300 transition-colors font-medium"
                            >
                              Tümünü okundu işaretle
                            </button>
                          )}
                        </div>
                        
                        <div className="space-y-2 max-h-96 overflow-y-auto">
                          {notifications.length === 0 ? (
                            <div className="text-center py-8 text-gray-400">
                              <svg className="w-16 h-16 mx-auto mb-4 opacity-50" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 17h5l-1.405-1.405A2.032 2.032 0 0118 14.158V11a6.002 6.002 0 00-4-5.659V5a2 2 0 10-4 0v.341C7.67 6.165 6 8.388 6 11v3.159c0 .538-.214 1.055-.595 1.436L4 17h5m6 0v1a3 3 0 11-6 0v-1m6 0H9" />
                              </svg>
                              <p>Henüz bildirim yok</p>
                            </div>
                          ) : (
                            notifications.map((notif) => (
                              <div
                                key={notif.id}
                                onClick={() => markAsRead(notif.id)}
                                className={`p-3 rounded-xl cursor-pointer transition-colors ${
                                  notif.read ? 'bg-white/5' : 'bg-blue-500/10 border border-blue-500/20'
                                } hover:bg-white/10`}
                              >
                                <div className="flex items-start gap-3">
                                  <div className="flex-shrink-0 mt-1">
                                    {notif.type === 'chapter' ? (
                                      <div className="w-8 h-8 bg-gradient-to-br from-green-400 to-green-600 rounded-full flex items-center justify-center">
                                        <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 24 24">
                                          <path d="M19 3H5c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2V5c0-1.1-.9-2-2-2zm-5 14H7v-2h7v2zm3-4H7v-2h10v2zm0-4H7V7h10v2z"/>
                                        </svg>
                                      </div>
                                    ) : (
                                      <div className="w-8 h-8 bg-gradient-to-br from-orange-400 to-orange-600 rounded-full flex items-center justify-center">
                                        <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 24 24">
                                          <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm-2 15l-5-5 1.41-1.41L10 14.17l7.59-7.59L19 8l-9 9z"/>
                                        </svg>
                                      </div>
                                    )}
                                  </div>
                                  <div className="flex-1 min-w-0">
                                    <p className="text-white font-medium text-sm">{notif.title}</p>
                                    <p className="text-gray-300 text-sm">{notif.message}</p>
                                    <p className="text-gray-500 text-xs mt-1">{notif.time}</p>
                                  </div>
                                  {!notif.read && (
                                    <div className="w-2 h-2 bg-blue-500 rounded-full flex-shrink-0 mt-2"></div>
                                  )}
                                </div>
                              </div>
                            ))
                          )}
                        </div>
                      </div>
                    </div>
                  )}
                </div>
              )}

              {user ? (
                <div className="relative profile-menu-container">
                  <button 
                    onClick={handleProfileMenuToggle}
                    className="relative w-11 h-11 bg-gradient-to-br from-pink-500 to-purple-600 rounded-xl shadow-lg hover:shadow-xl transition-all duration-200 flex items-center justify-center group hover:scale-105"
                  >
                    {user.avatar ? (
                      <img
                        src={user.avatar}
                        alt={user.username}
                        className="w-full h-full rounded-xl object-cover"
                      />
                    ) : (
                      <svg className="w-6 h-6 text-white transition-transform group-hover:scale-110" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z" />
                      </svg>
                    )}
                    {user.role === 'admin' && (
                      <div className="absolute -top-1 -right-1 w-4 h-4 bg-yellow-500 rounded-full flex items-center justify-center">
                        <svg className="w-2.5 h-2.5 text-white" fill="currentColor" viewBox="0 0 20 20">
                          <path d="M9.049 2.927c.3-.921 1.603-.921 1.902 0l1.07 3.292a1 1 0 00.95.69h3.462c.969 0 1.371 1.24.588 1.81l-2.8 2.034a1 1 0 00-.364 1.118l1.07 3.292c.3.921-.755 1.688-1.54 1.118l-2.8-2.034a1 1 0 00-1.175 0l-2.8 2.034c-.784.57-1.838-.197-1.539-1.118l1.07-3.292a1 1 0 00-.364-1.118L2.98 8.72c-.783-.57-.38-1.81.588-1.81h3.461a1 1 0 00.951-.69l1.07-3.292z" />
                        </svg>
                      </div>
                    )}
                  </button>

                  {showProfileMenu && (
                    <div className="absolute right-0 top-full mt-2 w-80 bg-[var(--bg-secondary)] border border-white/10 rounded-2xl shadow-2xl backdrop-blur-xl z-50 overflow-hidden">
                      <div className="p-4">
                        <div className="flex items-center gap-3 mb-4">
                          <div className="w-12 h-12 bg-gradient-to-br from-pink-500 to-purple-600 rounded-xl flex items-center justify-center overflow-hidden">
                            {user.avatar ? (
                              <img
                                src={user.avatar}
                                alt={user.username}
                                className="w-full h-full object-cover"
                              />
                            ) : (
                              <svg className="w-6 h-6 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z" />
                              </svg>
                            )}
                          </div>
                          <div>
                            <h3 className="text-lg font-bold text-white flex items-center gap-2">
                              {user.username}
                              {user.role === 'admin' && (
                                <span className="text-xs bg-yellow-500 text-white px-2 py-0.5 rounded-full">
                                  Admin
                                </span>
                              )}
                            </h3>
                            <p className="text-gray-400 text-sm">{user.email}</p>
                          </div>
                        </div>
                        
                        <div className="space-y-1">
                          <Link href={`/profile/${user.username}`} className="flex items-center gap-3 p-3 rounded-xl hover:bg-white/10 transition-colors group">
                            <svg className="w-5 h-5 text-gray-400 group-hover:text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z" />
                            </svg>
                            <span className="text-white font-medium">Profilim</span>
                          </Link>
                          
                          <Link href="/settings" className="flex items-center gap-3 p-3 rounded-xl hover:bg-white/10 transition-colors group">
                            <svg className="w-5 h-5 text-gray-400 group-hover:text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
                              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
                            </svg>
                            <span className="text-white font-medium">Ayarlar</span>
                          </Link>

                          {user.role === 'admin' ? (
                            <Link href="/admin-panel" className="flex items-center gap-3 p-3 rounded-xl hover:bg-yellow-500/10 transition-colors group">
                              <svg className="w-5 h-5 text-yellow-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" />
                              </svg>
                              <span className="text-yellow-400 font-medium">Admin Panel</span>
                            </Link>
                          ) : (
                            <Link href="/premium" className="flex items-center gap-3 p-3 rounded-xl hover:bg-gradient-to-r hover:from-purple-500/10 hover:to-pink-500/10 transition-colors group">
                              <svg className="w-5 h-5 text-purple-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 3v4M3 5h4M6 17v4m-2-2h4m5-16l2.286 6.857L21 12l-5.714 2.143L13 21l-2.286-6.857L5 12l5.714-2.143L13 3z" />
                              </svg>
                              <span className="text-purple-400 font-medium">Wikie Plus</span>
                            </Link>
                          )}
                          
                          <button 
                            onClick={handleLogout}
                            className="flex items-center gap-3 p-3 rounded-xl hover:bg-red-500/10 transition-colors group w-full text-left"
                          >
                            <svg className="w-5 h-5 text-red-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M17 16l4-4m0 0l-4-4m4 4H7m6 4v1a3 3 0 01-3 3H6a3 3 0 01-3-3V7a3 3 0 013-3h4a3 3 0 013 3v1" />
                            </svg>
                            <span className="text-red-400 font-medium">Çıkış Yap</span>
                          </button>
                        </div>
                      </div>
                    </div>
                  )}
                </div>
              ) : (
                <button
                  onClick={handleLogin}
                  className="flex items-center space-x-2 bg-gradient-to-r from-pink-600 to-purple-600 hover:from-pink-700 hover:to-purple-700 text-white px-5 py-2.5 rounded-xl font-medium transition-all duration-200 shadow-lg hover:shadow-xl hover:scale-105"
                >
                  <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M11 16l-4-4m0 0l4-4m-4 4h14m-5 4v1a3 3 0 01-3 3H6a3 3 0 01-3-3V7a3 3 0 013-3h7a3 3 0 013 3v1" />
                  </svg>
                  <span>Giriş Yap</span>
                </button>
              )}
            </div>
          </div>
        </div>
      </header>
      <SearchModal isOpen={isSearchModalOpen} onClose={() => setIsSearchModalOpen(false)} />
    </>
  )
}

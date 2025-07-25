'use client'
import { useState, useEffect } from 'react'
import { useParams } from 'next/navigation'
import UserTag from '@/components/UserTag';
import LoadingScreen from '@/components/LoadingScreen';
import seriesData from '@/public/data/series.json';
import allBadges from '@/public/data/badges.json';

interface User {
  id: string
  username: string
  displayName: string
  avatar: string
  cover: string
  bio: string
  memberSince: string
  lastActive: string
  isVerified: boolean
  badges: string[]
  stats: {
    followers: number
    following: number
    favorites: number
    chapters: number
    comments: number
    points: number
  }
  favoriteGenres: string[]
  recentActivity: {
    type: 'read' | 'favorite' | 'comment' | 'follow'
    title: string
    time: string
    image?: string
  }[]
  favoriteWebtoons: {
    id: string
    title: string
    cover: string
    genre: string
    rating: number
  }[]
  lastread:{
    id: string
    title: string
    cover: string
    genre: string
    rating: number}[]
}

const profileBadgeDetails: Record<string, { icon: string; color: string }> = {
  'Premium Üye': { icon: '/premium.png', color: '#ffd700CC' },
  'Erken Destekçi': { icon: '/erkendestekci.png', color: '#ff4dffCC' },
  'Topluluk Lideri': { icon: '/topluluklideri.png', color: '#4d4dffCC' },
};

export default function ProfileClientPage() {
  const params = useParams()
  const slug = params.slug as string;
  const [user, setUser] = useState<User | null>(null)
  const [isFollowing, setIsFollowing] = useState(false)
  const [activeTab, setActiveTab] = useState('genel')
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    const profileKey = `profile_loaded_${slug}`
    const hasLoaded = sessionStorage.getItem(profileKey)
    
    const loadProfile = () => {
      const userData: User = {
        id: slug,
        username: slug,
        displayName: slug.charAt(0).toUpperCase() + slug.slice(1),
        avatar: 'https://i.pinimg.com/originals/47/1d/5a/471d5aa11d7e32601425bd11de13b750.gif',
        cover: 'https://i.pinimg.com/originals/47/1d/5a/471d5aa11d7e32601425bd11de13b750.gif',
        bio: 'Webtoon okuma tutkusu olan bir yazılım geliştirici. Aksiyon, fantezi ve romantik komedi türlerini seviyorum. Her gün yeni hikayeler keşfetmeyi ve toplulukla paylaşmayı seviyorum.',
        memberSince: '2023-05-15',
        lastActive: 'Az önce',
        isVerified: true,
        badges: ['Premium Üye', 'Erken Destekçi', 'Topluluk Lideri', 'Kitap Kurdu'],
        stats: {
          followers: 1248,
          following: 567,
          favorites: 89,
          chapters: 2847,
          comments: 451,
          points: 15620
        },
        favoriteGenres: ['Aksiyon', 'Fantezi', 'Romantik Komedi', 'Dram', 'Bilim Kurgu'],
        recentActivity: [
          { type: 'favorite', title: 'Solo Leveling favorilerine ekledi', time: '2 saat önce', image: 'https://images.unsplash.com/photo-1578662996442-48f60103fc96?w=60&h=80&fit=crop' },
          { type: 'comment', title: 'Tower of God bölüm 580\'e yorum yaptı', time: '5 saat önce' },
          { type: 'read', title: 'The Beginning After The End okudu', time: '1 gün önce', image: 'https://images.unsplash.com/photo-1578662996442-48f60103fc96?w=60&h=80&fit=crop' },
          { type: 'follow', title: 'JinWoo takip etmeye başladı', time: '2 gün önce' }
        ],
        favoriteWebtoons: seriesData.slice(0, 6).map(s => ({ id: s.id.toString(), title: s.title, cover: s.image, genre: s.genre.join(', '), rating: s.rating })),
        lastread: seriesData.slice(0, 6).map(s => ({ id: s.id.toString(), title: s.title, cover: s.image, genre: s.genre.join(', '), rating: s.rating }))
      }
      setUser(userData)
      setLoading(false)
      if (!hasLoaded) {
        sessionStorage.setItem(profileKey, 'true')
      }
    }

    if (!hasLoaded) {
      setTimeout(loadProfile, 1000)
    } else {
      loadProfile()
    }
  }, [slug])

  const handleFollow = () => {
    setIsFollowing(!isFollowing)
  }

  const getActivityIcon = (type: string) => {
    switch (type) {
      case 'favorite': return '❤️'
      case 'comment': return '💬'
      case 'read': return '📖'
      case 'follow': return '👥'
      default: return '📝'
    }
  }

  if (loading) {
    return <LoadingScreen isLoading={loading} />
  }

  if (!user) return null

  return (
    <div className="min-h-screen bg-[var(--bg-primary)]">
      <div className="relative">
        <div className="h-80 lg:h-96 relative overflow-hidden">
          <img 
            src={user.cover} 
            alt="Kapak fotoğrafı"
            className="w-full h-full object-cover transform hover:scale-105 transition-transform duration-700"
          />
          <div className="absolute inset-0 bg-gradient-to-t from-[var(--bg-primary)] via-black/40 to-transparent"></div>
          <div className="absolute inset-0 bg-black/20"></div>
        </div>

        <div className="relative -mt-24 lg:-mt-32">
          <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
            <div className="bg-[var(--bg-secondary)]/95 backdrop-blur-xl rounded-3xl shadow-2xl p-8 lg:p-12 border border-[var(--border-primary)]/30">
              <div className="flex flex-col lg:flex-row lg:items-end gap-8">
                <div className="relative group">
                  <div className="w-36 h-36 lg:w-48 lg:h-48 rounded-3xl overflow-hidden border-4 border-[var(--accent)]/20 shadow-2xl bg-[var(--bg-secondary)] transform group-hover:scale-105 transition-all duration-300">
                    <img 
                      src={user.avatar} 
                      alt={user.displayName}
                      className="w-full h-full object-cover"
                    />
                  </div>
                  {user.isVerified && (
                    <div className="absolute -bottom-3 -right-3 w-12 h-12 bg-gradient-to-r from-[var(--accent)] to-[var(--accent)]/80 rounded-2xl flex items-center justify-center shadow-xl border-4 border-[var(--bg-secondary)]">
                      <svg className="w-6 h-6 text-white" fill="currentColor" viewBox="0 0 20 20">
                        <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" />
                      </svg>
                    </div>
                  )}
                </div>

                <div className="flex-1">
                  <div className="flex flex-col lg:flex-row lg:items-center lg:justify-between">
                    <div className="space-y-4">
                      <div>
                        <h1 className="text-4xl lg:text-5xl font-bold bg-gradient-to-r from-[var(--text-primary)] to-[var(--text-secondary)] bg-clip-text text-transparent mb-2">
                          {user.displayName}
                        </h1>
                        <p className="text-xl text-[var(--text-secondary)] font-medium">@{user.username}</p>
                      </div>
                      
                      <div className="flex flex-wrap gap-3">
                        {user.badges.map((badge, index) => {
                          const details = profileBadgeDetails[badge];
                          if (!details) return null;
                          return (
                            <UserTag
                              key={index}
                              icon={details.icon}
                              text={badge}
                              color={details.color}
                              expandOnHover={true}
                            />
                          )
                        })}
                      </div>

                      <p className="text-[var(--text-muted)] max-w-3xl leading-relaxed text-lg">
                        {user.bio}
                      </p>
                    </div>

                    <div className="flex gap-4 mt-8 lg:mt-0">
                      <button
                        onClick={handleFollow}
                        className={`group relative w-36 h-11 flex items-center justify-center rounded-lg font-semibold text-sm transition-all duration-300 ease-in-out ${
                          isFollowing
                            ? 'bg-[var(--bg-tertiary)] text-[var(--text-passive)] hover:brightness-125'
                            : 'bg-[var(--accent)] text-white hover:bg-[var(--accent-hover)]'
                        }`}
                      >
                        {isFollowing ? (
                          <div className="flex items-center gap-2">
                            <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 20 20"><path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" /></svg>
                            <span>Takip Ediliyor</span>
                          </div>
                        ) : (
                          <div className="flex items-center gap-2">
                            <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 6v6m0 0v6m0-6h6m-6 0H6" /></svg>
                            <span>Takip Et</span>
                          </div>
                        )}
                      </button>
                    </div>
                  </div>
                </div>
              </div>

              <div className="grid grid-cols-3 lg:grid-cols-6 gap-6 mt-12 pt-8 border-t border-[var(--border-primary)]/20">
                {Object.entries(user.stats).map(([key, value], index) => (
                  <div key={index} className="text-center group cursor-pointer">
                    <div className="bg-[var(--bg-tertiary)]/30 rounded-2xl p-4 mb-2 group-hover:bg-[var(--accent)]/10 transition-all duration-300 transform group-hover:scale-105">
                      <div className="text-3xl lg:text-4xl font-bold text-[var(--text-primary)] mb-1">
                        {value.toLocaleString()}
                      </div>
                      <div className="text-sm font-medium text-[var(--text-secondary)]">
                        {key === 'followers' ? 'Takipçi' :
                         key === 'following' ? 'Takip' :
                         key === 'favorites' ? 'Favori' :
                         key === 'chapters' ? 'Bölüm' :
                         key === 'comments' ? 'Yorum' :
                         key === 'points' ? 'Puan' : key}
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </div>
      </div>

      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 mt-12">
        <div className="bg-[var(--bg-secondary)]/80 backdrop-blur-xl rounded-3xl shadow-xl p-3 mb-8 border border-[var(--border-primary)]/20">
          <div className="flex overflow-x-auto">
            {[
              { id: 'genel', label: 'Genel Bakış', icon: '📊' },
              { id: 'favoriler', label: 'Favorilerim', icon: '❤️' },
              { id: 'aktivite', label: 'Aktivite', icon: '⚡' },
              { id: 'koleksiyon', label: 'Koleksiyonum', icon: '📚' },
              { id: 'rozetler', label: 'Rozetler', icon: '🏆' }
            ].map((tab) => (
              <button
                key={tab.id}
                onClick={() => setActiveTab(tab.id)}
                className={`flex items-center gap-3 px-6 py-4 rounded-2xl font-semibold text-lg transition-all whitespace-nowrap ${
                  activeTab === tab.id
                    ? 'bg-gradient-to-r from-[var(--accent)] to-[var(--accent)]/80 text-white shadow-xl transform scale-105'
                    : 'text-[var(--text-passive)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)]/50'
                }`}
              >
                <span className="text-xl">{tab.icon}</span>
                <span>{tab.label}</span>
              </button>
            ))}
          </div>
        </div>

        {/* Tab Content */}
        <div className="pb-12">
          {activeTab === 'genel' && (
            <div className="space-y-8">
              {/* Member Info */}
              <div className="bg-[var(--bg-secondary)] rounded-xl shadow-lg p-6 border border-[var(--border-primary)]/20">
                <h3 className="text-xl font-bold text-[var(--text-primary)] mb-4">Üyelik Bilgileri</h3>
                <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                  <div className="flex items-center gap-3">
                    <div className="w-10 h-10 bg-[var(--accent)]/10 rounded-lg flex items-center justify-center">
                      <span className="text-[var(--accent)]">📅</span>
                    </div>
                    <div>
                      <p className="text-sm text-[var(--text-passive)]">Üyelik Tarihi</p>
                      <p className="font-semibold text-[var(--text-primary)]">
                        {new Date(user.memberSince).toLocaleDateString('tr-TR')}
                      </p>
                    </div>
                  </div>
                  <div className="flex items-center gap-3">
                    <div className="w-10 h-10 bg-[var(--accent)]/10 rounded-lg flex items-center justify-center">
                      <span className="text-[var(--accent)]">⚡</span>
                    </div>
                    <div>
                      <p className="text-sm text-[var(--text-passive)]">Son Aktiflik</p>
                      <p className="font-semibold text-[var(--text-primary)]">{user.lastActive}</p>
                    </div>
                  </div>
                </div>
              </div>

              {/* Favorite Genres */}
              <div className="bg-[var(--bg-secondary)] rounded-xl shadow-lg p-6 border border-[var(--border-primary)]/20">
                <h3 className="text-xl font-bold text-[var(--text-primary)] mb-4">Favori Türler</h3>
                <div className="flex flex-wrap gap-2">
                  {user.favoriteGenres.map((genre, index) => (
                    <span 
                      key={index}
                      className="px-3 py-2 bg-[var(--accent)]/10 text-[var(--accent)] rounded-lg text-sm font-medium border border-[var(--accent)]/20"
                    >
                      {genre}
                    </span>
                  ))}
                </div>
              </div>

              {/* Top Webtoons */}
              <div className="bg-[var(--bg-secondary)] rounded-xl shadow-lg p-6 border border-[var(--border-primary)]/20">
                <h3 className="text-xl font-bold text-[var(--text-primary)] mb-6">En Son Okuduklarım</h3>
                <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-4">
                  {user.lastread.map((webtoon) => (
                    <div key={webtoon.id} className="group cursor-pointer">
                      <div className="aspect-[3/4] rounded-lg overflow-hidden mb-2 bg-[var(--bg-tertiary)]">
                        <img
                          src={webtoon.cover}
                          alt={webtoon.title}
                          className="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300"
                        />
                      </div>
                      <h4 className="font-medium text-[var(--text-primary)] text-sm line-clamp-2 mb-1">
                        {webtoon.title}
                      </h4>
                      <p className="text-xs text-[var(--text-passive)]">{webtoon.genre}</p>
                      <div className="flex items-center gap-1 mt-1">
                        <span className="text-yellow-500">⭐</span>
                        <span className="text-xs text-[var(--text-passive)]">{webtoon.rating}</span>
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          )}

          {activeTab === 'favoriler' && (
            <div className="bg-[var(--bg-secondary)] rounded-xl shadow-lg p-6 border border-[var(--border-primary)]/20">
              <div className="flex items-center justify-between mb-6">
                <h3 className="text-xl font-bold text-[var(--text-primary)]">Favori Webtoonlarım</h3>
                <span className="text-sm text-[var(--text-passive)]">{user.favoriteWebtoons.length} webtoon</span>
              </div>
              <div className="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-6">
                {user.favoriteWebtoons.map((webtoon) => (
                  <div key={webtoon.id} className="group cursor-pointer">
                    <div className="aspect-[3/4] rounded-xl overflow-hidden mb-3 bg-[var(--bg-tertiary)] shadow-md group-hover:shadow-lg transition-shadow">
                      <img 
                        src={webtoon.cover} 
                        alt={webtoon.title}
                        className="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300"
                      />
                    </div>
                    <h4 className="font-semibold text-[var(--text-primary)] text-sm line-clamp-2 mb-1">
                        {webtoon.title}
                    </h4>
                    <p className="text-xs text-[var(--text-passive)] mb-1">{webtoon.genre}</p>
                    <div className="flex items-center gap-1">
                      <span className="text-yellow-500">⭐</span>
                      <span className="text-xs font-medium text-[var(--text-secondary)]">{webtoon.rating}</span>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          )}

          {activeTab === 'aktivite' && (
            <div className="bg-[var(--bg-secondary)] rounded-xl shadow-lg p-6 border border-[var(--border-primary)]/20">
              <h3 className="text-xl font-bold text-[var(--text-primary)] mb-6">Son Aktiviteler</h3>
              <div className="space-y-4">
                {user.recentActivity.map((activity, index) => (
                  <div key={index} className="flex items-center gap-4 p-4 bg-[var(--bg-tertiary)] rounded-xl hover:bg-[var(--bg-tertiary)]/80 transition-colors border border-[var(--border-primary)]/10">
                    <div className="w-12 h-12 bg-[var(--bg-secondary)] rounded-xl flex items-center justify-center shadow-sm border border-[var(--border-primary)]/20">
                      <span className="text-lg">{getActivityIcon(activity.type)}</span>
                    </div>
                    {activity.image && (
                      <div className="w-12 h-16 rounded-lg overflow-hidden bg-[var(--bg-tertiary)]">
                        <img src={activity.image} alt="" className="w-full h-full object-cover" />
                      </div>
                    )}
                    <div className="flex-1">
                      <p className="font-medium text-[var(--text-primary)]">{activity.title}</p>
                      <p className="text-sm text-[var(--text-passive)]">{activity.time}</p>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          )}

          {activeTab === 'koleksiyon' && (
            <div className="space-y-6">
              <div className="bg-[var(--bg-secondary)] rounded-xl shadow-lg p-6 border border-[var(--border-primary)]/20">
                <h3 className="text-xl font-bold text-[var(--text-primary)] mb-6">Okuma Koleksiyonum</h3>
                <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
                  <div className="bg-gradient-to-r from-[var(--accent)]/10 to-[var(--accent)]/20 rounded-xl p-6 text-center border border-[var(--accent)]/20">
                    <div className="text-3xl mb-2">📚</div>
                    <div className="text-2xl font-bold text-[var(--accent)]">{user.stats.favorites}</div>
                    <div className="text-sm text-[var(--text-secondary)]">Favori Webtoon</div>
                  </div>
                  <div className="bg-gradient-to-r from-[var(--accent)]/10 to-[var(--accent)]/20 rounded-xl p-6 text-center border border-[var(--accent)]/20">
                    <div className="text-3xl mb-2">📖</div>
                    <div className="text-2xl font-bold text-[var(--accent)]">{user.stats.chapters}</div>
                    <div className="text-sm text-[var(--text-secondary)]">Okunan Bölüm</div>
                  </div>
                  <div className="bg-gradient-to-r from-[var(--accent)]/10 to-[var(--accent)]/20 rounded-xl p-6 text-center border border-[var(--accent)]/20">
                    <div className="text-3xl mb-2">💬</div>
                    <div className="text-2xl font-bold text-[var(--accent)]">{user.stats.comments}</div>
                    <div className="text-sm text-[var(--text-secondary)]">Yorum Sayısı</div>
                  </div>
                </div>
              </div>

              <div className="bg-[var(--bg-secondary)] rounded-xl shadow-lg p-6 border border-[var(--border-primary)]/20">
                <h3 className="text-xl font-bold text-[var(--text-primary)] mb-6">Tüm Webtoonlarım</h3>
                <div className="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-5 gap-4">
                  {user.favoriteWebtoons.map((webtoon) => (
                    <div key={webtoon.id} className="group cursor-pointer">
                      <div className="aspect-[3/4] rounded-lg overflow-hidden mb-2 bg-[var(--bg-tertiary)] shadow-sm group-hover:shadow-md transition-shadow">
                        <img 
                          src={webtoon.cover} 
                          alt={webtoon.title}
                          className="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300"
                        />
                      </div>
                      <h4 className="font-medium text-[var(--text-primary)] text-sm line-clamp-2">
                        {webtoon.title}
                      </h4>
                      <p className="text-xs text-[var(--text-passive)]">{webtoon.genre}</p>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          )}
          {activeTab === 'rozetler' && (
            <div className="bg-[var(--bg-secondary)] rounded-xl shadow-lg p-8 border border-[var(--border-primary)]/20">
              <h3 className="text-2xl font-bold text-[var(--text-primary)] mb-8 text-center">Rozet Koleksiyonu</h3>
              <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-y-8 gap-x-4">
                {allBadges.rozetler.map((badge) => {
                  const hasBadge = user.badges.includes(badge.name);
                  return (
                    <div key={badge.id} className="relative group mx-auto" style={{ width: '140px', height: '160px' }}>
                      <div
                        className="absolute inset-0 bg-center bg-cover transition-all duration-300"
                        style={{
                          clipPath: 'polygon(50% 0%, 100% 25%, 100% 75%, 50% 100%, 0% 75%, 0% 25%)',
                          '--badge-color': badge.color,
                          backgroundColor: hasBadge ? 'var(--badge-color)' : '#333',
                          opacity: hasBadge ? 0.2 : 0.1,
                        } as React.CSSProperties}
                      ></div>
                      <div
                        className="absolute inset-0 flex flex-col items-center justify-center p-4 transition-all duration-300 transform group-hover:scale-105"
                        style={{ clipPath: 'polygon(50% 0%, 100% 25%, 100% 75%, 50% 100%, 0% 75%, 0% 25%)' }}
                      >
                        <div
                          className="w-16 h-16 mb-2 transition-all duration-300"
                          style={{ filter: hasBadge ? `drop-shadow(0 0 10px ${badge.color})` : 'grayscale(100%) blur(1px)', opacity: hasBadge ? 1 : 0.5 }}
                        >
                          <img src={badge.icon} alt={badge.name} className="w-full h-full object-contain" />
                        </div>
                        <h4 className={`font-bold text-center text-xs transition-colors ${hasBadge ? 'text-white' : 'text-gray-500'}`}>{badge.name}</h4>
                      </div>
                      {!hasBadge && (
                        <div className="absolute bottom-full mb-2 w-max max-w-xs p-3 bg-black/80 text-white text-xs rounded-lg opacity-0 group-hover:opacity-100 transition-opacity duration-300 pointer-events-none backdrop-blur-sm z-10">
                          <p className="font-bold mb-1">Nasıl Kazanılır?</p>
                          {badge.description}
                          <div className="absolute left-1/2 -translate-x-1/2 top-full w-0 h-0 border-x-8 border-x-transparent border-t-8 border-t-black/80"></div>
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  )
}
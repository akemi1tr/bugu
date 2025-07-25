'use client'

import { useState, useEffect } from 'react'
import { useParams, useRouter } from 'next/navigation'
import Link from 'next/link'

interface Series {
  id: number
  title: string
  slug: string
  image: string
  chapter: string
  totalPages: number
  genre: string[]
}

interface Comment {
  id: number
  user: {
    username: string
    avatar: string
    role: string
  }
  content: string
  time: string
  likes: number
  replies: Comment[]
  reactions: {
    like: number
    love: number
    laugh: number
    angry: number
    sad: number
  }
}

interface Reaction {
  type: 'like' | 'love' | 'laugh' | 'angry' | 'sad'
  emoji: string
  label: string
}

const reactions: Reaction[] = [
  { type: 'like', emoji: '👍', label: 'Subarashi' },
  { type: 'angry', emoji: '😡', label: 'Wikie in boku' },
  { type: 'laugh', emoji: '😂', label: 'HELELELELE' },
  { type: 'love', emoji: '😲', label: 'ANANI' },
  { type: 'sad', emoji: '😍', label: 'Eridim' }
]

export default function ReadChapterPage() {
  const params = useParams()
  const router = useRouter()
  const { slug, chapternum } = params
  const [series, setSeries] = useState<Series | null>(null)
  const [currentChapter, setCurrentChapter] = useState<number>(parseInt(chapternum as string))
  const [comments, setComments] = useState<Comment[]>([])
  const [newComment, setNewComment] = useState('')
  const [loading, setLoading] = useState(true)
  const [showComments, setShowComments] = useState(false)
  const [showControls, setShowControls] = useState(true)
  const [tapCount, setTapCount] = useState(0)
  const [currentImageIndex, setCurrentImageIndex] = useState(0)

  const chapterImages = [
    'https://images.unsplash.com/photo-1578662996442-48f60103fc96?w=800&h=1200&fit=crop',
    'https://images.unsplash.com/photo-1550745165-9bc0b252726f?w=800&h=1200&fit=crop',
    'https://images.unsplash.com/photo-1571019613454-1cb2f99b2d8b?w=800&h=1200&fit=crop',
    'https://images.unsplash.com/photo-1570303345338-e1f0eddf4946?w=800&h=1200&fit=crop',
    'https://images.unsplash.com/photo-1578662996442-48f60103fc96?w=800&h=1200&fit=crop&q=80',
    'https://images.unsplash.com/photo-1550745165-9bc0b252726f?w=800&h=1200&fit=crop&q=80',
    'https://images.unsplash.com/photo-1571019613454-1cb2f99b2d8b?w=800&h=1200&fit=crop&q=80',
    'https://images.unsplash.com/photo-1570303345338-e1f0eddf4946?w=800&h=1200&fit=crop&q=80'
  ]

  useEffect(() => {
    async function loadSeries() {
      try {
        const response = await fetch('/data/series.json')
        const data: Series[] = await response.json()
        const foundSeries = data.find(s => s.slug === slug)
        setSeries(foundSeries || null)
        
        setComments([
          {
            id: 1,
            user: {
              username: 'Outworld',
              avatar: '/mascot.png',
              role: 'user'
            },
            content: 'çok değil 1-2 bölüme büyükbabayı görürüz gibi Yeon-Woo da parti hazırlıklarına başlar umarım gelecek bölüm bol bol kol koparacağız sonuçta',
            time: '3 saat önce',
            likes: 0,
            reactions: { like: 89, angry: 0, laugh: 0, love: 0, sad: 0 },
            replies: []
          },
          {
            id: 2,
            user: {
              username: 'Pandora',
              avatar: '/mascot.png',
              role: 'admin'
            },
            content: 'Ellerinize sağlık teşekkür ederim.',
            time: '3 saat önce',
            likes: 0,
            reactions: { like: 0, angry: 0, laugh: 0, love: 0, sad: 0 },
            replies: []
          }
        ])
        
        setLoading(false)
      } catch (error) {
        console.error('Seri yüklenemedi:', error)
        setLoading(false)
      }
    }
    loadSeries()
  }, [slug])

  useEffect(() => {
    const header = document.querySelector('header') as HTMLElement
    const mobileNav = document.querySelector('nav[class*="MobileNav"]') as HTMLElement
    
    if (header) {
      header.style.display = 'none'
    }
    if (mobileNav) {
      mobileNav.style.display = 'none'
    }

    return () => {
      if (header) {
        header.style.display = ''
      }
      if (mobileNav) {
        mobileNav.style.display = ''
      }
    }
  }, [])

  useEffect(() => {
    let tapTimer: NodeJS.Timeout
    let tapCountRef = 0
    
    const handleTap = () => {
      tapCountRef += 1
      
      clearTimeout(tapTimer)
      tapTimer = setTimeout(() => {
        if (tapCountRef === 1) {
          scrollToNextImage()
        } else if (tapCountRef >= 2) {
          setShowControls(prev => !prev)
        }
        tapCountRef = 0
      }, 300)
    }

    const handleClick = (e: MouseEvent) => {
      if (window.innerWidth <= 768) {
        const target = e.target as HTMLElement
        if (!target.closest('button') && !target.closest('a') && !target.closest('textarea')) {
          e.preventDefault()
          handleTap()
        }
      }
    }

    document.addEventListener('click', handleClick)
    return () => {
      document.removeEventListener('click', handleClick)
      clearTimeout(tapTimer)
    }
  }, [currentImageIndex])

  const scrollToNextImage = () => {
    const nextIndex = Math.min(currentImageIndex + 1, chapterImages.length - 1)
    const imageElement = document.getElementById(`image-${nextIndex}`)
    if (imageElement) {
      imageElement.scrollIntoView({ behavior: 'smooth', block: 'start' })
      setCurrentImageIndex(nextIndex)
    }
  }

  const handlePrevChapter = () => {
    if (currentChapter > 1) {
      const newChapter = currentChapter - 1
      setCurrentChapter(newChapter)
      router.push(`/seri/${slug}/bölüm/${newChapter}`)
    }
  }

  const handleNextChapter = () => {
    const maxChapter = series ? parseInt(series.chapter.split(' ')[1]) : 1
    if (currentChapter < maxChapter) {
      const newChapter = currentChapter + 1
      setCurrentChapter(newChapter)
      router.push(`/seri/${slug}/bölüm/${newChapter}`)
    }
  }

  const handleAddComment = () => {
    if (newComment.trim()) {
      const comment: Comment = {
        id: Date.now(),
        user: {
          username: 'misafir',
          avatar: '/mascot.png',
          role: 'user'
        },
        content: newComment,
        time: 'Az önce',
        likes: 0,
        reactions: { like: 0, love: 0, laugh: 0, angry: 0, sad: 0 },
        replies: []
      }
      setComments([comment, ...comments])
      setNewComment('')
    }
  }

  const handleReaction = (commentId: number, reactionType: string) => {
    setComments(prev => prev.map(comment => {
      if (comment.id === commentId) {
        return {
          ...comment,
          reactions: {
            ...comment.reactions,
            [reactionType]: comment.reactions[reactionType as keyof typeof comment.reactions] + 1
          }
        }
      }
      return comment
    }))
  }

  if (loading) {
    return (
      <div className="min-h-screen bg-[var(--bg-primary)] flex items-center justify-center">
        <div className="text-center space-y-4">
          <div className="w-16 h-16 border-4 border-[var(--accent)]/20 border-t-[var(--accent)] rounded-full animate-spin mx-auto"></div>
          <p className="text-[var(--text-primary)] font-semibold">Bölüm Yükleniyor...</p>
        </div>
      </div>
    )
  }

  if (!series) {
    return (
      <div className="min-h-screen bg-[var(--bg-primary)] flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-[var(--text-primary)] mb-4">Seri Bulunamadı</h1>
          <Link href="/" className="text-[var(--accent)] hover:underline">Ana Sayfaya Dön</Link>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-[var(--bg-primary)] select-none touch-manipulation">
        <div className={`hidden md:block sticky top-0 z-40 bg-[var(--bg-secondary)]/95 backdrop-blur-xl border-b border-[var(--border-primary)]/20 transition-transform duration-300`}>
          <div className="container mx-auto px-4 py-3">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-4">
                <Link 
                  href={`/seri/${slug}`}
                  className="text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-colors"
                >
                  <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
                  </svg>
                </Link>
                <div>
                  <h1 className="text-lg font-bold text-[var(--text-primary)]">{series.title}</h1>
                  <p className="text-sm text-[var(--text-secondary)]">Bölüm {currentChapter}</p>
                </div>
              </div>
              <div className="flex items-center gap-2">
                <button
                  onClick={handlePrevChapter}
                  disabled={currentChapter <= 1}
                  className="px-4 py-2 bg-[var(--bg-tertiary)] text-[var(--text-primary)] rounded-lg disabled:opacity-50 disabled:cursor-not-allowed hover:bg-[var(--accent)] hover:text-white transition-all"
                >
                  Önceki
                </button>
                <span className="px-3 py-2 bg-[var(--accent)] text-white rounded-lg font-medium">
                  {currentChapter}
                </span>
                <button
                  onClick={handleNextChapter}
                  disabled={currentChapter >= parseInt(series.chapter.split(' ')[1])}
                  className="px-4 py-2 bg-[var(--bg-tertiary)] text-[var(--text-primary)] rounded-lg disabled:opacity-50 disabled:cursor-not-allowed hover:bg-[var(--accent)] hover:text-white transition-all"
                >
                  Sonraki
                </button>
              </div>
            </div>
          </div>
        </div>

        <main className="md:container md:mx-auto md:px-4 md:py-8 md:max-w-4xl">
          <div className="space-y-0 md:space-y-4">
            {chapterImages.map((image, index) => (
              <div 
                key={index} 
                id={`image-${index}`}
                className="relative w-full md:rounded-lg md:shadow-lg overflow-hidden"
              >
                <img
                  src={image}
                  alt={`${series.title} Bölüm ${currentChapter} - Sayfa ${index + 1}`}
                  className="w-full h-auto md:rounded-lg block"
                  loading={index < 2 ? 'eager' : 'lazy'}
                  draggable={false}
                  style={{ userSelect: 'none', touchAction: 'manipulation' }}
                />
                <div className="absolute top-4 right-4 bg-black/70 text-white px-3 py-1 rounded-full text-sm pointer-events-none">
                  {index + 1}/{chapterImages.length}
                </div>
              </div>
            ))}
          </div>

          <div className={`fixed md:relative bottom-0 left-0 right-0 md:bottom-auto md:left-auto md:right-auto md:mt-8 bg-[var(--bg-secondary)] md:bg-transparent p-4 md:p-0 border-t md:border-t-0 border-[var(--border-primary)]/20 transition-transform duration-300 z-50 ${!showControls ? 'translate-y-full md:translate-y-0' : ''}`}>
            <div className="flex justify-center gap-4">
              <button
                onClick={handlePrevChapter}
                disabled={currentChapter <= 1}
                className="flex items-center gap-2 px-6 py-3 bg-[var(--bg-secondary)] md:bg-[var(--bg-secondary)] text-[var(--text-primary)] rounded-xl disabled:opacity-50 disabled:cursor-not-allowed hover:bg-[var(--accent)] hover:text-white transition-all active:scale-95"
              >
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 19l-7-7 7-7" />
                </svg>
                <span className="hidden sm:inline">Önceki</span>
              </button>
              <button
                onClick={handleNextChapter}
                disabled={currentChapter >= parseInt(series.chapter.split(' ')[1])}
                className="flex items-center gap-2 px-6 py-3 bg-[var(--accent)] text-white rounded-xl disabled:opacity-50 disabled:cursor-not-allowed hover:bg-[var(--accent-hover)] transition-all active:scale-95"
              >
                <span className="hidden sm:inline">Sonraki</span>
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
                </svg>
              </button>
            </div>
          </div>

          <div className="mt-12 px-4 md:px-0">
            <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]/20">
              <div className="text-center mb-6">
                <h2 className="text-xl font-bold text-[var(--text-primary)] mb-2">Bölüm Nasıldı?</h2>
                <p className="text-[var(--text-secondary)] text-sm">89 yanıt</p>
              </div>

              <div className="grid grid-cols-2 sm:flex sm:justify-center gap-2 sm:gap-4 mb-8">
                {reactions.map((reaction) => (
                  <button
                    key={reaction.type}
                    className="flex flex-col items-center gap-2 p-3 bg-[var(--bg-tertiary)]/50 hover:bg-[var(--accent)]/20 rounded-lg transition-all active:scale-95"
                    title={reaction.label}
                  >
                    <span className="text-xl sm:text-2xl">{reaction.emoji}</span>
                    <span className="text-xs text-[var(--text-secondary)] font-medium text-center">{reaction.label}</span>
                    <span className="text-sm font-bold text-[var(--text-primary)]">
                      {reaction.type === 'like' ? '89' : '0'}
                    </span>
                  </button>
                ))}
              </div>

              <div className="text-center mb-6 p-4 bg-[var(--bg-tertiary)]/30 rounded-lg">
                <p className="text-[var(--text-secondary)]">
                  Yorum yapmak için lütfen <span className="text-[var(--accent)] font-medium cursor-pointer hover:underline">giriş yapın</span>.
                </p>
              </div>

              <div className="space-y-4">
                {comments.map((comment) => (
                  <article key={comment.id} className="bg-[var(--bg-tertiary)]/30 rounded-xl p-4">
                    <div className="flex items-start gap-3">
                      <img
                        src={comment.user.avatar}
                        alt={`${comment.user.username} avatar`}
                        className="w-10 h-10 rounded-full flex-shrink-0"
                      />
                      <div className="flex-1 min-w-0">
                        <div className="flex items-center gap-2 mb-2 flex-wrap">
                          <span className="font-semibold text-[var(--text-primary)]">
                            {comment.user.username}
                          </span>
                          {comment.user.role === 'admin' && (
                            <span className="text-xs bg-yellow-500 text-black px-2 py-0.5 rounded-full font-bold">
                              Moderatör
                            </span>
                          )}
                          <span className="text-sm text-[var(--text-passive)]">{comment.time}</span>
                        </div>
                        <p className="text-[var(--text-secondary)] break-words">{comment.content}</p>
                        
                        <div className="flex items-center gap-4 mt-3 flex-wrap">
                          <button className="flex items-center gap-1 text-sm text-[var(--text-passive)] hover:text-[var(--accent)] transition-colors active:scale-95">
                            <span>👍</span>
                            <span>0</span>
                          </button>
                          <button className="flex items-center gap-1 text-sm text-[var(--text-passive)] hover:text-[var(--accent)] transition-colors active:scale-95">
                            <span>👎</span>
                            <span>0</span>
                          </button>
                          <button className="text-sm text-[var(--text-passive)] hover:text-[var(--accent)] transition-colors active:scale-95">
                            🔗 Yanıtla
                          </button>
                        </div>
                      </div>
                    </div>
                  </article>
                ))}
              </div>
            </div>
          </div>
        </main>
    </div>
  )
}

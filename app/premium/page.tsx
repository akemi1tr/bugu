'use client'
import { useState, useEffect } from 'react'
import { getStoredAuth, User } from '@/lib/auth'
import { useRouter } from 'next/navigation'

export default function PremiumPage() {
  const [user, setUser] = useState<User | null>(null)
  const [isLoading, setIsLoading] = useState(false)
  const router = useRouter()

  useEffect(() => {
    const auth = getStoredAuth()
    if (!auth) {
      router.push('/login')
      return
    }
    setUser(auth.user)
  }, [router])

  const handleSubscribe = async () => {
    setIsLoading(true)
    setTimeout(() => {
      setIsLoading(false)
      alert('Wikie Plus üyelik başarıyla aktifleştirildi!')
    }, 2000)
  }

  if (!user) {
    return (
      <div className="min-h-screen bg-[var(--bg-primary)] flex items-center justify-center">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-[var(--accent)]"></div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-[var(--bg-primary)]">
      <div className="absolute inset-0 opacity-30">
        <div className="absolute inset-0" style={{
          backgroundImage: `url("data:image/svg+xml,%3Csvg width='60' height='60' viewBox='0 0 60 60' xmlns='http://www.w3.org/2000/svg'%3E%3Cg fill='none' fill-rule='evenodd'%3E%3Cg fill='%23${getComputedStyle(document.documentElement).getPropertyValue('--accent').replace('#', '')}' fill-opacity='0.05'%3E%3Ccircle cx='30' cy='30' r='2'/%3E%3C/g%3E%3C/g%3E%3C/svg%3E")`,
          backgroundSize: '60px 60px'
        }}></div>
      </div>
      
      <div className="relative">
        <div className="container mx-auto px-6 py-20">
          <div className="text-center mb-20">
            <div className="inline-flex items-center gap-3 bg-[var(--bg-secondary)]/80 backdrop-blur-xl border border-[var(--border-primary)]/30 rounded-full px-8 py-4 mb-8">
              <div className="w-3 h-3 bg-[var(--accent)] rounded-full animate-pulse"></div>
              <span className="text-[var(--text-primary)] font-semibold text-lg">Premium Deneyim</span>
            </div>
            
            <h1 className="text-7xl md:text-8xl font-black text-[var(--text-primary)] mb-8 tracking-tight">
              <span className="bg-gradient-to-r from-[var(--accent)] to-[var(--accent)]/70 bg-clip-text text-transparent">
                Wikie Plus
              </span>
            </h1>
            
            <p className="text-2xl text-[var(--text-secondary)] mb-16 max-w-4xl mx-auto leading-relaxed">
              Manga okuma deneyiminizi tamamen değiştirecek premium özelliklerle tanışın
            </p>
          </div>

          <div className="max-w-7xl mx-auto">
            <div className="grid lg:grid-cols-2 gap-12 items-start">
              <div className="space-y-8">
                <div className="bg-[var(--bg-secondary)]/80 backdrop-blur-xl border border-[var(--border-primary)]/50 rounded-3xl p-8 hover:border-[var(--accent)]/50 transition-all duration-500 group hover:bg-[var(--bg-secondary)]">
                  <div className="flex items-start gap-6">
                    <div className="w-16 h-16 bg-gradient-to-br from-[var(--accent)] to-[var(--accent)]/70 rounded-2xl flex items-center justify-center group-hover:scale-110 transition-transform duration-300">
                      <span className="text-2xl">🎭</span>
                    </div>
                    <div>
                      <h3 className="text-2xl font-bold text-[var(--text-primary)] mb-3">Hareketli Profil ve Banner</h3>
                      <p className="text-[var(--text-secondary)] text-lg leading-relaxed">Profilinizi ve banner'ınızı hareketli GIF'lerle kişiselleştirin. Diğer kullanıcılar arasında öne çıkın ve benzersiz bir kimlik yaratın.</p>
                    </div>
                  </div>
                </div>

                <div className="bg-[var(--bg-secondary)]/80 backdrop-blur-xl border border-[var(--border-primary)]/50 rounded-3xl p-8 hover:border-[var(--accent)]/50 transition-all duration-500 group hover:bg-[var(--bg-secondary)]">
                  <div className="flex items-start gap-6">
                    <div className="w-16 h-16 bg-gradient-to-br from-[var(--accent)] to-[var(--accent)]/70 rounded-2xl flex items-center justify-center group-hover:scale-110 transition-transform duration-300">
                      <span className="text-2xl">👑</span>
                    </div>
                    <div>
                      <h3 className="text-2xl font-bold text-[var(--text-primary)] mb-3">Sana Özel Premium Rozeti</h3>
                      <p className="text-[var(--text-secondary)] text-lg leading-relaxed">Profilinizde sadece size özel premium rozeti ile prestijinizi gösterin. Herkes premium üye olduğunuzu bilsin.</p>
                    </div>
                  </div>
                </div>

                <div className="bg-[var(--bg-secondary)]/80 backdrop-blur-xl border border-[var(--border-primary)]/50 rounded-3xl p-8 hover:border-[var(--accent)]/50 transition-all duration-500 group hover:bg-[var(--bg-secondary)]">
                  <div className="flex items-start gap-6">
                    <div className="w-16 h-16 bg-gradient-to-br from-[var(--accent)] to-[var(--accent)]/70 rounded-2xl flex items-center justify-center group-hover:scale-110 transition-transform duration-300">
                      <span className="text-2xl">⚡</span>
                    </div>
                    <div>
                      <h3 className="text-2xl font-bold text-[var(--text-primary)] mb-3">Puan Çarpanı 2x</h3>
                      <p className="text-[var(--text-secondary)] text-lg leading-relaxed">Tüm aktivitelerinizden 2 kat daha fazla puan kazanın. Liderlik tablosunda hızla yükselip en üst sıralara çıkın.</p>
                    </div>
                  </div>
                </div>

                <div className="bg-[var(--bg-secondary)]/80 backdrop-blur-xl border border-[var(--border-primary)]/50 rounded-3xl p-8 hover:border-[var(--accent)]/50 transition-all duration-500 group hover:bg-[var(--bg-secondary)]">
                  <div className="flex items-start gap-6">
                    <div className="w-16 h-16 bg-gradient-to-br from-[var(--accent)] to-[var(--accent)]/70 rounded-2xl flex items-center justify-center group-hover:scale-110 transition-transform duration-300">
                      <span className="text-2xl">🎨</span>
                    </div>
                    <div>
                      <h3 className="text-2xl font-bold text-[var(--text-primary)] mb-3">Birden Fazla Tema Kullanımı</h3>
                      <p className="text-[var(--text-secondary)] text-lg leading-relaxed">Aynı anda birden fazla temayı karıştırarak kullanın. Kendi benzersiz görünümünüzü yaratın ve deneyiminizi kişiselleştirin.</p>
                    </div>
                  </div>
                </div>

                <div className="bg-[var(--bg-secondary)]/80 backdrop-blur-xl border border-[var(--border-primary)]/50 rounded-3xl p-8 hover:border-[var(--accent)]/50 transition-all duration-500 group hover:bg-[var(--bg-secondary)]">
                  <div className="flex items-start gap-6">
                    <div className="w-16 h-16 bg-gradient-to-br from-[var(--accent)] to-[var(--accent)]/70 rounded-2xl flex items-center justify-center group-hover:scale-110 transition-transform duration-300">
                      <span className="text-2xl">🎮</span>
                    </div>
                    <div>
                      <h3 className="text-2xl font-bold text-[var(--text-primary)] mb-3">Discord'da Özel Rol</h3>
                      <p className="text-[var(--text-secondary)] text-lg leading-relaxed">Discord sunucumuzda özel premium rolü alın ve premium kanallarına erişim kazanın. VIP muamelesi görün.</p>
                    </div>
                  </div>
                </div>

                <div className="bg-[var(--bg-secondary)]/80 backdrop-blur-xl border border-[var(--border-primary)]/50 rounded-3xl p-8 hover:border-[var(--accent)]/50 transition-all duration-500 group hover:bg-[var(--bg-secondary)]">
                  <div className="flex items-start gap-6">
                    <div className="w-16 h-16 bg-gradient-to-br from-[var(--accent)] to-[var(--accent)]/70 rounded-2xl flex items-center justify-center group-hover:scale-110 transition-transform duration-300">
                      <span className="text-2xl">💬</span>
                    </div>
                    <div>
                      <h3 className="text-2xl font-bold text-[var(--text-primary)] mb-3">Yorumlarda Öne Çık</h3>
                      <p className="text-[var(--text-secondary)] text-lg leading-relaxed">Yorumlarınız özel premium işaretiyle vurgulanır ve diğer yorumlardan önce gösterilir. Sesinizi duyurun.</p>
                    </div>
                  </div>
                </div>
              </div>

              <div className="lg:sticky lg:top-8">
                <div className="bg-[var(--bg-secondary)]/90 backdrop-blur-xl border-2 border-[var(--accent)]/50 rounded-3xl p-10 shadow-2xl shadow-[var(--accent)]/10">
                  <div className="text-center mb-10">
                    <div className="inline-flex items-center gap-2 bg-[var(--accent)] text-white px-6 py-2 rounded-full text-sm font-bold mb-6">
                      <span className="w-2 h-2 bg-white rounded-full animate-pulse"></span>
                      Premium Plan
                    </div>
                    
                    <h2 className="text-4xl font-black text-[var(--text-primary)] mb-4">Wikie Plus</h2>
                    
                    <div className="flex items-baseline justify-center gap-2 mb-8">
                      <span className="text-6xl font-black text-[var(--accent)]">₺50</span>
                      <span className="text-2xl text-[var(--text-secondary)]">/ay</span>
                    </div>
                  </div>

                  <div className="space-y-4 mb-10">
                    <div className="flex items-center gap-4">
                      <div className="w-6 h-6 bg-[var(--accent)] rounded-full flex items-center justify-center">
                        <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 20 20">
                          <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" />
                        </svg>
                      </div>
                      <span className="text-[var(--text-primary)] text-lg">Hareketli profil ve banner</span>
                    </div>
                    <div className="flex items-center gap-4">
                      <div className="w-6 h-6 bg-[var(--accent)] rounded-full flex items-center justify-center">
                        <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 20 20">
                          <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" />
                        </svg>
                      </div>
                      <span className="text-[var(--text-primary)] text-lg">Sana özel premium rozeti</span>
                    </div>
                    <div className="flex items-center gap-4">
                      <div className="w-6 h-6 bg-[var(--accent)] rounded-full flex items-center justify-center">
                        <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 20 20">
                          <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" />
                        </svg>
                      </div>
                      <span className="text-[var(--text-primary)] text-lg">Puan çarpanı 2x</span>
                    </div>
                    <div className="flex items-center gap-4">
                      <div className="w-6 h-6 bg-[var(--accent)] rounded-full flex items-center justify-center">
                        <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 20 20">
                          <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" />
                        </svg>
                      </div>
                      <span className="text-[var(--text-primary)] text-lg">Birden fazla tema kullanımı</span>
                    </div>
                    <div className="flex items-center gap-4">
                      <div className="w-6 h-6 bg-[var(--accent)] rounded-full flex items-center justify-center">
                        <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 20 20">
                          <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" />
                        </svg>
                      </div>
                      <span className="text-[var(--text-primary)] text-lg">Discord'da özel rol</span>
                    </div>
                    <div className="flex items-center gap-4">
                      <div className="w-6 h-6 bg-[var(--accent)] rounded-full flex items-center justify-center">
                        <svg className="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 20 20">
                          <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" />
                        </svg>
                      </div>
                      <span className="text-[var(--text-primary)] text-lg">Yorumlarda öne çık</span>
                    </div>
                  </div>

                  <button
                    onClick={handleSubscribe}
                    disabled={isLoading}
                    className="w-full bg-[var(--accent)] hover:bg-[var(--accent)]/90 text-white py-5 rounded-2xl font-bold text-xl transition-all duration-300 shadow-2xl shadow-[var(--accent)]/20 hover:shadow-[var(--accent)]/40 hover:scale-105 disabled:opacity-50 disabled:cursor-not-allowed disabled:hover:scale-100 relative overflow-hidden group"
                  >
                    <div className="absolute inset-0 bg-gradient-to-r from-white/0 via-white/20 to-white/0 -skew-x-12 -translate-x-full group-hover:translate-x-full transition-transform duration-1000"></div>
                    <div className="relative flex items-center justify-center gap-3">
                      {isLoading ? (
                        <>
                          <div className="animate-spin rounded-full h-6 w-6 border-b-2 border-white"></div>
                          İşleniyor...
                        </>
                      ) : (
                        <>
                          <svg className="w-6 h-6" fill="currentColor" viewBox="0 0 24 24">
                            <path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z"/>
                          </svg>
                          Wikie Plus'a Geç
                        </>
                      )}
                    </div>
                  </button>

                  <div className="text-center mt-6">
                    <p className="text-[var(--text-passive)] text-sm">
                      İstediğin zaman iptal edebilirsin
                    </p>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}
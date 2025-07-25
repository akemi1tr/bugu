'use client'

import { useState } from 'react'

interface ContactMessage {
  id: string
  name: string
  email: string
  topic: string
  message: string
  date: string
  status: 'new' | 'read' | 'replied'
}

export default function ContactPage() {
  const [messages, setMessages] = useState<ContactMessage[]>([
    {
      id: '1',
      name: 'Ahmet Yılmaz',
      email: 'ahmet@example.com',
      topic: 'Teknik Sorun',
      message: 'Siteye giriş yaparken sürekli hata alıyorum. Şifremi sıfırladım ama yine aynı sorun devam ediyor.',
      date: '08.01.2025',
      status: 'new'
    },
    {
      id: '2',
      name: 'Zeynep Kaya',
      email: 'zeynep@example.com',
      topic: 'Seri Önerisi',
      message: 'Merhaba, romantik komedi türünde yeni seriler ekleyebilir misiniz? Özellikle Kore dizileri çok seviyorum.',
      date: '08.01.2025',
      status: 'read'
    },
    {
      id: '3',
      name: 'Mehmet Demir',
      email: 'mehmet@example.com',
      topic: 'Hesap Yönetimi',
      message: 'Premium hesabımı iptal etmek istiyorum. Nasıl yapabilirim?',
      date: '07.01.2025',
      status: 'replied'
    },
    {
      id: '4',
      name: 'Ayşe Özkan',
      email: 'ayse@example.com',
      topic: 'Diğer',
      message: 'Çeviri kalitesi çok iyi, ekibinizi tebrik ederim.',
      date: '06.01.2025',
      status: 'new'
    },
    {
      id: '5',
      name: 'Can Yıldız',
      email: 'can@example.com',
      topic: 'Teknik Sorun',
      message: 'Mobil uygulamada video oynatma sorunu yaşıyorum.',
      date: '06.01.2025',
      status: 'read'
    }
  ])

  const [selectedMessage, setSelectedMessage] = useState<ContactMessage | null>(null)
  const [statusFilter, setStatusFilter] = useState<'all' | 'new' | 'read' | 'replied'>('all')
  const [topicFilter, setTopicFilter] = useState<string>('all')
  const [searchQuery, setSearchQuery] = useState<string>('')

  const getStatusColor = (status: string) => {
    switch (status) {
      case 'new':
        return 'bg-blue-500 text-white'
      case 'read':
        return 'bg-yellow-500 text-white'
      case 'replied':
        return 'bg-green-500 text-white'
      default:
        return 'bg-gray-500 text-white'
    }
  }

  const getStatusText = (status: string) => {
    switch (status) {
      case 'new':
        return 'Yeni'
      case 'read':
        return 'Okundu'
      case 'replied':
        return 'Yanıtlandı'
      default:
        return 'Bilinmiyor'
    }
  }

  const openMessageModal = (message: ContactMessage) => {
    setSelectedMessage(message)
    
    if (message.status === 'new') {
      setMessages(messages.map(msg =>
        msg.id === message.id ? { ...msg, status: 'read' } : msg
      ))
    }
  }

  const updateMessageStatus = (id: string, status: 'new' | 'read' | 'replied') => {
    setMessages(messages.map(msg =>
      msg.id === id ? { ...msg, status } : msg
    ))
    if (selectedMessage && selectedMessage.id === id) {
      setSelectedMessage({ ...selectedMessage, status })
    }
  }

  const filteredMessages = messages.filter(message => {
    const statusMatch = statusFilter === 'all' || message.status === statusFilter
    const topicMatch = topicFilter === 'all' || message.topic === topicFilter
    const searchMatch = searchQuery === '' ||
      message.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
      message.email.toLowerCase().includes(searchQuery.toLowerCase())
    return statusMatch && topicMatch && searchMatch
  })

  const newMessagesCount = messages.filter(msg => msg.status === 'new').length
  const topics = [...new Set(messages.map(msg => msg.topic))]

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-[var(--text-primary)]">İletişim Mesajları</h1>
          <p className="text-[var(--text-secondary)]">Contact formundan gelen mesajlar</p>
        </div>
        {newMessagesCount > 0 && (
          <div className="bg-blue-500 text-white px-3 py-1 rounded-full text-sm">
            {newMessagesCount} yeni
          </div>
        )}
      </div>

      <div className="bg-gradient-to-r from-[var(--bg-secondary)] to-[var(--bg-tertiary)] rounded-xl p-6 border border-[var(--border-primary)]/30 shadow-lg">
        <div className="flex items-center gap-3 mb-4">
          <div className="w-8 h-8 bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] rounded-lg flex items-center justify-center">
            <svg className="w-4 h-4 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M3 4a1 1 0 011-1h16a1 1 0 011 1v2.586a1 1 0 01-.293.707l-6.414 6.414a1 1 0 00-.293.707V17l-4 4v-6.586a1 1 0 00-.293-.707L3.293 7.293A1 1 0 013 6.586V4z" />
            </svg>
          </div>
          <h3 className="text-lg font-semibold text-[var(--text-primary)]">Filtrele</h3>
        </div>
        
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4 mb-4">
          <div>
            <label className="text-sm font-medium text-[var(--text-secondary)] mb-2 block">İsim / E-posta Ara</label>
            <div className="relative">
              <input
                type="text"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="İsim veya e-posta ara..."
                className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-lg px-4 py-2.5 pl-10 text-sm text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
              />
              <svg className="w-4 h-4 text-[var(--text-passive)] absolute left-3 top-1/2 transform -translate-y-1/2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
              </svg>
            </div>
          </div>
          
          <div>
            <label className="text-sm font-medium text-[var(--text-secondary)] mb-2 block">Durum</label>
            <select
              value={statusFilter}
              onChange={(e) => setStatusFilter(e.target.value as any)}
              className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-lg px-4 py-2.5 text-sm text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
            >
              <option value="all">Tümü</option>
              <option value="new">Yeni</option>
              <option value="read">Okundu</option>
              <option value="replied">Yanıtlandı</option>
            </select>
          </div>
          
          <div>
            <label className="text-sm font-medium text-[var(--text-secondary)] mb-2 block">Konu</label>
            <select
              value={topicFilter}
              onChange={(e) => setTopicFilter(e.target.value)}
              className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-lg px-4 py-2.5 text-sm text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
            >
              <option value="all">Tümü</option>
              {topics.map(topic => (
                <option key={topic} value={topic}>{topic}</option>
              ))}
            </select>
          </div>
          
          <div className="flex flex-col justify-end">
            <button
              onClick={() => {
                setStatusFilter('all')
                setTopicFilter('all')
                setSearchQuery('')
              }}
              className="bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] text-white px-4 py-2.5 rounded-lg text-sm font-medium hover:shadow-lg transition-all duration-300 flex items-center justify-center gap-2"
            >
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
              </svg>
              Temizle
            </button>
          </div>
        </div>
        
        <div className="flex items-center justify-between pt-3 border-t border-[var(--border-primary)]/20">
          <div className="text-sm text-[var(--text-passive)]">
            <span className="font-medium text-[var(--text-primary)]">{filteredMessages.length}</span> mesaj gösteriliyor
          </div>
          <div className="flex items-center gap-2 text-xs text-[var(--text-passive)]">
            <div className="w-2 h-2 bg-green-500 rounded-full"></div>
            <span>Filtre aktif</span>
          </div>
        </div>
      </div>

      <div className="space-y-3">
        {filteredMessages.map((message) => (
          <div
            key={message.id}
            className="bg-[var(--bg-secondary)] rounded-lg p-4 border border-[var(--border-primary)]/20 hover:border-[var(--accent)]/50 transition-all cursor-pointer"
            onClick={() => openMessageModal(message)}
          >
            <div className="flex items-center justify-between mb-2">
              <div className="flex items-center gap-3">
                <div className="w-8 h-8 bg-[var(--accent)] rounded-full flex items-center justify-center text-white text-sm font-semibold">
                  {message.name.charAt(0)}
                </div>
                <div>
                  <h3 className="font-medium text-[var(--text-primary)]">{message.name}</h3>
                  <p className="text-sm text-[var(--text-secondary)]">{message.email}</p>
                </div>
              </div>
              <div className="flex items-center gap-2">
                <span className={`px-2 py-1 rounded text-xs ${getStatusColor(message.status)}`}>
                  {getStatusText(message.status)}
                </span>
                <span className="text-xs text-[var(--text-passive)]">{message.date}</span>
              </div>
            </div>
            
            <div className="mb-2">
              <span className="text-sm font-medium text-[var(--accent)]">{message.topic}</span>
            </div>
            
            <p className="text-sm text-[var(--text-secondary)] line-clamp-2">
              {message.message}
            </p>
          </div>
        ))}
      </div>

      {selectedMessage && (
        <div className="fixed inset-0 bg-black/50 z-50 flex items-center justify-center p-4">
          <div className="bg-[var(--bg-secondary)] rounded-lg p-6 w-full max-w-lg">
            <div className="flex items-center justify-between mb-4">
              <h2 className="text-lg font-bold text-[var(--text-primary)]">Mesaj Detayı</h2>
              <button
                onClick={() => setSelectedMessage(null)}
                className="text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
              >
                ✕
              </button>
            </div>

            <div className="space-y-4">
              <div className="flex items-center gap-3">
                <div className="w-10 h-10 bg-[var(--accent)] rounded-full flex items-center justify-center text-white font-semibold">
                  {selectedMessage.name.charAt(0)}
                </div>
                <div>
                  <h3 className="font-medium text-[var(--text-primary)]">{selectedMessage.name}</h3>
                  <p className="text-sm text-[var(--text-secondary)]">{selectedMessage.email}</p>
                </div>
              </div>

              <div>
                <p className="text-sm font-medium text-[var(--accent)] mb-1">Konu: {selectedMessage.topic}</p>
                <p className="text-sm text-[var(--text-passive)]">{selectedMessage.date}</p>
              </div>

              <div className="bg-[var(--bg-tertiary)] rounded-lg p-3">
                <p className="text-[var(--text-primary)]">{selectedMessage.message}</p>
              </div>

              <div className="flex gap-2">
                <button
                  onClick={() => {
                    updateMessageStatus(selectedMessage.id, 'replied')
                    setSelectedMessage(null)
                  }}
                  className="flex-1 bg-green-500 text-white py-2 px-4 rounded-lg hover:bg-green-600 transition-colors"
                >
                  Yanıtlandı
                </button>
                <button
                  onClick={() => {
                    updateMessageStatus(selectedMessage.id, 'read')
                    setSelectedMessage(null)
                  }}
                  className="flex-1 bg-yellow-500 text-white py-2 px-4 rounded-lg hover:bg-yellow-600 transition-colors"
                >
                  Okundu
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}
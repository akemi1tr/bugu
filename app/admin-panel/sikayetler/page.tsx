'use client';

import { useState, useEffect } from 'react';
import { motion } from 'framer-motion';
import Link from 'next/link';
import {
  MessageSquareWarning,
  Search,
  Filter,
  Eye,
  EyeOff,
  CheckCircle,
  XCircle,
  MoreVertical,
  Flag,
  User,
  Calendar,
  AlertTriangle,
  Trash2,
  MessageCircle,
  Clock,
  Ban,
  Shield,
  ExternalLink,
  Download,
  RefreshCw,
  UserX,
  FileText,
  TrendingUp,
  AlertCircle,
  Settings,
  Archive,
  Target,
  Zap
} from 'lucide-react';

interface Complaint {
  id: number;
  reportedCommentId: number;
  reportedUsername: string;
  reportedUserAvatar: string;
  reporterUsername: string;
  reporterAvatar: string;
  reason: string;
  commentContent: string;
  seriesTitle: string;
  chapterNumber: number;
  reportDate: string;
  status: 'pending' | 'resolved' | 'dismissed';
  adminNote?: string;
  resolvedBy?: string;
  resolvedDate?: string;
}

export default function ComplaintsPage() {
  const [complaints, setComplaints] = useState<Complaint[]>([]);
  const [loading, setLoading] = useState(true);
  const [searchTerm, setSearchTerm] = useState('');
  const [filterStatus, setFilterStatus] = useState<string>('all');
  const [filterReason, setFilterReason] = useState<string>('all');
  const [sortBy, setSortBy] = useState<'newest' | 'oldest' | 'priority'>('newest');
  const [selectedComplaint, setSelectedComplaint] = useState<Complaint | null>(null);
  const [showDetailModal, setShowDetailModal] = useState(false);
  const [showActionMenu, setShowActionMenu] = useState<number | null>(null);
  const [showBulkActions, setShowBulkActions] = useState(false);
  const [selectedComplaints, setSelectedComplaints] = useState<number[]>([]);
  const [adminNote, setAdminNote] = useState('');
  const [showExportModal, setShowExportModal] = useState(false);
  const [showStatsModal, setShowStatsModal] = useState(false);
  const [refreshing, setRefreshing] = useState(false);

  useEffect(() => {
   
    setTimeout(() => {
      const mockComplaints: Complaint[] = [
        {
          id: 1,
          reportedCommentId: 1,
          reportedUsername: 'Hic_Kimse',
          reportedUserAvatar: 'https://ui-avatars.com/api/?name=HI&background=facc15&color=000',
          reporterUsername: 'Sekekama',
          reporterAvatar: 'https://ui-avatars.com/api/?name=SE&background=f87171&color=fff',
          reason: 'Spoiler',
          commentContent: 'Bu bir spoiler içeren yorumdur. İçeriği görmek için tıklayın.',
          seriesTitle: 'Solo Leveling',
          chapterNumber: 180,
          reportDate: '2025-01-05T14:30:00Z',
          status: 'pending'
        },
        {
          id: 2,
          reportedCommentId: 3,
          reportedUsername: 'erd',
          reportedUserAvatar: 'https://ui-avatars.com/api/?name=ER&background=4fd1c5&color=fff',
          reporterUsername: 'Cokkucukayran',
          reporterAvatar: 'https://ui-avatars.com/api/?name=CO&background=95e1d3&color=000',
          reason: 'Uygunsuz İçerik',
          commentContent: 'Ben bir Wikie üyesiyim!',
          seriesTitle: 'Tower of God',
          chapterNumber: 580,
          reportDate: '2025-01-05T12:15:00Z',
          status: 'pending'
        },
        {
          id: 3,
          reportedCommentId: 5,
          reportedUsername: 'EditörBey',
          reportedUserAvatar: 'https://ui-avatars.com/api/?name=ED&background=f472b6&color=fff',
          reporterUsername: 'TestUser',
          reporterAvatar: 'https://ui-avatars.com/api/?name=TU&background=6366f1&color=fff',
          reason: 'Hakaret / Taciz',
          commentContent: 'Tüm düzenlemeler tamamlandı, keyifli okumalar.',
          seriesTitle: 'The Beginning After The End',
          chapterNumber: 150,
          reportDate: '2025-01-04T16:45:00Z',
          status: 'resolved',
          adminNote: 'İncelendi, uygunsuz içerik tespit edilmedi.',
          resolvedBy: 'Admin',
          resolvedDate: '2025-01-05T09:30:00Z'
        },
        {
          id: 4,
          reportedCommentId: 7,
          reportedUsername: 'SpamUser',
          reportedUserAvatar: 'https://ui-avatars.com/api/?name=SP&background=ef4444&color=fff',
          reporterUsername: 'NormalUser',
          reporterAvatar: 'https://ui-avatars.com/api/?name=NU&background=10b981&color=fff',
          reason: 'Spam',
          commentContent: 'Bu yorum spam içeriği barındırıyor ve tekrar tekrar paylaşılıyor.',
          seriesTitle: 'One Piece',
          chapterNumber: 1100,
          reportDate: '2025-01-04T10:20:00Z',
          status: 'dismissed',
          adminNote: 'Spam değil, normal yorum olarak değerlendirildi.',
          resolvedBy: 'Moderator',
          resolvedDate: '2025-01-04T18:15:00Z'
        },
        {
          id: 5,
          reportedCommentId: 9,
          reportedUsername: 'ToxicUser',
          reportedUserAvatar: 'https://ui-avatars.com/api/?name=TO&background=dc2626&color=fff',
          reporterUsername: 'GoodUser',
          reporterAvatar: 'https://ui-avatars.com/api/?name=GU&background=16a34a&color=fff',
          reason: 'Hakaret / Taciz',
          commentContent: 'Bu yorum çok kötü ve hakaret içeriyor.',
          seriesTitle: 'Attack on Titan',
          chapterNumber: 139,
          reportDate: '2025-01-05T08:20:00Z',
          status: 'pending'
        },
        {
          id: 6,
          reportedCommentId: 11,
          reportedUsername: 'FakeNews',
          reportedUserAvatar: 'https://ui-avatars.com/api/?name=FN&background=f59e0b&color=fff',
          reporterUsername: 'TruthSeeker',
          reporterAvatar: 'https://ui-avatars.com/api/?name=TS&background=3b82f6&color=fff',
          reason: 'Yanlış Bilgi',
          commentContent: 'Bu bilgiler tamamen yanlış ve yanıltıcı.',
          seriesTitle: 'Demon Slayer',
          chapterNumber: 205,
          reportDate: '2025-01-03T20:15:00Z',
          status: 'resolved',
          adminNote: 'Yanlış bilgi tespit edildi, yorum kaldırıldı.',
          resolvedBy: 'Moderator',
          resolvedDate: '2025-01-04T10:30:00Z'
        },
        {
          id: 7,
          reportedCommentId: 13,
          reportedUsername: 'OffTopic',
          reportedUserAvatar: 'https://ui-avatars.com/api/?name=OF&background=8b5cf6&color=fff',
          reporterUsername: 'OnTopic',
          reporterAvatar: 'https://ui-avatars.com/api/?name=ON&background=06b6d4&color=fff',
          reason: 'Konu Dışı',
          commentContent: 'Bu yorum konuyla alakasız ve gereksiz.',
          seriesTitle: 'Jujutsu Kaisen',
          chapterNumber: 245,
          reportDate: '2025-01-03T15:45:00Z',
          status: 'dismissed',
          adminNote: 'Konu dışı değil, genel tartışma kapsamında.',
          resolvedBy: 'Admin',
          resolvedDate: '2025-01-03T22:10:00Z'
        },
        {
          id: 8,
          reportedCommentId: 15,
          reportedUsername: 'CopyCat',
          reportedUserAvatar: 'https://ui-avatars.com/api/?name=CC&background=ec4899&color=fff',
          reporterUsername: 'Original',
          reporterAvatar: 'https://ui-avatars.com/api/?name=OR&background=84cc16&color=fff',
          reason: 'Telif Hakkı İhlali',
          commentContent: 'Bu içerik başka yerden kopyalanmış.',
          seriesTitle: 'My Hero Academia',
          chapterNumber: 410,
          reportDate: '2025-01-02T11:30:00Z',
          status: 'pending'
        }
      ];
      setComplaints(mockComplaints);
      setLoading(false);
    }, 500);
  }, []);

  
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      const target = event.target as Element;
      if (!target.closest('.action-menu-container')) {
        setShowActionMenu(null);
      }
    };

    document.addEventListener('click', handleClickOutside);
    return () => {
      document.removeEventListener('click', handleClickOutside);
    };
  }, []);

  const filteredComplaints = complaints.filter(complaint => {
    const matchesSearch =
      complaint.reportedUsername.toLowerCase().includes(searchTerm.toLowerCase()) ||
      complaint.reporterUsername.toLowerCase().includes(searchTerm.toLowerCase()) ||
      complaint.reason.toLowerCase().includes(searchTerm.toLowerCase()) ||
      complaint.seriesTitle.toLowerCase().includes(searchTerm.toLowerCase()) ||
      complaint.commentContent.toLowerCase().includes(searchTerm.toLowerCase());
    
    const matchesStatus = filterStatus === 'all' || complaint.status === filterStatus;
    const matchesReason = filterReason === 'all' || complaint.reason === filterReason;
    
    return matchesSearch && matchesStatus && matchesReason;
  });

  const sortedComplaints = [...filteredComplaints].sort((a, b) => {
    switch (sortBy) {
      case 'oldest':
        return new Date(a.reportDate).getTime() - new Date(b.reportDate).getTime();
      case 'priority':
        const priorityOrder = { pending: 3, resolved: 1, dismissed: 2 };
        return priorityOrder[b.status] - priorityOrder[a.status];
      default: 
        return new Date(b.reportDate).getTime() - new Date(a.reportDate).getTime();
    }
  });

  const getStatusColor = (status: string) => {
    switch (status) {
      case 'pending':
        return 'text-orange-400 bg-orange-500/20';
      case 'resolved':
        return 'text-green-400 bg-green-500/20';
      case 'dismissed':
        return 'text-gray-400 bg-gray-500/20';
      default:
        return 'text-gray-400 bg-gray-500/20';
    }
  };

  const getStatusText = (status: string) => {
    switch (status) {
      case 'pending':
        return 'Beklemede';
      case 'resolved':
        return 'Çözüldü';
      case 'dismissed':
        return 'Reddedildi';
      default:
        return 'Bilinmiyor';
    }
  };

  const formatDate = (dateStr: string) => {
    const date = new Date(dateStr);
    const now = new Date();
    const diffInHours = Math.floor((now.getTime() - date.getTime()) / (1000 * 60 * 60));
    
    if (diffInHours < 1) return 'Az önce';
    if (diffInHours < 24) return `${diffInHours} saat önce`;
    if (diffInHours < 168) return `${Math.floor(diffInHours / 24)} gün önce`;
    
    return date.toLocaleDateString('tr-TR', {
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit'
    });
  };

  const handleResolveComplaint = (complaintId: number, action: 'resolve' | 'dismiss') => {
    setComplaints(prev => prev.map(complaint =>
      complaint.id === complaintId
        ? {
            ...complaint,
            status: action === 'resolve' ? 'resolved' : 'dismissed',
            adminNote: adminNote || (action === 'resolve' ? 'Şikayet incelendi ve çözüldü.' : 'Şikayet incelendi ve reddedildi.'),
            resolvedBy: 'Admin',
            resolvedDate: new Date().toISOString()
          }
        : complaint
    ));
    setShowActionMenu(null);
    setAdminNote('');
  };

  const handleDeleteComplaint = (complaintId: number) => {
    setComplaints(prev => prev.filter(complaint => complaint.id !== complaintId));
    setShowActionMenu(null);
  };

  const handleDeleteComment = (complaintId: number) => {
  
    setComplaints(prev => prev.map(complaint =>
      complaint.id === complaintId
        ? {
            ...complaint,
            status: 'resolved' as const,
            adminNote: 'Şikayet edilen yorum admin tarafından silindi.',
            resolvedBy: 'Admin',
            resolvedDate: new Date().toISOString()
          }
        : complaint
    ));
  };

  
  const handleRefresh = async () => {
    setRefreshing(true);
   
    setTimeout(() => {
      setRefreshing(false);
    }, 1000);
  };

  const handleBulkAction = (action: 'resolve' | 'dismiss' | 'delete') => {
    if (selectedComplaints.length === 0) return;

    setComplaints(prev => {
      if (action === 'delete') {
        return prev.filter(complaint => !selectedComplaints.includes(complaint.id));
      } else {
        return prev.map(complaint =>
          selectedComplaints.includes(complaint.id)
            ? {
                ...complaint,
                status: action === 'resolve' ? 'resolved' : 'dismissed',
                adminNote: action === 'resolve' ? 'Toplu işlem ile çözüldü.' : 'Toplu işlem ile reddedildi.',
                resolvedBy: 'Admin',
                resolvedDate: new Date().toISOString()
              }
            : complaint
        );
      }
    });
    setSelectedComplaints([]);
    setShowBulkActions(false);
  };

  const handleSelectComplaint = (complaintId: number) => {
    setSelectedComplaints(prev =>
      prev.includes(complaintId)
        ? prev.filter(id => id !== complaintId)
        : [...prev, complaintId]
    );
  };

  const handleSelectAll = () => {
    if (selectedComplaints.length === sortedComplaints.length) {
      setSelectedComplaints([]);
    } else {
      setSelectedComplaints(sortedComplaints.map(c => c.id));
    }
  };

  const exportComplaints = () => {
    const csvContent = [
      ['ID', 'Şikayet Eden', 'Şikayet Edilen', 'Sebep', 'Durum', 'Seri', 'Tarih'].join(','),
      ...sortedComplaints.map(complaint => [
        complaint.id,
        complaint.reporterUsername,
        complaint.reportedUsername,
        complaint.reason,
        getStatusText(complaint.status),
        complaint.seriesTitle,
        formatDate(complaint.reportDate)
      ].join(','))
    ].join('\n');

    const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
    const link = document.createElement('a');
    const url = URL.createObjectURL(blob);
    link.setAttribute('href', url);
    link.setAttribute('download', `sikayetler_${new Date().toISOString().split('T')[0]}.csv`);
    link.style.visibility = 'hidden';
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    setShowExportModal(false);
  };

 
  const uniqueReasons = [...new Set(complaints.map(c => c.reason))];

  
  const stats = {
    totalComplaints: complaints.length,
    pendingComplaints: complaints.filter(c => c.status === 'pending').length,
    resolvedComplaints: complaints.filter(c => c.status === 'resolved').length,
    dismissedComplaints: complaints.filter(c => c.status === 'dismissed').length,
    todayComplaints: complaints.filter(c => {
      const today = new Date().toDateString();
      return new Date(c.reportDate).toDateString() === today;
    }).length,
    mostReportedReason: uniqueReasons.length > 0 ? uniqueReasons.reduce((a, b) =>
      complaints.filter(c => c.reason === a).length > complaints.filter(c => c.reason === b).length ? a : b
    ) : 'N/A',
    averageResolutionTime: (() => {
      const resolvedComplaints = complaints.filter(c => c.resolvedDate);
      if (resolvedComplaints.length === 0) return 0;
      
      const totalTime = resolvedComplaints.reduce((acc, c) => {
        const reportTime = new Date(c.reportDate).getTime();
        const resolveTime = new Date(c.resolvedDate!).getTime();
        return acc + (resolveTime - reportTime);
      }, 0);
      
      return totalTime / resolvedComplaints.length / (1000 * 60 * 60); // saat cinsinden
    })()
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-[var(--accent)]"></div>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        className="bg-[var(--bg-secondary)] rounded-2xl p-6 border border-[var(--border-primary)]"
      >
        <div className="flex flex-col lg:flex-row justify-between items-start lg:items-center gap-4">
          <div>
            <h1 className="text-3xl font-bold text-[var(--text-primary)] mb-2">Şikayetler</h1>
            <p className="text-[var(--text-secondary)]">Kullanıcı şikayetlerini yönetin ve inceleyin</p>
          </div>
          
          {/* Header Butonları */}
          <div className="flex flex-wrap gap-3">
            <button
              onClick={handleRefresh}
              disabled={refreshing}
              className="flex items-center gap-2 px-4 py-2 bg-[var(--bg-tertiary)] hover:bg-[var(--bg-quaternary)] border border-[var(--border-primary)] rounded-xl transition-all duration-200 text-[var(--text-primary)] disabled:opacity-50"
            >
              <RefreshCw className={`w-4 h-4 ${refreshing ? 'animate-spin' : ''}`} />
              Yenile
            </button>
            
            {selectedComplaints.length > 0 && (
              <button
                onClick={() => setShowBulkActions(!showBulkActions)}
                className="flex items-center gap-2 px-4 py-2 bg-orange-500/10 hover:bg-orange-500/20 border border-orange-500/30 rounded-xl transition-all duration-200 text-orange-400"
              >
                <Settings className="w-4 h-4" />
                Toplu İşlem ({selectedComplaints.length})
              </button>
            )}
          </div>
        </div>
        
        {/* Toplu İşlem Menüsü */}
        {showBulkActions && selectedComplaints.length > 0 && (
          <motion.div
            initial={{ opacity: 0, height: 0 }}
            animate={{ opacity: 1, height: 'auto' }}
            exit={{ opacity: 0, height: 0 }}
            className="mt-4 p-4 bg-[var(--bg-tertiary)] rounded-xl border border-[var(--border-primary)]"
          >
            <div className="flex flex-wrap gap-3">
              <button
                onClick={() => handleBulkAction('resolve')}
                className="flex items-center gap-2 px-4 py-2 bg-green-500/10 hover:bg-green-500/20 border border-green-500/30 rounded-lg transition-all duration-200 text-green-400"
              >
                <CheckCircle className="w-4 h-4" />
                Tümünü Çöz
              </button>
              
              <button
                onClick={() => handleBulkAction('dismiss')}
                className="flex items-center gap-2 px-4 py-2 bg-gray-500/10 hover:bg-gray-500/20 border border-gray-500/30 rounded-lg transition-all duration-200 text-gray-400"
              >
                <XCircle className="w-4 h-4" />
                Tümünü Reddet
              </button>
              
              <button
                onClick={() => handleBulkAction('delete')}
                className="flex items-center gap-2 px-4 py-2 bg-red-500/10 hover:bg-red-500/20 border border-red-500/30 rounded-lg transition-all duration-200 text-red-400"
              >
                <Trash2 className="w-4 h-4" />
                Tümünü Sil
              </button>
              
              <button
                onClick={() => setSelectedComplaints([])}
                className="flex items-center gap-2 px-4 py-2 bg-[var(--bg-quaternary)] hover:bg-[var(--bg-primary)] border border-[var(--border-primary)] rounded-lg transition-all duration-200 text-[var(--text-secondary)]"
              >
                Seçimi Temizle
              </button>
            </div>
          </motion.div>
        )}
      </motion.div>

      {/* İstatistikler */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.1 }}
        className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6"
      >
        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-[var(--text-secondary)] text-sm">Toplam Şikayet</p>
              <p className="text-2xl font-bold text-[var(--text-primary)]">{complaints.length}</p>
            </div>
            <div className="p-3 bg-blue-500/20 rounded-xl">
              <MessageSquareWarning className="w-6 h-6 text-blue-400" />
            </div>
          </div>
        </div>

        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-[var(--text-secondary)] text-sm">Beklemede</p>
              <p className="text-2xl font-bold text-[var(--text-primary)]">
                {complaints.filter(c => c.status === 'pending').length}
              </p>
            </div>
            <div className="p-3 bg-orange-500/20 rounded-xl">
              <Clock className="w-6 h-6 text-orange-400" />
            </div>
          </div>
        </div>

        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-[var(--text-secondary)] text-sm">Çözüldü</p>
              <p className="text-2xl font-bold text-[var(--text-primary)]">
                {complaints.filter(c => c.status === 'resolved').length}
              </p>
            </div>
            <div className="p-3 bg-green-500/20 rounded-xl">
              <CheckCircle className="w-6 h-6 text-green-400" />
            </div>
          </div>
        </div>

        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-[var(--text-secondary)] text-sm">Reddedildi</p>
              <p className="text-2xl font-bold text-[var(--text-primary)]">
                {complaints.filter(c => c.status === 'dismissed').length}
              </p>
            </div>
            <div className="p-3 bg-gray-500/20 rounded-xl">
              <XCircle className="w-6 h-6 text-gray-400" />
            </div>
          </div>
        </div>
      </motion.div>

      {/* Filtreler ve Arama */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.2 }}
        className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]"
      >
        <div className="flex flex-col lg:flex-row gap-4">
          {/* Arama */}
          <div className="flex-1 relative">
            <Search className="absolute left-3 top-1/2 transform -translate-y-1/2 text-[var(--text-passive)] w-5 h-5" />
            <input
              type="text"
              placeholder="Kullanıcı adı, sebep veya seri adı ile ara..."
              value={searchTerm}
              onChange={(e) => setSearchTerm(e.target.value)}
              className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl pl-10 pr-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
            />
          </div>

          {/* Filtreler */}
          <div className="flex flex-wrap gap-3">
            <select
              value={filterStatus}
              onChange={(e) => setFilterStatus(e.target.value)}
              className="bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
            >
              <option value="all">Tüm Durumlar</option>
              <option value="pending">Beklemede</option>
              <option value="resolved">Çözüldü</option>
              <option value="dismissed">Reddedildi</option>
            </select>

            <select
              value={filterReason}
              onChange={(e) => setFilterReason(e.target.value)}
              className="bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
            >
              <option value="all">Tüm Sebepler</option>
              {uniqueReasons.map(reason => (
                <option key={reason} value={reason}>{reason}</option>
              ))}
            </select>

            <select
              value={sortBy}
              onChange={(e) => setSortBy(e.target.value as any)}
              className="bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
            >
              <option value="newest">En Yeni</option>
              <option value="oldest">En Eski</option>
              <option value="priority">Öncelik</option>
            </select>
          </div>
        </div>
      </motion.div>

      {/* Şikayet Listesi */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.3 }}
        className="bg-[var(--bg-secondary)] rounded-xl border border-[var(--border-primary)] overflow-hidden"
      >
        {/* Liste Header */}
        {sortedComplaints.length > 0 && (
          <div className="p-4 border-b border-[var(--border-primary)] bg-[var(--bg-tertiary)]">
            <div className="flex items-center gap-4">
              <label className="flex items-center gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={selectedComplaints.length === sortedComplaints.length}
                  onChange={handleSelectAll}
                  className="w-4 h-4 text-[var(--accent)] bg-[var(--bg-secondary)] border-[var(--border-primary)] rounded focus:ring-[var(--accent)] focus:ring-2"
                />
                <span className="text-sm text-[var(--text-secondary)]">
                  Tümünü Seç ({sortedComplaints.length} şikayet)
                </span>
              </label>
              
              {selectedComplaints.length > 0 && (
                <span className="text-sm text-[var(--accent)] font-medium">
                  {selectedComplaints.length} şikayet seçildi
                </span>
              )}
            </div>
          </div>
        )}

        <div className="space-y-4 p-4">
          {sortedComplaints.map((complaint) => (
            <motion.div
              key={complaint.id}
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              className={`bg-[var(--bg-tertiary)] rounded-2xl border transition-all duration-300 overflow-hidden ${
                selectedComplaints.includes(complaint.id)
                  ? 'border-[var(--accent)] bg-[var(--accent)]/5'
                  : 'border-[var(--border-primary)] hover:border-[var(--accent)]/30'
              }`}
            >
              {/* Header Kısmı */}
              <div className="bg-[var(--bg-quaternary)]/30 px-6 py-4 border-b border-[var(--border-primary)]/50">
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-4">
                    <input
                      type="checkbox"
                      checked={selectedComplaints.includes(complaint.id)}
                      onChange={() => handleSelectComplaint(complaint.id)}
                      className="w-5 h-5 text-[var(--accent)] bg-[var(--bg-secondary)] border-[var(--border-primary)] rounded focus:ring-[var(--accent)] focus:ring-2"
                    />
                    <div className="flex items-center gap-2">
                      <span className="px-3 py-1.5 rounded-full text-sm font-medium bg-red-500/20 text-red-400 border border-red-500/30">
                        {complaint.reason}
                      </span>
                      <span className={`px-3 py-1.5 rounded-full text-sm font-medium border ${getStatusColor(complaint.status)} ${
                        complaint.status === 'pending' ? 'border-orange-500/30' :
                        complaint.status === 'resolved' ? 'border-green-500/30' : 'border-gray-500/30'
                      }`}>
                        {getStatusText(complaint.status)}
                      </span>
                    </div>
                  </div>
                  
                  <div className="flex items-center gap-3">
                    <span className="text-sm text-[var(--text-passive)]">{formatDate(complaint.reportDate)}</span>
                    <div className="relative action-menu-container">
                      <button
                        onClick={() => setShowActionMenu(showActionMenu === complaint.id ? null : complaint.id)}
                        className="p-2 text-[var(--text-passive)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-quaternary)] rounded-lg transition-all duration-200"
                      >
                        <MoreVertical size={16} />
                      </button>

                      {showActionMenu === complaint.id && (
                        <div className="absolute right-0 top-full mt-2 w-56 bg-[var(--bg-secondary)] border border-[var(--border-primary)] rounded-xl shadow-xl z-50 overflow-hidden">
                          <div className="p-3">
                            <button
                              onClick={() => {
                                setSelectedComplaint(complaint);
                                setShowDetailModal(true);
                                setShowActionMenu(null);
                              }}
                              className="w-full text-left px-4 py-3 text-base hover:bg-[var(--bg-tertiary)] rounded-lg transition-colors flex items-center gap-3"
                            >
                              <Eye className="w-5 h-5 text-blue-400" />
                              Detayları Görüntüle
                            </button>
                            
                            {complaint.status === 'pending' && (
                              <>
                                <button
                                  onClick={() => handleResolveComplaint(complaint.id, 'resolve')}
                                  className="w-full text-left px-4 py-3 text-base hover:bg-green-500/20 rounded-lg transition-colors flex items-center gap-3 text-green-400"
                                >
                                  <CheckCircle className="w-5 h-5" />
                                  Çöz
                                </button>
                                <button
                                  onClick={() => handleResolveComplaint(complaint.id, 'dismiss')}
                                  className="w-full text-left px-4 py-3 text-base hover:bg-gray-500/20 rounded-lg transition-colors flex items-center gap-3 text-gray-400"
                                >
                                  <XCircle className="w-5 h-5" />
                                  Reddet
                                </button>
                              </>
                            )}
                            
                            <div className="border-t border-[var(--border-primary)] my-2"></div>
                            <button
                              onClick={() => handleDeleteComplaint(complaint.id)}
                              className="w-full text-left px-4 py-3 text-base hover:bg-red-500/20 rounded-lg transition-colors flex items-center gap-3 text-red-400"
                            >
                              <Trash2 className="w-5 h-5" />
                              Şikayeti Sil
                            </button>
                          </div>
                        </div>
                      )}
                    </div>
                  </div>
                </div>
              </div>

              {/* İçerik Kısmı */}
              <div className="p-6">
                <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
                  {/* Şikayet Eden */}
                  <div className="flex items-center gap-4">
                    <div className="relative">
                      <Link href={`/profile/${complaint.reporterUsername}`}>
                        <img
                          src={complaint.reporterAvatar}
                          alt={complaint.reporterUsername}
                          className="w-14 h-14 rounded-xl object-cover border-2 border-[var(--border-primary)] hover:border-[var(--accent)] transition-all duration-200 cursor-pointer"
                        />
                      </Link>
                      <div className="absolute -top-1 -right-1 w-6 h-6 bg-red-500 rounded-full flex items-center justify-center">
                        <Flag className="w-3 h-3 text-white" />
                      </div>
                    </div>
                    <div>
                      <p className="text-sm text-[var(--text-secondary)] mb-1">Şikayet Eden</p>
                      <Link
                        href={`/profile/${complaint.reporterUsername}`}
                        className="font-semibold text-[var(--text-primary)] hover:text-[var(--accent)] transition-colors duration-200 flex items-center gap-1 group"
                      >
                        {complaint.reporterUsername}
                        <ExternalLink className="w-3 h-3 opacity-0 group-hover:opacity-100 transition-opacity duration-200" />
                      </Link>
                    </div>
                  </div>

                  {/* Şikayet Edilen */}
                  <div className="flex items-center gap-4">
                    <div className="relative">
                      <Link href={`/profile/${complaint.reportedUsername}`}>
                        <img
                          src={complaint.reportedUserAvatar}
                          alt={complaint.reportedUsername}
                          className="w-14 h-14 rounded-xl object-cover border-2 border-[var(--border-primary)] hover:border-[var(--accent)] transition-all duration-200 cursor-pointer"
                        />
                      </Link>
                      <div className="absolute -top-1 -right-1 w-6 h-6 bg-orange-500 rounded-full flex items-center justify-center">
                        <AlertTriangle className="w-3 h-3 text-white" />
                      </div>
                    </div>
                    <div>
                      <p className="text-sm text-[var(--text-secondary)] mb-1">Şikayet Edilen</p>
                      <Link
                        href={`/profile/${complaint.reportedUsername}`}
                        className="font-semibold text-[var(--text-primary)] hover:text-[var(--accent)] transition-colors duration-200 flex items-center gap-1 group"
                      >
                        {complaint.reportedUsername}
                        <ExternalLink className="w-3 h-3 opacity-0 group-hover:opacity-100 transition-opacity duration-200" />
                      </Link>
                    </div>
                  </div>

                  {/* Seri Bilgisi ve Aksiyonlar */}
                  <div className="flex flex-col gap-3">
                    <div>
                      <p className="text-sm text-[var(--text-secondary)] mb-1">Seri</p>
                      <p className="font-medium text-[var(--text-primary)] truncate">
                        {complaint.seriesTitle} - Bölüm {complaint.chapterNumber}
                      </p>
                    </div>
                    <div className="flex gap-2">
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          window.open(`/seri/${complaint.seriesTitle.toLowerCase().replace(/\s+/g, '-')}/bolum/${complaint.chapterNumber}#comment-${complaint.reportedCommentId}`, '_blank');
                        }}
                        className="flex items-center gap-2 px-3 py-2 bg-blue-500/10 hover:bg-blue-500/20 border border-blue-500/30 rounded-lg transition-all duration-200 text-blue-400 text-sm"
                        title="Yoruma Git"
                      >
                        <ExternalLink className="w-4 h-4" />
                        Yoruma Git
                      </button>
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          if (confirm('Bu yorumu silmek istediğinizden emin misiniz? Bu işlem geri alınamaz ve şikayet otomatik olarak çözülmüş olarak işaretlenecektir.')) {
                            handleDeleteComment(complaint.id);
                          }
                        }}
                        className="flex items-center gap-2 px-3 py-2 bg-red-500/10 hover:bg-red-500/20 border border-red-500/30 rounded-lg transition-all duration-200 text-red-400 text-sm"
                        title="Yorumu Sil"
                      >
                        <Trash2 className="w-4 h-4" />
                        Sil
                      </button>
                    </div>
                  </div>
                </div>

                {/* Yorum İçeriği */}
                <div className="mt-4 p-4 bg-[var(--bg-quaternary)]/50 rounded-xl border border-[var(--border-primary)]/30">
                  <p className="text-sm text-[var(--text-secondary)] mb-2">Şikayet Edilen Yorum:</p>
                  <p className="text-[var(--text-primary)] leading-relaxed">{complaint.commentContent}</p>
                </div>
              </div>
            </motion.div>
          ))}
        </div>

        {/* Boş Durum */}
        {sortedComplaints.length === 0 && (
          <div className="text-center py-16">
            <MessageSquareWarning className="w-16 h-16 text-[var(--text-passive)] mx-auto mb-4" />
            <h3 className="text-xl font-semibold text-[var(--text-secondary)] mb-2">Şikayet bulunamadı</h3>
            <p className="text-[var(--text-passive)]">Arama kriterlerinizi değiştirmeyi deneyin</p>
          </div>
        )}
      </motion.div>

      {/* Detay Modalı */}
      {showDetailModal && selectedComplaint && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-2xl shadow-2xl border border-[var(--border-primary)] max-h-[90vh] overflow-y-auto">
            <div className="p-6 border-b border-[var(--border-primary)]">
              <div className="flex items-center justify-between">
                <h2 className="text-xl font-bold text-[var(--text-primary)]">Şikayet Detayları</h2>
                <button
                  onClick={() => setShowDetailModal(false)}
                  className="text-[var(--text-passive)] hover:text-[var(--text-primary)] transition-colors"
                >
                  <XCircle className="w-6 h-6" />
                </button>
              </div>
            </div>

            <div className="p-6 space-y-6">
              {/* Şikayet Bilgileri */}
              <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
                <div className="space-y-4">
                  <div>
                    <h3 className="text-sm font-medium text-[var(--text-secondary)] mb-2">Şikayet Eden</h3>
                    <div className="flex items-center gap-3">
                      <Link href={`/profile/${selectedComplaint.reporterUsername}`}>
                        <img
                          src={selectedComplaint.reporterAvatar}
                          alt={selectedComplaint.reporterUsername}
                          className="w-10 h-10 rounded-lg hover:ring-2 hover:ring-[var(--accent)] transition-all duration-200 cursor-pointer"
                        />
                      </Link>
                      <Link
                        href={`/profile/${selectedComplaint.reporterUsername}`}
                        className="font-medium text-[var(--text-primary)] hover:text-[var(--accent)] transition-colors duration-200 flex items-center gap-1 group"
                      >
                        {selectedComplaint.reporterUsername}
                        <ExternalLink className="w-3 h-3 opacity-0 group-hover:opacity-100 transition-opacity duration-200" />
                      </Link>
                    </div>
                  </div>
                  
                  <div>
                    <h3 className="text-sm font-medium text-[var(--text-secondary)] mb-2">Şikayet Sebebi</h3>
                    <span className="px-3 py-1 rounded-full text-sm font-medium bg-red-500/20 text-red-400">
                      {selectedComplaint.reason}
                    </span>
                  </div>
                </div>

                <div className="space-y-4">
                  <div>
                    <h3 className="text-sm font-medium text-[var(--text-secondary)] mb-2">Şikayet Edilen</h3>
                    <div className="flex items-center gap-3">
                      <Link href={`/profile/${selectedComplaint.reportedUsername}`}>
                        <img
                          src={selectedComplaint.reportedUserAvatar}
                          alt={selectedComplaint.reportedUsername}
                          className="w-10 h-10 rounded-lg hover:ring-2 hover:ring-[var(--accent)] transition-all duration-200 cursor-pointer"
                        />
                      </Link>
                      <Link
                        href={`/profile/${selectedComplaint.reportedUsername}`}
                        className="font-medium text-[var(--text-primary)] hover:text-[var(--accent)] transition-colors duration-200 flex items-center gap-1 group"
                      >
                        {selectedComplaint.reportedUsername}
                        <ExternalLink className="w-3 h-3 opacity-0 group-hover:opacity-100 transition-opacity duration-200" />
                      </Link>
                    </div>
                  </div>
                  
                  <div>
                    <h3 className="text-sm font-medium text-[var(--text-secondary)] mb-2">Durum</h3>
                    <span className={`px-3 py-1 rounded-full text-sm font-medium ${getStatusColor(selectedComplaint.status)}`}>
                      {getStatusText(selectedComplaint.status)}
                    </span>
                  </div>
                </div>
              </div>

           
              <div>
                <div className="flex items-center justify-between mb-2">
                  <h3 className="text-sm font-medium text-[var(--text-secondary)]">Şikayet Edilen Yorum</h3>
                  <div className="flex gap-2">
                    <button
                      onClick={() => {
                        
                        window.open(`/seri/${selectedComplaint.seriesTitle.toLowerCase().replace(/\s+/g, '-')}/bolum/${selectedComplaint.chapterNumber}#comment-${selectedComplaint.reportedCommentId}`, '_blank');
                      }}
                      className="flex items-center gap-2 px-3 py-1 bg-blue-500/10 hover:bg-blue-500/20 border border-blue-500/30 rounded-lg transition-all duration-200 text-blue-400 text-sm"
                    >
                      <ExternalLink className="w-3 h-3" />
                      Yoruma Git
                    </button>
                    <button
                      onClick={() => {
                        if (confirm('Bu yorumu silmek istediğinizden emin misiniz? Bu işlem geri alınamaz ve şikayet otomatik olarak çözülmüş olarak işaretlenecektir.')) {
                          handleDeleteComment(selectedComplaint.id);
                          setShowDetailModal(false);
                        }
                      }}
                      className="flex items-center gap-2 px-3 py-1 bg-red-500/10 hover:bg-red-500/20 border border-red-500/30 rounded-lg transition-all duration-200 text-red-400 text-sm"
                    >
                      <Trash2 className="w-3 h-3" />
                      Yorumu Sil
                    </button>
                  </div>
                </div>
                <div className="bg-[var(--bg-tertiary)] rounded-lg p-4 border border-[var(--border-primary)]">
                  <p className="text-[var(--text-primary)]">{selectedComplaint.commentContent}</p>
                </div>
              </div>

              {/* Seri Bilgileri */}
              <div>
                <h3 className="text-sm font-medium text-[var(--text-secondary)] mb-2">Seri Bilgileri</h3>
                <p className="text-[var(--text-primary)]">
                  <span className="font-medium">{selectedComplaint.seriesTitle}</span> - Bölüm {selectedComplaint.chapterNumber}
                </p>
              </div>

              {/* Tarih Bilgileri */}
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                <div>
                  <h3 className="text-sm font-medium text-[var(--text-secondary)] mb-2">Şikayet Tarihi</h3>
                  <p className="text-[var(--text-primary)]">{formatDate(selectedComplaint.reportDate)}</p>
                </div>
                {selectedComplaint.resolvedDate && (
                  <div>
                    <h3 className="text-sm font-medium text-[var(--text-secondary)] mb-2">Çözüm Tarihi</h3>
                    <p className="text-[var(--text-primary)]">{formatDate(selectedComplaint.resolvedDate)}</p>
                  </div>
                )}
              </div>

              {/* Admin Notu */}
              {selectedComplaint.adminNote && (
                <div>
                  <h3 className="text-sm font-medium text-[var(--text-secondary)] mb-2">Admin Notu</h3>
                  <div className="bg-[var(--bg-tertiary)] rounded-lg p-4 border border-[var(--border-primary)]">
                    <p className="text-[var(--text-primary)]">{selectedComplaint.adminNote}</p>
                    {selectedComplaint.resolvedBy && (
                      <p className="text-[var(--text-passive)] text-sm mt-2">- {selectedComplaint.resolvedBy}</p>
                    )}
                  </div>
                </div>
              )}
            </div>

            {/* Modal Footer */}
            <div className="flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-tertiary)]">
              <button
                onClick={() => setShowDetailModal(false)}
                className="px-6 py-3 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-quaternary)] rounded-xl transition-all duration-200 font-medium border border-[var(--border-primary)]"
              >
                Kapat
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

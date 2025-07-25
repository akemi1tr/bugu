'use client';

import { useState, useEffect } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import Link from 'next/link';
import {
  Users,
  Search,
  Filter,
  Plus,
  Edit,
  Trash2,
  Shield,
  ShieldCheck,
  ShieldX,
  Eye,
  EyeOff,
  Mail,
  Calendar,
  Star,
  Ban,
  CheckCircle,
  XCircle,
  MoreVertical,
  Download,
  Upload,
  UserPlus,
  Settings,
  Crown,
  AlertTriangle,
  Heart,
  MessageCircle,
  BookOpen,
  Award,
  TrendingUp,
  Activity,
  Zap,
  Target,
  Gift,
  Info,
  ExternalLink
} from 'lucide-react';


const badgesData = {
  "rozetler": [
    {
      "id": "admin",
      "name": "Admin",
      "icon": "/admin.png",
      "color": "#ff4d4d",
      "description": "Sitenin yöneticisi."
    },
    {
      "id": "wikie",
      "name": "Wikie",
      "icon": "/wikie.png",
      "color": "#4dff4d",
      "description": "Sitenin bilgi bankasına katkıda bulunan kullanıcı."
    },
    {
      "id": "premium",
      "name": "Premium",
      "icon": "/premium.png",
      "color": "#ffd700",
      "description": "Sitenin premium üyesi."
    },
    {
      "id": "editor",
      "name": "Editör",
      "icon": "/editor.png",
      "color": "#4d4dff",
      "description": "Serilerin düzenlemesini yapan kullanıcı."
    },
    {
      "id": "cevirmen",
      "name": "Çevirmen",
      "icon": "/cevirmen.png",
      "color": "#ff4dff",
      "description": "Serilerin çevirisini yapan kullanıcı."
    },
    {
      "id": "moderator",
      "name": "Moderatör",
      "icon": "/moderatör.png",
      "color": "#6366f1",
      "description": "Topluluk moderatörü olarak görev yapan kullanıcı."
    },
    {
      "id": "kitap-kurdu",
      "name": "Kitap Kurdu",
      "icon": "/kitap-kurdu.png",
      "color": "#a0522d",
      "description": "1000'den fazla bölüm okuyan kullanıcı."
    },
    {
      "id": "bug-avcisi",
      "name": "Bug Avcısı",
      "icon": "/bug-avcisi.png",
      "color": "#ff4500",
      "description": "Sitede bir hata bulan ve bildiren kullanıcı."
    },
    {
      "id": "maceraci",
      "name": "Maceracı",
      "icon": "/maceraci.png",
      "color": "#2e8b57",
      "description": "Sitedeki tüm serilerin ilk bölümünü okuyan kullanıcı."
    },
    {
      "id": "erkendestekci",
      "name": "Erken Destekçi",
      "icon": "/erkendestekci.png",
      "color": "#ff4dff",
      "description": "Sitenin erken döneminde destek olan kullanıcı."
    },
    {
      "id": "topluluklideri",
      "name": "Topluluk Lideri",
      "icon": "/topluluklideri.png",
      "color": "#4d4dff",
      "description": "Toplulukta liderlik gösteren kullanıcı."
    }
  ]
};

interface User {
  id: number;
  username: string;
  displayName: string;
  email: string;
  role: 'user' | 'admin' | 'moderator';
  status: 'active' | 'banned' | 'suspended';
  avatar?: string;
  cover?: string;
  bio: string;
  joinDate: string;
  lastLogin: string;
  verified: boolean;
  premium: boolean;
  badges: string[];
  banReason?: string;
  stats: {
    followers: number;
    following: number;
    favorites: number;
    chapters: number;
    comments: number;
    points: number;
  };
  favoriteGenres: string[];
  recentActivity: {
    type: 'read' | 'favorite' | 'comment' | 'follow';
    title: string;
    time: string;
    image?: string;
  }[];
  lastActiveDetails: string;
  totalReadingTime: number;
  achievementLevel: number;
}

export default function UsersManagementPage() {
  const [users, setUsers] = useState<User[]>([]);
  const [loading, setLoading] = useState(true);
  const [searchTerm, setSearchTerm] = useState('');
  const [filterRole, setFilterRole] = useState<string>('all');
  const [filterStatus, setFilterStatus] = useState<string>('all');
  const [sortBy, setSortBy] = useState<'newest' | 'oldest' | 'username' | 'rating'>('newest');
  const [showUserModal, setShowUserModal] = useState(false);
  const [editingUser, setEditingUser] = useState<User | null>(null);
  const [showDeleteModal, setShowDeleteModal] = useState(false);
  const [userToDelete, setUserToDelete] = useState<User | null>(null);
  const [selectedUsers, setSelectedUsers] = useState<number[]>([]);
  const [hoveredBadge, setHoveredBadge] = useState<string | null>(null);
  const [expandedUser, setExpandedUser] = useState<number | null>(null);
  const [showRoleMenu, setShowRoleMenu] = useState<number | null>(null);
  const [showAddUserModal, setShowAddUserModal] = useState(false);
  const [newUser, setNewUser] = useState({
    username: '',
    email: '',
    password: ''
  });
  const [showBanModal, setShowBanModal] = useState(false);
  const [userToBan, setUserToBan] = useState<User | null>(null);
  const [banReason, setBanReason] = useState('');
  const [showBadgeModal, setShowBadgeModal] = useState(false);
  const [userForBadge, setUserForBadge] = useState<User | null>(null);


  useEffect(() => {
    setTimeout(() => {
      const mockUsers: User[] = [
        {
          id: 1,
          username: "admin_user",
          displayName: "Admin Kullanıcı",
          email: "admin@wikie.com",
          role: "admin",
          status: "active",
          avatar: "https://i.pinimg.com/originals/47/1d/5a/471d5aa11d7e32601425bd11de13b750.gif",
          cover: "https://i.pinimg.com/originals/47/1d/5a/471d5aa11d7e32601425bd11de13b750.gif",
          bio: "Wikie platformunun yöneticisi. Kullanıcı deneyimini geliştirmek ve topluluk kurallarını korumak için çalışıyorum.",
          joinDate: "2024-01-15",
          lastLogin: "2025-01-03",
          verified: true,
          premium: true,
          badges: ["Admin", "Premium", "Erken Destekçi", "Topluluk Lideri"],
          stats: {
            followers: 2847,
            following: 156,
            favorites: 23,
            chapters: 1205,
            comments: 892,
            points: 25680
          },
          favoriteGenres: ["Aksiyon", "Fantezi", "Bilim Kurgu"],
          recentActivity: [
            { type: 'comment', title: 'Sistem güncellemesi hakkında duyuru yaptı', time: '1 saat önce' },
            { type: 'follow', title: 'Yeni moderatörleri takip etmeye başladı', time: '3 saat önce' }
          ],
          lastActiveDetails: "Az önce",
          totalReadingTime: 2847,
          achievementLevel: 10
        },
        {
          id: 2,
          username: "manga_lover",
          displayName: "Manga Aşığı",
          email: "user1@example.com",
          role: "user",
          status: "active",
          avatar: "https://i.pinimg.com/originals/47/1d/5a/471d5aa11d7e32601425bd11de13b750.gif",
          bio: "Manga ve webtoon okuma tutkusu olan bir okuyucu. Özellikle aksiyon ve romantik komedi türlerini seviyorum.",
          joinDate: "2024-03-20",
          lastLogin: "2025-01-02",
          verified: true,
          premium: false,
          badges: ["Kitap Kurdu", "Maceracı"],
          stats: {
            followers: 1248,
            following: 567,
            favorites: 89,
            chapters: 2847,
            comments: 451,
            points: 15620
          },
          favoriteGenres: ["Aksiyon", "Romantik Komedi", "Dram", "Fantezi"],
          recentActivity: [
            { type: 'favorite', title: 'Solo Leveling favorilerine ekledi', time: '2 saat önce' },
            { type: 'comment', title: 'Tower of God bölüm 580\'e yorum yaptı', time: '5 saat önce' },
            { type: 'read', title: 'The Beginning After The End okudu', time: '1 gün önce' }
          ],
          lastActiveDetails: "2 saat önce",
          totalReadingTime: 1847,
          achievementLevel: 7
        },
        {
          id: 3,
          username: "moderator_01",
          displayName: "Moderatör",
          email: "mod@wikie.com",
          role: "moderator",
          status: "active",
          avatar: "https://i.pinimg.com/originals/47/1d/5a/471d5aa11d7e32601425bd11de13b750.gif",
          bio: "Topluluk moderatörü olarak kullanıcıların güvenli ve keyifli bir deneyim yaşamasını sağlıyorum.",
          joinDate: "2024-02-10",
          lastLogin: "2025-01-03",
          verified: true,
          premium: true,
          badges: ["Premium", "Editör", "Bug Avcısı"],
          stats: {
            followers: 892,
            following: 234,
            favorites: 45,
            chapters: 1567,
            comments: 1234,
            points: 18950
          },
          favoriteGenres: ["Aksiyon", "Gerilim", "Fantezi"],
          recentActivity: [
            { type: 'comment', title: 'Kullanıcı şikayetini inceledi', time: '30 dakika önce' },
            { type: 'follow', title: 'Yeni kullanıcıları takip etmeye başladı', time: '2 saat önce' }
          ],
          lastActiveDetails: "30 dakika önce",
          totalReadingTime: 1567,
          achievementLevel: 8
        },
        {
          id: 4,
          username: "banned_user",
          displayName: "Yasaklı Kullanıcı",
          email: "banned@example.com",
          role: "user",
          status: "banned",
          bio: "Topluluk kurallarını ihlal ettiği için yasaklanmış kullanıcı hesabı.",
          joinDate: "2024-05-15",
          lastLogin: "2024-12-20",
          verified: false,
          premium: false,
          badges: [],
          banReason: "Uygunsuz içerik paylaşımı ve topluluk kurallarını ihlal etme",
          stats: {
            followers: 23,
            following: 45,
            favorites: 12,
            chapters: 156,
            comments: 89,
            points: 450
          },
          favoriteGenres: ["Aksiyon"],
          recentActivity: [
            { type: 'comment', title: 'Uygunsuz yorum nedeniyle yasaklandı', time: '2 hafta önce' }
          ],
          lastActiveDetails: "2 hafta önce",
          totalReadingTime: 156,
          achievementLevel: 2
        },
        {
          id: 5,
          username: "premium_reader",
          displayName: "Premium Okuyucu",
          email: "premium@example.com",
          role: "user",
          status: "active",
          avatar: "https://i.pinimg.com/originals/47/1d/5a/471d5aa11d7e32601425bd11de13b750.gif",
          bio: "Premium üye olarak erken erişim ve özel içeriklerin keyfini çıkarıyorum. Webtoon koleksiyonum oldukça geniş.",
          joinDate: "2024-06-01",
          lastLogin: "2025-01-01",
          verified: true,
          premium: true,
          badges: ["Premium", "Çevirmen", "Wikie"],
          stats: {
            followers: 567,
            following: 234,
            favorites: 156,
            chapters: 3245,
            comments: 678,
            points: 22340
          },
          favoriteGenres: ["Romantik Komedi", "Dram", "Fantezi", "Bilim Kurgu"],
          recentActivity: [
            { type: 'favorite', title: 'Yeni premium seriye erken erişim sağladı', time: '1 gün önce' },
            { type: 'read', title: 'Premium bölümleri okudu', time: '1 gün önce' },
            { type: 'comment', title: 'Premium içerik hakkında yorum yaptı', time: '2 gün önce' }
          ],
          lastActiveDetails: "1 gün önce",
          totalReadingTime: 3245,
          achievementLevel: 9
        },
        {
          id: 6,
          username: "new_reader",
          displayName: "Yeni Okuyucu",
          email: "newuser@example.com",
          role: "user",
          status: "active",
          bio: "Webtoon dünyasına yeni adım atan bir okuyucu. Henüz hangi türleri sevdiğimi keşfediyorum.",
          joinDate: "2024-12-15",
          lastLogin: "2025-01-03",
          verified: false,
          premium: false,
          badges: [],
          stats: {
            followers: 12,
            following: 89,
            favorites: 5,
            chapters: 45,
            comments: 12,
            points: 120
          },
          favoriteGenres: ["Aksiyon", "Komedi"],
          recentActivity: [
            { type: 'read', title: 'İlk webtoonunu okudu', time: '3 saat önce' },
            { type: 'follow', title: 'Popüler yazarları takip etmeye başladı', time: '1 gün önce' }
          ],
          lastActiveDetails: "3 saat önce",
          totalReadingTime: 45,
          achievementLevel: 1
        },
        {
          id: 7,
          username: "veteran_reader",
          displayName: "Veteran Okuyucu",
          email: "veteran@example.com",
          role: "user",
          status: "active",
          avatar: "https://i.pinimg.com/originals/47/1d/5a/471d5aa11d7e32601425bd11de13b750.gif",
          bio: "Yıllardır manga ve webtoon okuyan deneyimli bir okuyucu. Toplulukta rehberlik etmeyi seviyorum.",
          joinDate: "2023-01-10",
          lastLogin: "2025-01-02",
          verified: true,
          premium: true,
          badges: ["Premium", "Kitap Kurdu", "Maceracı", "Bug Avcısı", "Wikie"],
          stats: {
            followers: 1892,
            following: 345,
            favorites: 234,
            chapters: 5678,
            comments: 1567,
            points: 45890
          },
          favoriteGenres: ["Aksiyon", "Fantezi", "Dram", "Gerilim", "Bilim Kurgu"],
          recentActivity: [
            { type: 'comment', title: 'Yeni okuyuculara tavsiye verdi', time: '4 saat önce' },
            { type: 'favorite', title: 'Klasik seriyi favorilerine ekledi', time: '1 gün önce' },
            { type: 'follow', title: 'Yeni yetenekli yazarı keşfetti', time: '2 gün önce' }
          ],
          lastActiveDetails: "4 saat önce",
          totalReadingTime: 5678,
          achievementLevel: 15
        }
      ];
      setUsers(mockUsers);
      setLoading(false);
    }, 500);
  }, []);



 
                 

            




  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      const target = event.target as Element;
      if (!target.closest('.role-menu-container')) {
        setShowRoleMenu(null);
      }
    };

    document.addEventListener('click', handleClickOutside);
    return () => {
      document.removeEventListener('click', handleClickOutside);
    };
  }, []);

  const filteredUsers = users.filter(user => {
    const matchesSearch = user.username.toLowerCase().includes(searchTerm.toLowerCase()) ||
                         user.email.toLowerCase().includes(searchTerm.toLowerCase());
    const matchesRole = filterRole === 'all' || user.role === filterRole;
    const matchesStatus = filterStatus === 'all' || user.status === filterStatus;
    
    return matchesSearch && matchesRole && matchesStatus;
  });

  const sortedUsers = [...filteredUsers].sort((a, b) => {
    switch (sortBy) {
      case 'newest':
        return new Date(b.joinDate).getTime() - new Date(a.joinDate).getTime();
      case 'oldest':
        return new Date(a.joinDate).getTime() - new Date(b.joinDate).getTime();
      case 'username':
        return a.username.localeCompare(b.username);
      case 'rating':
        return b.stats.points - a.stats.points;
      default:
        return 0;
    }
  });

  const getRoleIcon = (role: string) => {
    switch (role) {
      case 'admin':
        return <Crown className="w-4 h-4 text-yellow-400" />;
      case 'moderator':
        return <Shield className="w-4 h-4 text-blue-400" />;
      default:
        return <Users className="w-4 h-4 text-gray-400" />;
    }
  };

  const getStatusColor = (status: string) => {
    switch (status) {
      case 'active':
        return 'text-green-400 bg-green-500/20';
      case 'banned':
        return 'text-red-400 bg-red-500/20';
      case 'suspended':
        return 'text-orange-400 bg-orange-500/20';
      default:
        return 'text-gray-400 bg-gray-500/20';
    }
  };

  const handleDeleteUser = (user: User) => {
    setUserToDelete(user);
    setShowDeleteModal(true);
  };

  const confirmDeleteUser = () => {
    if (userToDelete) {
      setUsers(prev => prev.filter(u => u.id !== userToDelete.id));
      setShowDeleteModal(false);
      setUserToDelete(null);
    }
  };

  const toggleUserSelection = (userId: number) => {
    setSelectedUsers(prev => 
      prev.includes(userId) 
        ? prev.filter(id => id !== userId)
        : [...prev, userId]
    );
  };

  const selectAllUsers = () => {
    if (selectedUsers.length === sortedUsers.length) {
      setSelectedUsers([]);
    } else {
      setSelectedUsers(sortedUsers.map(user => user.id));
    }
  };

  const getBadgeInfo = (badgeName: string) => {
    return badgesData.rozetler.find(badge => badge.name === badgeName);
  };

  const renderBadge = (badgeName: string, index: number, isHoverArea = false) => {
    const badgeInfo = getBadgeInfo(badgeName);
    if (!badgeInfo) return null;

    return (
      <div
        key={index}
        className={`relative group ${isHoverArea ? 'cursor-pointer' : ''}`}
        onMouseEnter={() => setHoveredBadge(badgeName)}
        onMouseLeave={() => setHoveredBadge(null)}
      >
        <div
          className={`flex items-center gap-2 px-3 py-2 rounded-lg text-xs font-medium border transition-all duration-200 ${
            isHoverArea
              ? 'hover:scale-105 hover:shadow-lg'
              : ''
          }`}
          style={{
            backgroundColor: `${badgeInfo.color}20`,
            borderColor: `${badgeInfo.color}40`,
            color: badgeInfo.color
          }}
        >
          <img
            src={badgeInfo.icon}
            alt={badgeInfo.name}
            className="w-4 h-4"
            style={{ filter: `drop-shadow(0 0 4px ${badgeInfo.color}40)` }}
          />
          <span>{badgeInfo.name}</span>
        </div>
        
        {/* Tooltip */}
        {hoveredBadge === badgeName && (
          <div className="absolute bottom-full mb-2 left-1/2 transform -translate-x-1/2 w-max max-w-xs p-3 bg-black/90 text-white text-xs rounded-lg opacity-100 transition-opacity duration-300 pointer-events-none backdrop-blur-sm z-50">
            <p className="font-bold mb-1">{badgeInfo.name}</p>
            <p>{badgeInfo.description}</p>
            <div className="absolute left-1/2 -translate-x-1/2 top-full w-0 h-0 border-x-4 border-x-transparent border-t-4 border-t-black/90"></div>
          </div>
        )}
      </div>
    );
  };

  const handleRoleChange = (userId: number, newRole: 'user' | 'admin' | 'moderator') => {
    setUsers(prev => prev.map(user =>
      user.id === userId ? { ...user, role: newRole } : user
    ));
    setShowRoleMenu(null);
  };

  const handlePremiumToggle = (userId: number) => {
    setUsers(prev => prev.map(user =>
      user.id === userId ? { ...user, premium: !user.premium } : user
    ));
    setShowRoleMenu(null);
  };

  const toggleUserExpansion = (userId: number) => {
    setExpandedUser(expandedUser === userId ? null : userId);
  };

  const handleExportUsers = () => {
    const exportData = users.map(user => {
      return `Kullanıcı ID: ${user.id}
Kullanıcı Adı: ${user.username}
Görünen Ad: ${user.displayName}
E-posta: ${user.email}
Rol: ${user.role}
Durum: ${user.status}
Doğrulanmış: ${user.verified ? 'Evet' : 'Hayır'}
Premium: ${user.premium ? 'Evet' : 'Hayır'}
Bio: ${user.bio}
Katılım Tarihi: ${new Date(user.joinDate).toLocaleDateString('tr-TR')}
Son Giriş: ${new Date(user.lastLogin).toLocaleDateString('tr-TR')}
Takipçi: ${user.stats.followers}
Takip Edilen: ${user.stats.following}
Favoriler: ${user.stats.favorites}
Okunan Bölüm: ${user.stats.chapters}
Yorumlar: ${user.stats.comments}
Puanlar: ${user.stats.points}
Rozetler: ${user.badges.join(', ')}
Favori Türler: ${user.favoriteGenres.join(', ')}
Toplam Okuma Süresi: ${user.totalReadingTime} saat
Başarı Seviyesi: ${user.achievementLevel}
Son Aktiflik: ${user.lastActiveDetails}

-------------------`;
    }).join('\n\n');

    const finalData = `WIKIE KULLANICI VERİLERİ
Dışa Aktarma Tarihi: ${new Date().toLocaleDateString('tr-TR')} ${new Date().toLocaleTimeString('tr-TR')}
Toplam Kullanıcı Sayısı: ${users.length}

===================

${exportData}`;

    const blob = new Blob([finalData], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = `wikie-kullanicilar-${new Date().toISOString().split('T')[0]}.txt`;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);

    const popup = document.createElement('div');
    popup.className = 'fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-gradient-to-r from-blue-500 to-blue-600 text-white px-10 py-6 rounded-2xl shadow-2xl z-[100] flex items-center gap-4 backdrop-blur-sm border border-blue-400/30';
    popup.style.animation = 'fadeInScale 0.3s ease-out';
    popup.innerHTML = `
      <div class="w-10 h-10 bg-white/20 rounded-full flex items-center justify-center">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M12 10v6m0 0l-3-3m3 3l3-3m2 8H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z"></path>
        </svg>
      </div>
      <span class="text-xl font-semibold">Kullanıcı verileri dışa aktarıldı!</span>
    `;
    
    const style = document.createElement('style');
    style.textContent = `
      @keyframes fadeInScale {
        0% { opacity: 0; transform: translate(-50%, -50%) scale(0.8); }
        100% { opacity: 1; transform: translate(-50%, -50%) scale(1); }
      }
    `;
    document.head.appendChild(style);
    document.body.appendChild(popup);
    
    setTimeout(() => {
      if (popup.parentNode) {
        popup.parentNode.removeChild(popup);
      }
      if (style.parentNode) {
        style.parentNode.removeChild(style);
      }
    }, 2000);
  };

  const handleAddUser = () => {
    if (!newUser.username || !newUser.email || !newUser.password) {
      alert('Lütfen tüm alanları doldurun!');
      return;
    }

    const userToAdd: User = {
      id: Date.now(),
      username: newUser.username,
      displayName: newUser.username,
      email: newUser.email,
      role: 'user',
      status: 'active',
      bio: 'Yeni kullanıcı',
      joinDate: new Date().toISOString().split('T')[0],
      lastLogin: new Date().toISOString().split('T')[0],
      verified: false,
      premium: false,
      badges: [],
      stats: {
        followers: 0,
        following: 0,
        favorites: 0,
        chapters: 0,
        comments: 0,
        points: 0
      },
      favoriteGenres: [],
      recentActivity: [],
      lastActiveDetails: 'Az önce',
      totalReadingTime: 0,
      achievementLevel: 1
    };

    setUsers(prev => [...prev, userToAdd]);
    setNewUser({ username: '', email: '', password: '' });
    setShowAddUserModal(false);

    const popup = document.createElement('div');
    popup.className = 'fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-gradient-to-r from-green-500 to-emerald-600 text-white px-10 py-6 rounded-2xl shadow-2xl z-[100] flex items-center gap-4 backdrop-blur-sm border border-green-400/30';
    popup.style.animation = 'fadeInScale 0.3s ease-out';
    popup.innerHTML = `
      <div class="w-10 h-10 bg-white/20 rounded-full flex items-center justify-center">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M5 13l4 4L19 7"></path>
        </svg>
      </div>
      <span class="text-xl font-semibold">Kullanıcı başarıyla eklendi!</span>
    `;
    
    const style = document.createElement('style');
    style.textContent = `
      @keyframes fadeInScale {
        0% { opacity: 0; transform: translate(-50%, -50%) scale(0.8); }
        100% { opacity: 1; transform: translate(-50%, -50%) scale(1); }
      }
    `;
    document.head.appendChild(style);
    document.body.appendChild(popup);
    
    setTimeout(() => {
      if (popup.parentNode) {
        popup.parentNode.removeChild(popup);
      }
      if (style.parentNode) {
        style.parentNode.removeChild(style);
      }
    }, 2000);
  };

  const handleBanUser = (user: User) => {
    setUserToBan(user);
    setShowBanModal(true);
  };

  const confirmBanUser = () => {
    if (userToBan && banReason.trim()) {
      setUsers(prev => prev.map(user =>
        user.id === userToBan.id
          ? { ...user, status: 'banned' as const, banReason: banReason.trim() }
          : user
      ));
      setShowBanModal(false);
      setUserToBan(null);
      setBanReason('');

    
      const popup = document.createElement('div');
      popup.className = 'fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-gradient-to-r from-red-500 to-red-600 text-white px-10 py-6 rounded-2xl shadow-2xl z-[100] flex items-center gap-4 backdrop-blur-sm border border-red-400/30';
      popup.style.animation = 'fadeInScale 0.3s ease-out';
      popup.innerHTML = `
        <div class="w-10 h-10 bg-white/20 rounded-full flex items-center justify-center">
          <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M18.364 18.364A9 9 0 005.636 5.636m12.728 12.728L5.636 5.636m12.728 12.728L18.364 5.636M5.636 18.364l12.728-12.728"></path>
          </svg>
        </div>
        <span class="text-xl font-semibold">Kullanıcı başarıyla banlandı!</span>
      `;
      
      const style = document.createElement('style');
      style.textContent = `
        @keyframes fadeInScale {
          0% { opacity: 0; transform: translate(-50%, -50%) scale(0.8); }
          100% { opacity: 1; transform: translate(-50%, -50%) scale(1); }
        }
      `;
      document.head.appendChild(style);
      document.body.appendChild(popup);
      
      setTimeout(() => {
        if (popup.parentNode) {
          popup.parentNode.removeChild(popup);
        }
        if (style.parentNode) {
          style.parentNode.removeChild(style);
        }
      }, 2000);
    } else {
      alert('Lütfen ban sebebini yazın!');
    }
  };

  const handleUnbanUser = (userId: number) => {
    setUsers(prev => prev.map(user =>
      user.id === userId
        ? { ...user, status: 'active' as const, banReason: undefined }
        : user
    ));
    setShowRoleMenu(null);


    const popup = document.createElement('div');
    popup.className = 'fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-gradient-to-r from-green-500 to-emerald-600 text-white px-10 py-6 rounded-2xl shadow-2xl z-[100] flex items-center gap-4 backdrop-blur-sm border border-green-400/30';
    popup.style.animation = 'fadeInScale 0.3s ease-out';
    popup.innerHTML = `
      <div class="w-10 h-10 bg-white/20 rounded-full flex items-center justify-center">
        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M5 13l4 4L19 7"></path>
        </svg>
      </div>
      <span class="text-xl font-semibold">Kullanıcının banı kaldırıldı!</span>
    `;
    
    const style = document.createElement('style');
    style.textContent = `
      @keyframes fadeInScale {
        0% { opacity: 0; transform: translate(-50%, -50%) scale(0.8); }
        100% { opacity: 1; transform: translate(-50%, -50%) scale(1); }
      }
    `;
    document.head.appendChild(style);
    document.body.appendChild(popup);
    
    setTimeout(() => {
      if (popup.parentNode) {
        popup.parentNode.removeChild(popup);
      }
      if (style.parentNode) {
        style.parentNode.removeChild(style);
      }
    }, 2000);
  };

  const handleBadgeManagement = (user: User) => {
    setUserForBadge(user);
    setShowBadgeModal(true);
  };

  const handleAddBadge = (badgeName: string) => {
    if (userForBadge && !userForBadge.badges.includes(badgeName)) {
      setUsers(prev => prev.map(user =>
        user.id === userForBadge.id
          ? { ...user, badges: [...user.badges, badgeName] }
          : user
      ));


      const popup = document.createElement('div');
      popup.className = 'fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-gradient-to-r from-green-500 to-emerald-600 text-white px-10 py-6 rounded-2xl shadow-2xl z-[100] flex items-center gap-4 backdrop-blur-sm border border-green-400/30';
      popup.style.animation = 'fadeInScale 0.3s ease-out';
      popup.innerHTML = `
        <div class="w-10 h-10 bg-white/20 rounded-full flex items-center justify-center">
          <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M5 13l4 4L19 7"></path>
          </svg>
        </div>
        <span class="text-xl font-semibold">Rozet başarıyla eklendi!</span>
      `;
      
      const style = document.createElement('style');
      style.textContent = `
        @keyframes fadeInScale {
          0% { opacity: 0; transform: translate(-50%, -50%) scale(0.8); }
          100% { opacity: 1; transform: translate(-50%, -50%) scale(1); }
        }
      `;
      document.head.appendChild(style);
      document.body.appendChild(popup);
      
      setTimeout(() => {
        if (popup.parentNode) {
          popup.parentNode.removeChild(popup);
        }
        if (style.parentNode) {
          style.parentNode.removeChild(style);
        }
      }, 2000);
    }
  };

  const handleRemoveBadge = (badgeName: string) => {
    if (userForBadge && userForBadge.badges.includes(badgeName)) {
      setUsers(prev => prev.map(user =>
        user.id === userForBadge.id
          ? { ...user, badges: user.badges.filter(badge => badge !== badgeName) }
          : user
      ));

     
      const popup = document.createElement('div');
      popup.className = 'fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 bg-gradient-to-r from-orange-500 to-red-600 text-white px-10 py-6 rounded-2xl shadow-2xl z-[100] flex items-center gap-4 backdrop-blur-sm border border-orange-400/30';
      popup.style.animation = 'fadeInScale 0.3s ease-out';
      popup.innerHTML = `
        <div class="w-10 h-10 bg-white/20 rounded-full flex items-center justify-center">
          <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"></path>
          </svg>
        </div>
        <span class="text-xl font-semibold">Rozet başarıyla kaldırıldı!</span>
      `;
      
      const style = document.createElement('style');
      style.textContent = `
        @keyframes fadeInScale {
          0% { opacity: 0; transform: translate(-50%, -50%) scale(0.8); }
          100% { opacity: 1; transform: translate(-50%, -50%) scale(1); }
        }
      `;
      document.head.appendChild(style);
      document.body.appendChild(popup);
      
      setTimeout(() => {
        if (popup.parentNode) {
          popup.parentNode.removeChild(popup);
        }
        if (style.parentNode) {
          style.parentNode.removeChild(style);
        }
      }, 2000);
    }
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
            <h1 className="text-3xl font-bold text-[var(--text-primary)] mb-2">Kullanıcı Yönetimi</h1>
            <p className="text-[var(--text-secondary)]">Kullanıcı hesaplarını yönetin ve düzenleyin</p>
          </div>
          
          <div className="flex items-center gap-3">
            <button
              onClick={handleExportUsers}
              className="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded-xl flex items-center gap-2 transition-all duration-300 shadow-lg hover:shadow-blue-500/25 text-white"
            >
              <Download size={18} />
              Dışa Aktar
            </button>
            <button
              onClick={() => setShowAddUserModal(true)}
              className="bg-green-600 hover:bg-green-700 px-4 py-2 rounded-xl flex items-center gap-2 transition-all duration-300 shadow-lg hover:shadow-green-500/25 text-white"
            >
              <UserPlus size={18} />
              Yeni Kullanıcı
            </button>
          </div>
        </div>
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
              <p className="text-[var(--text-secondary)] text-sm">Toplam Kullanıcı</p>
              <p className="text-2xl font-bold text-[var(--text-primary)]">{users.length}</p>
            </div>
            <div className="p-3 bg-blue-500/20 rounded-xl">
              <Users className="w-6 h-6 text-blue-400" />
            </div>
          </div>
        </div>

        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-[var(--text-secondary)] text-sm">Aktif Kullanıcı</p>
              <p className="text-2xl font-bold text-[var(--text-primary)]">
                {users.filter(u => u.status === 'active').length}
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
              <p className="text-[var(--text-secondary)] text-sm">Premium Üye</p>
              <p className="text-2xl font-bold text-[var(--text-primary)]">
                {users.filter(u => u.premium).length}
              </p>
            </div>
            <div className="p-3 bg-yellow-500/20 rounded-xl">
              <Crown className="w-6 h-6 text-yellow-400" />
            </div>
          </div>
        </div>

        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-[var(--text-secondary)] text-sm">Yasaklı Kullanıcı</p>
              <p className="text-2xl font-bold text-[var(--text-primary)]">
                {users.filter(u => u.status === 'banned').length}
              </p>
            </div>
            <div className="p-3 bg-red-500/20 rounded-xl">
              <Ban className="w-6 h-6 text-red-400" />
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
              placeholder="Kullanıcı adı veya e-posta ile ara..."
              value={searchTerm}
              onChange={(e) => setSearchTerm(e.target.value)}
              className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl pl-10 pr-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
            />
          </div>

          {/* Filtreler */}
          <div className="flex gap-3">
            <select
              value={filterRole}
              onChange={(e) => setFilterRole(e.target.value)}
              className="bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
            >
              <option value="all">Tüm Roller</option>
              <option value="admin">Admin</option>
              <option value="moderator">Moderatör</option>
              <option value="user">Kullanıcı</option>
            </select>

            <select
              value={filterStatus}
              onChange={(e) => setFilterStatus(e.target.value)}
              className="bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
            >
              <option value="all">Tüm Durumlar</option>
              <option value="active">Aktif</option>
              <option value="banned">Yasaklı</option>
              <option value="suspended">Askıya Alınmış</option>
            </select>

            <select
              value={sortBy}
              onChange={(e) => setSortBy(e.target.value as any)}
              className="bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
            >
              <option value="newest">En Yeni</option>
              <option value="oldest">En Eski</option>
              <option value="username">Kullanıcı Adı</option>
              <option value="rating">Puan</option>
            </select>
          </div>
        </div>
      </motion.div>

      {/* Kullanıcı Listesi */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.3 }}
        className="bg-[var(--bg-secondary)] rounded-xl border border-[var(--border-primary)] overflow-hidden"
      >
        {/* Tablo Header */}
        <div className="bg-[var(--bg-tertiary)] px-6 py-4 border-b border-[var(--border-primary)]">
          <div className="flex items-center gap-4">
            <input
              type="checkbox"
              checked={selectedUsers.length === sortedUsers.length && sortedUsers.length > 0}
              onChange={selectAllUsers}
              className="w-4 h-4 text-[var(--accent)] bg-[var(--bg-quaternary)] border-[var(--border-primary)] rounded focus:ring-[var(--accent)]"
            />
            <span className="text-sm font-medium text-[var(--text-secondary)]">
              {selectedUsers.length > 0 ? `${selectedUsers.length} kullanıcı seçildi` : 'Kullanıcı Listesi'}
            </span>
            {selectedUsers.length > 0 && (
              <div className="flex items-center gap-2 ml-auto">
                <button className="bg-red-600 hover:bg-red-700 px-3 py-1 rounded-lg text-white text-sm transition-colors">
                  Toplu Sil
                </button>
                <button className="bg-orange-600 hover:bg-orange-700 px-3 py-1 rounded-lg text-white text-sm transition-colors">
                  Toplu Yasakla
                </button>
              </div>
            )}
          </div>
        </div>

        {/* Kullanıcı Kartları - Kompakt */}
        <div className="space-y-2">
          {sortedUsers.map((user) => (
            <motion.div
              key={user.id}
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              className="bg-[var(--bg-tertiary)] rounded-xl border border-[var(--border-primary)] hover:border-[var(--accent)]/30 transition-all duration-300"
            >
              {/* Kompakt Kart */}
              <div className="p-6">
                <div className="flex items-center gap-6">
                  <input
                    type="checkbox"
                    checked={selectedUsers.includes(user.id)}
                    onChange={(e) => {
                      e.stopPropagation();
                      toggleUserSelection(user.id);
                    }}
                    className="w-5 h-5 text-[var(--accent)] bg-[var(--bg-quaternary)] border-[var(--border-primary)] rounded focus:ring-[var(--accent)]"
                  />

                  {/* Avatar - Sadece profil kutusuna tıklandığında profile git */}
                  <div className="relative">
                    <div
                      onClick={(e) => {
                        e.stopPropagation();
                        window.open(`/profile/${user.username}`, '_blank');
                      }}
                      className="cursor-pointer"
                    >
                      {user.avatar ? (
                        <img
                          src={user.avatar}
                          alt={user.displayName}
                          className="w-16 h-16 rounded-xl object-cover border-2 border-[var(--border-primary)] hover:border-[var(--accent)] transition-all duration-200"
                        />
                      ) : (
                        <div className="w-16 h-16 bg-gradient-to-br from-[var(--accent)] to-[var(--accent-hover)] rounded-xl flex items-center justify-center hover:scale-105 transition-transform duration-200">
                          <Users className="w-8 h-8 text-white" />
                        </div>
                      )}
                    </div>
                    
                    {user.verified && (
                      <div className="absolute -top-1 -right-1 w-6 h-6 bg-blue-500 rounded-full flex items-center justify-center border-2 border-[var(--bg-tertiary)]">
                        <CheckCircle className="w-4 h-4 text-white" />
                      </div>
                    )}
                  </div>

                  {/* Ana Bilgiler - Tıklanabilir alan */}
                  <div
                    className="flex-1 min-w-0 cursor-pointer hover:bg-[var(--bg-quaternary)]/30 transition-all duration-200 p-2 rounded-lg"
                    onClick={() => toggleUserExpansion(user.id)}
                  >
                    <div className="flex items-center gap-3 mb-2">
                      <span className="text-lg font-bold text-[var(--text-primary)] truncate">
                        {user.displayName}
                      </span>
                      {getRoleIcon(user.role)}
                      {user.premium && <Crown className="w-5 h-5 text-yellow-400" />}
                    </div>
                    <span className="text-base text-[var(--text-secondary)] truncate mb-2 block">
                      @{user.username}
                    </span>
                    <div className="flex items-center gap-4 text-sm text-[var(--text-passive)]">
                      <span>{user.stats.followers.toLocaleString()} takipçi</span>
                      <span>{user.stats.chapters.toLocaleString()} bölüm</span>
                    </div>
                  </div>

                  {/* Rozetler - Sadece 2 tane */}
                  <div className="flex gap-2">
                    {user.badges.slice(0, 2).map((badge, index) => {
                      const badgeInfo = getBadgeInfo(badge);
                      return badgeInfo ? (
                        <img
                          key={index}
                          src={badgeInfo.icon}
                          alt={badgeInfo.name}
                          className="w-8 h-8"
                          title={badgeInfo.name}
                        />
                      ) : null;
                    })}
                    {user.badges.length > 2 && (
                      <div className="w-8 h-8 bg-[var(--bg-quaternary)] rounded-full flex items-center justify-center text-sm text-[var(--text-passive)] font-medium">
                        +{user.badges.length - 2}
                      </div>
                    )}
                  </div>

                  {/* Durum */}
                  <div className="relative group">
                    <span className={`px-3 py-2 rounded-full text-sm font-medium ${getStatusColor(user.status)}`}>
                      {user.status === 'active' ? 'Aktif' : user.status === 'banned' ? 'Yasaklı' : 'Askıya Alınmış'}
                    </span>
                    
                    {/* Ban Sebebi Tooltip */}
                    {user.status === 'banned' && user.banReason && (
                      <div className="absolute bottom-full mb-2 left-1/2 transform -translate-x-1/2 w-max max-w-xs p-3 bg-black/90 text-white text-xs rounded-lg opacity-0 group-hover:opacity-100 transition-opacity duration-300 pointer-events-none backdrop-blur-sm z-50">
                        <p className="font-bold mb-1">Ban Sebebi:</p>
                        <p>{user.banReason}</p>
                        <div className="absolute left-1/2 -translate-x-1/2 top-full w-0 h-0 border-x-4 border-x-transparent border-t-4 border-t-black/90"></div>
                      </div>
                    )}
                  </div>

                  {/* 3 Nokta Menü */}
                  <div className="relative role-menu-container">
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        setShowRoleMenu(showRoleMenu === user.id ? null : user.id);
                      }}
                      className="p-3 text-[var(--text-passive)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-quaternary)] rounded-lg transition-all duration-200"
                    >
                      <MoreVertical size={18} />
                    </button>

                    {/* Rol Değiştirme Menüsü */}
                    {showRoleMenu === user.id && (
                      <div className="absolute right-0 top-full mt-2 w-56 bg-[var(--bg-secondary)] border border-[var(--border-primary)] rounded-xl shadow-xl z-50 overflow-hidden">
                        <div className="p-3">
                          <div className="text-sm text-[var(--text-passive)] px-3 py-2 mb-2 font-medium">Rol Değiştir:</div>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleRoleChange(user.id, 'user');
                            }}
                            className="w-full text-left px-4 py-3 text-base hover:bg-[var(--bg-tertiary)] rounded-lg transition-colors flex items-center gap-3"
                          >
                            <Users className="w-5 h-5 text-gray-400" />
                            Kullanıcı
                          </button>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleRoleChange(user.id, 'moderator');
                            }}
                            className="w-full text-left px-4 py-3 text-base hover:bg-[var(--bg-tertiary)] rounded-lg transition-colors flex items-center gap-3"
                          >
                            <Shield className="w-5 h-5 text-blue-400" />
                            Moderatör
                          </button>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleRoleChange(user.id, 'admin');
                            }}
                            className="w-full text-left px-4 py-3 text-base hover:bg-[var(--bg-tertiary)] rounded-lg transition-colors flex items-center gap-3"
                          >
                            <Crown className="w-5 h-5 text-yellow-400" />
                            Admin
                          </button>
                          <div className="border-t border-[var(--border-primary)] my-2"></div>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handlePremiumToggle(user.id);
                            }}
                            className={`w-full text-left px-4 py-3 text-base hover:bg-[var(--bg-tertiary)] rounded-lg transition-colors flex items-center gap-3 ${
                              user.premium ? 'text-yellow-400' : 'text-[var(--text-primary)]'
                            }`}
                          >
                            <Crown className={`w-5 h-5 ${user.premium ? 'text-yellow-400' : 'text-gray-400'}`} />
                            {user.premium ? 'Premium İptal Et' : 'Premium Yap'}
                          </button>
                          <div className="border-t border-[var(--border-primary)] my-2"></div>
                          {user.status === 'banned' ? (
                            <button
                              onClick={(e) => {
                                e.stopPropagation();
                                handleUnbanUser(user.id);
                              }}
                              className="w-full text-left px-4 py-3 text-base hover:bg-green-500/20 rounded-lg transition-colors flex items-center gap-3 text-green-400"
                            >
                              <CheckCircle className="w-5 h-5" />
                              Banı Kaldır
                            </button>
                          ) : (
                            <button
                              onClick={(e) => {
                                e.stopPropagation();
                                handleBanUser(user);
                              }}
                              className="w-full text-left px-4 py-3 text-base hover:bg-orange-500/20 rounded-lg transition-colors flex items-center gap-3 text-orange-400"
                            >
                              <Ban className="w-5 h-5" />
                              Kullanıcıyı Banla
                            </button>
                          )}
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleDeleteUser(user);
                            }}
                            className="w-full text-left px-4 py-3 text-base hover:bg-red-500/20 rounded-lg transition-colors flex items-center gap-3 text-red-400"
                          >
                            <Trash2 className="w-5 h-5" />
                            Kullanıcıyı Sil
                          </button>
                        </div>
                      </div>
                    )}
                  </div>
                </div>
              </div>

              {/* Genişletilmiş Detaylar */}
              <AnimatePresence>
                {expandedUser === user.id && (
                  <motion.div
                    initial={{ opacity: 0, height: 0, paddingTop: 0, paddingBottom: 0 }}
                    animate={{
                      opacity: 1,
                      height: 'auto',
                      paddingTop: 16,
                      paddingBottom: 16,
                      transition: {
                        height: { duration: 0.3, ease: "easeInOut" },
                        opacity: { duration: 0.2, delay: 0.1 },
                        paddingTop: { duration: 0.3, ease: "easeInOut" },
                        paddingBottom: { duration: 0.3, ease: "easeInOut" }
                      }
                    }}
                    exit={{
                      opacity: 0,
                      height: 0,
                      paddingTop: 0,
                      paddingBottom: 0,
                      transition: {
                        height: { duration: 0.3, ease: "easeInOut", delay: 0.1 },
                        opacity: { duration: 0.2 },
                        paddingTop: { duration: 0.3, ease: "easeInOut", delay: 0.1 },
                        paddingBottom: { duration: 0.3, ease: "easeInOut", delay: 0.1 }
                      }
                    }}
                    className="border-t border-[var(--border-primary)] bg-[var(--bg-quaternary)]/20 overflow-hidden"
                    style={{ paddingLeft: 24, paddingRight: 24 }}
                  >
                    <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
                      {/* Sol Kolon */}
                      <div className="space-y-4">
                        {/* Bio */}
                        <div>
                          <h4 className="text-sm font-semibold text-[var(--text-primary)] mb-2">Hakkında</h4>
                          <p className="text-sm text-[var(--text-secondary)]">{user.bio}</p>
                        </div>

                        {/* İstatistikler */}
                        <div>
                          <h4 className="text-base font-semibold text-[var(--text-primary)] mb-3">İstatistikler</h4>
                          <div className="grid grid-cols-3 gap-4">
                            <div className="text-center p-4 bg-[var(--bg-tertiary)] rounded-lg">
                              <div className="text-xl font-bold text-[var(--text-primary)] mb-1">{user.stats.followers.toLocaleString()}</div>
                              <div className="text-sm text-[var(--text-passive)]">Takipçi</div>
                            </div>
                            <div className="text-center p-4 bg-[var(--bg-tertiary)] rounded-lg">
                              <div className="text-xl font-bold text-[var(--text-primary)] mb-1">{user.stats.chapters.toLocaleString()}</div>
                              <div className="text-sm text-[var(--text-passive)]">Bölüm</div>
                            </div>
                            <div className="text-center p-4 bg-[var(--bg-tertiary)] rounded-lg">
                              <div className="text-xl font-bold text-[var(--text-primary)] mb-1">{user.stats.points.toLocaleString()}</div>
                              <div className="text-sm text-[var(--text-passive)]">Puan</div>
                            </div>
                          </div>
                        </div>

                        {/* Favori Türler */}
                        <div>
                          <h4 className="text-sm font-semibold text-[var(--text-primary)] mb-2">Favori Türler</h4>
                          <div className="flex flex-wrap gap-1">
                            {user.favoriteGenres.map((genre, index) => (
                              <span
                                key={index}
                                className="px-2 py-1 bg-[var(--bg-tertiary)] text-[var(--text-secondary)] rounded text-xs"
                              >
                                {genre}
                              </span>
                            ))}
                          </div>
                        </div>
                      </div>

                      {/* Sağ Kolon */}
                      <div className="space-y-4">
                        {/* Tüm Rozetler */}
                        <div>
                          <div className="flex items-center justify-between mb-2">
                            <h4 className="text-sm font-semibold text-[var(--text-primary)]">Rozetler</h4>
                            <button
                              onClick={(e) => {
                                e.stopPropagation();
                                handleBadgeManagement(user);
                              }}
                              className="p-2 bg-[var(--accent)]/20 hover:bg-[var(--accent)]/30 text-[var(--accent)] rounded-lg transition-all duration-200 flex items-center gap-1"
                              title="Rozet Yönet"
                            >
                              <Plus className="w-4 h-4" />
                              <span className="text-xs font-medium">Yönet</span>
                            </button>
                          </div>
                          <div className="flex flex-wrap gap-2">
                            {user.badges.map((badge, index) => renderBadge(badge, index, true))}
                            {user.badges.length === 0 && (
                              <span className="text-[var(--text-passive)] text-xs">Henüz rozet kazanılmamış</span>
                            )}
                          </div>
                        </div>

                        {/* Tarih Bilgileri */}
                        <div>
                          <h4 className="text-sm font-semibold text-[var(--text-primary)] mb-2">Hesap Bilgileri</h4>
                          <div className="space-y-2 text-sm">
                            <div className="flex justify-between">
                              <span className="text-[var(--text-secondary)]">E-posta:</span>
                              <span className="text-[var(--text-primary)]">{user.email}</span>
                            </div>
                            <div className="flex justify-between">
                              <span className="text-[var(--text-secondary)]">Katılım:</span>
                              <span className="text-[var(--text-primary)]">{new Date(user.joinDate).toLocaleDateString('tr-TR')}</span>
                            </div>
                            <div className="flex justify-between">
                              <span className="text-[var(--text-secondary)]">Son Aktiflik:</span>
                              <span className="text-[var(--text-primary)]">{user.lastActiveDetails}</span>
                            </div>
                            <div className="flex justify-between">
                              <span className="text-[var(--text-secondary)]">Okuma Süresi:</span>
                              <span className="text-[var(--text-primary)]">{user.totalReadingTime} saat</span>
                            </div>
                            {user.status === 'banned' && user.banReason && (
                              <div className="flex justify-between">
                                <span className="text-[var(--text-secondary)]">Ban Sebebi:</span>
                                <span className="text-red-400 text-right max-w-xs">{user.banReason}</span>
                              </div>
                            )}
                          </div>
                        </div>
                      </div>
                    </div>
                  </motion.div>
                )}
              </AnimatePresence>
            </motion.div>
          ))}
        </div>

        {/* Boş Durum */}
        {sortedUsers.length === 0 && (
          <div className="text-center py-16">
            <Users className="w-16 h-16 text-[var(--text-passive)] mx-auto mb-4" />
            <h3 className="text-xl font-semibold text-[var(--text-secondary)] mb-2">Kullanıcı bulunamadı</h3>
            <p className="text-[var(--text-passive)]">Arama kriterlerinizi değiştirmeyi deneyin</p>
          </div>
        )}
      </motion.div>

      {/* Silme Onay Modalı */}
      {showDeleteModal && userToDelete && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-md shadow-2xl border border-[var(--border-primary)]">
            <div className="p-6 border-b border-[var(--border-primary)]">
              <div className="flex items-center gap-3">
                <div className="p-2 bg-red-500/20 rounded-lg">
                  <AlertTriangle className="w-6 h-6 text-red-400" />
                </div>
                <div>
                  <h2 className="text-xl font-bold text-[var(--text-primary)]">Kullanıcıyı Sil</h2>
                  <p className="text-[var(--text-secondary)] text-sm">Bu işlem geri alınamaz</p>
                </div>
              </div>
            </div>

            <div className="p-6">
              <p className="text-[var(--text-primary)] mb-2">
                <span className="font-semibold">{userToDelete.username}</span> kullanıcısını silmek istediğinizden emin misiniz?
              </p>
              <p className="text-[var(--text-secondary)] text-sm">
                Bu kullanıcıya ait tüm veriler kalıcı olarak silinecektir.
              </p>
            </div>

            <div className="flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-tertiary)]">
              <button
                onClick={() => setShowDeleteModal(false)}
                className="px-6 py-3 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-quaternary)] rounded-xl transition-all duration-200 font-medium border border-[var(--border-primary)]"
              >
                İptal
              </button>
              <button
                onClick={confirmDeleteUser}
                className="bg-gradient-to-r from-red-600 to-red-700 hover:from-red-700 hover:to-red-800 px-6 py-3 rounded-xl font-medium transition-all duration-300 shadow-lg text-white"
              >
                Sil
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Yeni Kullanıcı Modalı */}
      {showAddUserModal && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-md shadow-2xl border border-[var(--border-primary)]">
            <div className="p-6 border-b border-[var(--border-primary)]">
              <div className="flex items-center gap-3">
                <div className="p-2 bg-green-500/20 rounded-lg">
                  <UserPlus className="w-6 h-6 text-green-400" />
                </div>
                <div>
                  <h2 className="text-xl font-bold text-[var(--text-primary)]">Yeni Kullanıcı Ekle</h2>
                  <p className="text-[var(--text-secondary)] text-sm">Yeni kullanıcı hesabı oluşturun</p>
                </div>
              </div>
            </div>

            <div className="p-6 space-y-4">
              <div>
                <label className="block text-sm font-medium text-[var(--text-primary)] mb-2">
                  Kullanıcı Adı (Nick)
                </label>
                <input
                  type="text"
                  value={newUser.username}
                  onChange={(e) => setNewUser(prev => ({ ...prev, username: e.target.value }))}
                  placeholder="Kullanıcı adını girin"
                  className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-primary)] mb-2">
                  E-posta
                </label>
                <input
                  type="email"
                  value={newUser.email}
                  onChange={(e) => setNewUser(prev => ({ ...prev, email: e.target.value }))}
                  placeholder="E-posta adresini girin"
                  className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-primary)] mb-2">
                  Şifre
                </label>
                <input
                  type="password"
                  value={newUser.password}
                  onChange={(e) => setNewUser(prev => ({ ...prev, password: e.target.value }))}
                  placeholder="Şifreyi girin"
                  className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)]"
                />
              </div>
            </div>

            <div className="flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-tertiary)]">
              <button
                onClick={() => {
                  setShowAddUserModal(false);
                  setNewUser({ username: '', email: '', password: '' });
                }}
                className="px-6 py-3 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-quaternary)] rounded-xl transition-all duration-200 font-medium border border-[var(--border-primary)]"
              >
                İptal
              </button>
              <button
                onClick={handleAddUser}
                className="bg-gradient-to-r from-green-600 to-green-700 hover:from-green-700 hover:to-green-800 px-6 py-3 rounded-xl font-medium transition-all duration-300 shadow-lg text-white"
              >
                Kullanıcı Ekle
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Ban Modalı */}
      {showBanModal && userToBan && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-md shadow-2xl border border-[var(--border-primary)]">
            <div className="p-6 border-b border-[var(--border-primary)]">
              <div className="flex items-center gap-3">
                <div className="p-2 bg-orange-500/20 rounded-lg">
                  <Ban className="w-6 h-6 text-orange-400" />
                </div>
                <div>
                  <h2 className="text-xl font-bold text-[var(--text-primary)]">Kullanıcıyı Banla</h2>
                  <p className="text-[var(--text-secondary)] text-sm">Bu kullanıcıyı banlamak istediğinizden emin misiniz?</p>
                </div>
              </div>
            </div>

            <div className="p-6">
              <p className="text-[var(--text-primary)] mb-4">
                <span className="font-semibold">{userToBan.username}</span> kullanıcısını banlıyorsunuz.
              </p>
              
              <div>
                <label className="block text-sm font-medium text-[var(--text-primary)] mb-2">
                  Ban Sebebi <span className="text-red-400">*</span>
                </label>
                <textarea
                  value={banReason}
                  onChange={(e) => setBanReason(e.target.value)}
                  placeholder="Ban sebebini detaylı olarak açıklayın..."
                  rows={4}
                  className="w-full bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-3 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)] placeholder-[var(--text-passive)] resize-none"
                />
                <p className="text-xs text-[var(--text-passive)] mt-1">
                  Bu sebep kullanıcıya gösterilecektir.
                </p>
              </div>
            </div>

            <div className="flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-tertiary)]">
              <button
                onClick={() => {
                  setShowBanModal(false);
                  setUserToBan(null);
                  setBanReason('');
                }}
                className="px-6 py-3 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-quaternary)] rounded-xl transition-all duration-200 font-medium border border-[var(--border-primary)]"
              >
                İptal
              </button>
              <button
                onClick={confirmBanUser}
                className="bg-gradient-to-r from-orange-600 to-red-600 hover:from-orange-700 hover:to-red-700 px-6 py-3 rounded-xl font-medium transition-all duration-300 shadow-lg text-white"
              >
                Banla
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Rozet Yönetimi Modalı */}
      {showBadgeModal && userForBadge && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50 p-4">
          <div className="bg-[var(--bg-secondary)] rounded-2xl w-full max-w-2xl shadow-2xl border border-[var(--border-primary)] max-h-[80vh] overflow-hidden">
            <div className="p-6 border-b border-[var(--border-primary)]">
              <div className="flex items-center gap-3">
                <div className="p-2 bg-[var(--accent)]/20 rounded-lg">
                  <Award className="w-6 h-6 text-[var(--accent)]" />
                </div>
                <div>
                  <h2 className="text-xl font-bold text-[var(--text-primary)]">Rozet Yönetimi</h2>
                  <p className="text-[var(--text-secondary)] text-sm">{userForBadge.username} için rozet ekle/çıkar</p>
                </div>
              </div>
            </div>

            <div className="p-6 overflow-y-auto max-h-[60vh]">
              <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
                {/* Mevcut Rozetler */}
                <div>
                  <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Mevcut Rozetler</h3>
                  <div className="space-y-3">
                    {userForBadge.badges.length > 0 ? (
                      userForBadge.badges.map((badgeName, index) => {
                        const badgeInfo = getBadgeInfo(badgeName);
                        return badgeInfo ? (
                          <div
                            key={index}
                            className="flex items-center justify-between p-3 bg-[var(--bg-tertiary)] rounded-lg border border-[var(--border-primary)]"
                          >
                            <div className="flex items-center gap-3">
                              <img
                                src={badgeInfo.icon}
                                alt={badgeInfo.name}
                                className="w-8 h-8"
                              />
                              <div>
                                <div className="font-medium text-[var(--text-primary)]">{badgeInfo.name}</div>
                                <div className="text-xs text-[var(--text-secondary)]">{badgeInfo.description}</div>
                              </div>
                            </div>
                            <button
                              onClick={() => handleRemoveBadge(badgeName)}
                              className="p-2 bg-red-500/20 hover:bg-red-500/30 text-red-400 rounded-lg transition-all duration-200"
                              title="Rozeti Kaldır"
                            >
                              <Trash2 className="w-4 h-4" />
                            </button>
                          </div>
                        ) : null;
                      })
                    ) : (
                      <div className="text-center py-8">
                        <Award className="w-12 h-12 text-[var(--text-passive)] mx-auto mb-3" />
                        <p className="text-[var(--text-passive)]">Henüz rozet yok</p>
                      </div>
                    )}
                  </div>
                </div>

                {/* Eklenebilir Rozetler */}
                <div>
                  <h3 className="text-lg font-semibold text-[var(--text-primary)] mb-4">Eklenebilir Rozetler</h3>
                  <div className="space-y-3">
                    {badgesData.rozetler
                      .filter(badge => !userForBadge.badges.includes(badge.name))
                      .map((badge, index) => (
                        <div
                          key={index}
                          className="flex items-center justify-between p-3 bg-[var(--bg-tertiary)] rounded-lg border border-[var(--border-primary)] hover:border-[var(--accent)]/30 transition-all duration-200"
                        >
                          <div className="flex items-center gap-3">
                            <img
                              src={badge.icon}
                              alt={badge.name}
                              className="w-8 h-8"
                            />
                            <div>
                              <div className="font-medium text-[var(--text-primary)]">{badge.name}</div>
                              <div className="text-xs text-[var(--text-secondary)]">{badge.description}</div>
                            </div>
                          </div>
                          <button
                            onClick={() => handleAddBadge(badge.name)}
                            className="p-2 bg-green-500/20 hover:bg-green-500/30 text-green-400 rounded-lg transition-all duration-200"
                            title="Rozeti Ekle"
                          >
                            <Plus className="w-4 h-4" />
                          </button>
                        </div>
                      ))}
                    {badgesData.rozetler.filter(badge => !userForBadge.badges.includes(badge.name)).length === 0 && (
                      <div className="text-center py-8">
                        <CheckCircle className="w-12 h-12 text-green-400 mx-auto mb-3" />
                        <p className="text-[var(--text-secondary)]">Tüm rozetler kazanılmış!</p>
                      </div>
                    )}
                  </div>
                </div>
              </div>
            </div>

            <div className="flex justify-end gap-3 p-6 border-t border-[var(--border-primary)] bg-[var(--bg-tertiary)]">
              <button
                onClick={() => {
                  setShowBadgeModal(false);
                  setUserForBadge(null);
                }}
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
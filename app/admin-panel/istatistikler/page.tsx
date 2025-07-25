'use client';

import { useState, useEffect } from 'react';
import { motion } from 'framer-motion';
import {
  TrendingUp,
  Users,
  MessageSquareWarning,
  BookOpen,
  Eye,
  Heart,
  MessageCircle,
  Calendar,
  Clock,
  Target,
  Zap,
  Award,
  Activity,
  BarChart3,
  PieChart,
  LineChart,
  Download,
  RefreshCw,
  Filter,
  ArrowUp,
  ArrowDown,
  Minus,
  Star,
  Crown,
  Shield,
  CheckCircle,
  XCircle,
  AlertTriangle
} from 'lucide-react';
  


interface Stats {
  totalUsers: number;
  activeUsers: number;
  totalSeries: number;
  totalChapters: number;
  totalComments: number;
  totalComplaints: number;
  totalViews: number;
  totalLikes: number;
  premiumUsers: number;
  todayStats: {
    newUsers: number;
    newComments: number;
    newComplaints: number;
    views: number;
  };
  weeklyGrowth: {
    users: number;
    series: number;
    comments: number;
    views: number;
  };
  topSeries: Array<{
    title: string;
    views: number;
    likes: number;
    comments: number;
  }>;
  userActivity: Array<{
    hour: number;
    users: number;
  }>;
}

export default function StatisticsPage() {
  const [stats, setStats] = useState<Stats | null>(null);
  const [loading, setLoading] = useState(true);
  const [timeRange, setTimeRange] = useState<'today' | 'week' | 'month' | 'year'>('week');
  const [refreshing, setRefreshing] = useState(false);

  useEffect(() => {
    setTimeout(() => {
      const mockStats: Stats = {
        totalUsers: 15847,
        activeUsers: 8923,
        totalSeries: 342,
        totalChapters: 12847,
        totalComments: 89234,
        totalComplaints: 156,
        totalViews: 2847293,
        totalLikes: 234891,
        premiumUsers: 1247,
        todayStats: {
          newUsers: 47,
          newComments: 892,
          newComplaints: 12,
          views: 18472
        },
        weeklyGrowth: {
          users: 12.5,
          series: 8.3,
          comments: 15.7,
          views: 23.4
        },
        topSeries: [
          { title: 'Solo Leveling', views: 284729, likes: 23847, comments: 8923 },
          { title: 'Tower of God', views: 198472, likes: 18472, comments: 6847 },
          { title: 'The Beginning After The End', views: 156847, likes: 15623, comments: 5234 },
          { title: 'One Piece', views: 134729, likes: 12847, comments: 4892 },
          { title: 'Attack on Titan', views: 98472, likes: 9847, comments: 3456 }
        ],
        userActivity: [
          { hour: 0, users: 234 }, { hour: 1, users: 189 }, { hour: 2, users: 156 },
          { hour: 3, users: 123 }, { hour: 4, users: 98 }, { hour: 5, users: 145 },
          { hour: 6, users: 234 }, { hour: 7, users: 456 }, { hour: 8, users: 678 },
          { hour: 9, users: 789 }, { hour: 10, users: 892 }, { hour: 11, users: 934 },
          { hour: 12, users: 1023 }, { hour: 13, users: 1156 }, { hour: 14, users: 1234 },
          { hour: 15, users: 1345 }, { hour: 16, users: 1456 }, { hour: 17, users: 1567 },
          { hour: 18, users: 1678 }, { hour: 19, users: 1789 }, { hour: 20, users: 1892 },
          { hour: 21, users: 1756 }, { hour: 22, users: 1623 }, { hour: 23, users: 1234 }
        ]
      };
      setStats(mockStats);
      setLoading(false);
    }, 500);
  }, [timeRange]);

  const handleRefresh = async () => {
    setRefreshing(true);
    setTimeout(() => {
      setRefreshing(false);
    }, 1000);
  };

  const getGrowthIcon = (growth: number) => {
    if (growth > 0) return <ArrowUp className="w-4 h-4 text-green-400" />;
    if (growth < 0) return <ArrowDown className="w-4 h-4 text-red-400" />;
    return <Minus className="w-4 h-4 text-gray-400" />;
  };

  const getGrowthColor = (growth: number) => {
    if (growth > 0) return 'text-green-400';
    if (growth < 0) return 'text-red-400';
    return 'text-gray-400';
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-[var(--accent)]"></div>
      </div>
    );
  }

  if (!stats) return null;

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
            <h1 className="text-3xl font-bold text-[var(--text-primary)] mb-2">İstatistikler</h1>
            <p className="text-[var(--text-secondary)]">Site performansı ve kullanıcı analitikleri</p>
          </div>
          
          <div className="flex items-center gap-3">
            <select
              value={timeRange}
              onChange={(e) => setTimeRange(e.target.value as any)}
              className="bg-[var(--bg-tertiary)] border border-[var(--border-primary)] rounded-xl px-4 py-2 focus:outline-none focus:border-[var(--accent)] transition-all duration-300 text-[var(--text-primary)]"
            >
              <option value="today">Bugün</option>
              <option value="week">Bu Hafta</option>
              <option value="month">Bu Ay</option>
              <option value="year">Bu Yıl</option>
            </select>
            
            <button
              onClick={handleRefresh}
              disabled={refreshing}
              className="bg-blue-600 hover:bg-blue-700 px-4 py-2 rounded-xl flex items-center gap-2 transition-all duration-300 shadow-lg hover:shadow-blue-500/25 text-white disabled:opacity-50"
            >
              <RefreshCw className={`w-5 h-5 ${refreshing ? 'animate-spin' : ''}`} />
              Yenile
            </button>
          </div>
        </div>
      </motion.div>

      {/* Ana Metrikler */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.1 }}
        className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6"
      >
        {/* Toplam Kullanıcı */}
        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center justify-between mb-4">
            <div className="p-3 bg-blue-500/20 rounded-xl">
              <Users className="w-6 h-6 text-blue-400" />
            </div>
            <div className="flex items-center gap-2">
              {getGrowthIcon(stats.weeklyGrowth.users)}
              <span className={`text-sm font-medium ${getGrowthColor(stats.weeklyGrowth.users)}`}>
                %{Math.abs(stats.weeklyGrowth.users)}
              </span>
            </div>
          </div>
          <div>
            <p className="text-[var(--text-secondary)] text-sm mb-1">Toplam Kullanıcı</p>
            <p className="text-2xl font-bold text-[var(--text-primary)]">{stats.totalUsers.toLocaleString()}</p>
          </div>
        </div>

        {/* Aktif Kullanıcılar */}
        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center justify-between mb-4">
            <div className="p-3 bg-green-500/20 rounded-xl">
              <Activity className="w-6 h-6 text-green-400" />
            </div>
            <div className="w-3 h-3 bg-green-400 rounded-full animate-pulse"></div>
          </div>
          <div>
            <p className="text-[var(--text-secondary)] text-sm mb-1">Aktif Kullanıcı</p>
            <p className="text-2xl font-bold text-[var(--text-primary)]">{stats.activeUsers.toLocaleString()}</p>
          </div>
        </div>

        {/* Toplam Görüntülenme */}
        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center justify-between mb-4">
            <div className="p-3 bg-purple-500/20 rounded-xl">
              <Eye className="w-6 h-6 text-purple-400" />
            </div>
            <div className="flex items-center gap-2">
              {getGrowthIcon(stats.weeklyGrowth.views)}
              <span className={`text-sm font-medium ${getGrowthColor(stats.weeklyGrowth.views)}`}>
                %{Math.abs(stats.weeklyGrowth.views)}
              </span>
            </div>
          </div>
          <div>
            <p className="text-[var(--text-secondary)] text-sm mb-1">Toplam Görüntülenme</p>
            <p className="text-2xl font-bold text-[var(--text-primary)]">{(stats.totalViews / 1000000).toFixed(1)}M</p>
          </div>
        </div>

        {/* Premium Kullanıcılar */}
        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center justify-between mb-4">
            <div className="p-3 bg-yellow-500/20 rounded-xl">
              <Crown className="w-6 h-6 text-yellow-400" />
            </div>
            <span className="text-sm text-[var(--text-secondary)]">
              %{Math.round((stats.premiumUsers / stats.totalUsers) * 100)} oran
            </span>
          </div>
          <div>
            <p className="text-[var(--text-secondary)] text-sm mb-1">Premium Üye</p>
            <p className="text-2xl font-bold text-[var(--text-primary)]">{stats.premiumUsers.toLocaleString()}</p>
          </div>
        </div>
      </motion.div>

      {/* Detaylı Analiz */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.2 }}
        className="grid grid-cols-1 lg:grid-cols-2 gap-6"
      >
        {/* Günlük İstatistikler */}
        <div className="bg-[var(--bg-secondary)] rounded-xl border border-[var(--border-primary)]">
          <div className="p-6 border-b border-[var(--border-primary)]">
            <div className="flex items-center gap-3">
              <div className="p-2 bg-blue-500/20 rounded-lg">
                <Calendar className="w-5 h-5 text-blue-400" />
              </div>
              <div>
                <h2 className="text-xl font-bold text-[var(--text-primary)]">Günlük Aktivite</h2>
                <p className="text-[var(--text-secondary)] text-sm">Bugünkü performans metrikleri</p>
              </div>
            </div>
          </div>
          
          <div className="p-6">
            <div className="grid grid-cols-2 gap-4">
              <div className="bg-[var(--bg-tertiary)] rounded-lg p-4">
                <div className="flex items-center gap-3 mb-2">
                  <Users className="w-5 h-5 text-green-400" />
                  <span className="text-sm font-medium text-[var(--text-primary)]">Yeni Üye</span>
                </div>
                <p className="text-2xl font-bold text-[var(--text-primary)]">{stats.todayStats.newUsers}</p>
              </div>
              
              <div className="bg-[var(--bg-tertiary)] rounded-lg p-4">
                <div className="flex items-center gap-3 mb-2">
                  <MessageCircle className="w-5 h-5 text-blue-400" />
                  <span className="text-sm font-medium text-[var(--text-primary)]">Yorum</span>
                </div>
                <p className="text-2xl font-bold text-[var(--text-primary)]">{stats.todayStats.newComments}</p>
              </div>
              
              <div className="bg-[var(--bg-tertiary)] rounded-lg p-4">
                <div className="flex items-center gap-3 mb-2">
                  <Eye className="w-5 h-5 text-purple-400" />
                  <span className="text-sm font-medium text-[var(--text-primary)]">Görüntülenme</span>
                </div>
                <p className="text-2xl font-bold text-[var(--text-primary)]">{stats.todayStats.views.toLocaleString()}</p>
              </div>
              
              <div className="bg-[var(--bg-tertiary)] rounded-lg p-4">
                <div className="flex items-center gap-3 mb-2">
                  <MessageSquareWarning className="w-5 h-5 text-red-400" />
                  <span className="text-sm font-medium text-[var(--text-primary)]">Şikayet</span>
                </div>
                <p className="text-2xl font-bold text-[var(--text-primary)]">{stats.todayStats.newComplaints}</p>
              </div>
            </div>
          </div>
        </div>

        {/* En Popüler Seriler */}
        <div className="bg-[var(--bg-secondary)] rounded-xl border border-[var(--border-primary)]">
          <div className="p-6 border-b border-[var(--border-primary)]">
            <div className="flex items-center gap-3">
              <div className="p-2 bg-yellow-500/20 rounded-lg">
                <Star className="w-5 h-5 text-yellow-400" />
              </div>
              <div>
                <h2 className="text-xl font-bold text-[var(--text-primary)]">Popüler Seriler</h2>
                <p className="text-[var(--text-secondary)] text-sm">En çok görüntülenen içerikler</p>
              </div>
            </div>
          </div>
          
          <div className="p-6">
            <div className="space-y-4">
              {stats.topSeries.map((series, index) => (
                <div key={index} className="flex items-center justify-between p-3 bg-[var(--bg-tertiary)] rounded-lg">
                  <div className="flex items-center gap-3">
                    <div className={`w-8 h-8 rounded-lg flex items-center justify-center text-white font-bold text-sm ${
                      index === 0 ? 'bg-yellow-500' :
                      index === 1 ? 'bg-gray-400' :
                      index === 2 ? 'bg-amber-600' :
                      'bg-blue-500'
                    }`}>
                      {index + 1}
                    </div>
                    <div>
                      <h3 className="font-semibold text-[var(--text-primary)]">{series.title}</h3>
                      <p className="text-sm text-[var(--text-secondary)]">{series.views.toLocaleString()} görüntülenme</p>
                    </div>
                  </div>
                  <div className="flex items-center gap-3 text-sm">
                    <div className="flex items-center gap-1">
                      <Heart className="w-4 h-4 text-red-400" />
                      <span className="text-[var(--text-secondary)]">{series.likes.toLocaleString()}</span>
                    </div>
                    <div className="flex items-center gap-1">
                      <MessageCircle className="w-4 h-4 text-blue-400" />
                      <span className="text-[var(--text-secondary)]">{series.comments.toLocaleString()}</span>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      </motion.div>

      {/* Kullanıcı Aktivite Grafiği */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.3 }}
        className="bg-[var(--bg-secondary)] rounded-xl border border-[var(--border-primary)]"
      >
        <div className="p-6 border-b border-[var(--border-primary)]">
          <div className="flex items-center gap-3">
            <div className="p-2 bg-purple-500/20 rounded-lg">
              <BarChart3 className="w-5 h-5 text-purple-400" />
            </div>
            <div>
              <h2 className="text-xl font-bold text-[var(--text-primary)]">Saatlik Kullanıcı Aktivitesi</h2>
              <p className="text-[var(--text-secondary)] text-sm">24 saatlik kullanıcı dağılımı</p>
            </div>
          </div>
        </div>
        
        <div className="p-6">
          <div className="flex items-end justify-between h-64 gap-1">
            {stats.userActivity.map((activity, index) => {
              const maxUsers = Math.max(...stats.userActivity.map(a => a.users));
              const height = (activity.users / maxUsers) * 100;
              
              return (
                <div key={index} className="flex flex-col items-center gap-2 flex-1 group">
                  <div className="relative">
                    <motion.div
                      initial={{ height: 0 }}
                      animate={{ height: `${height}%` }}
                      transition={{ delay: index * 0.02, duration: 0.5 }}
                      className="bg-gradient-to-t from-purple-600 to-purple-400 rounded-t-lg transition-all duration-300 hover:from-purple-500 hover:to-purple-300 min-w-[8px] group-hover:shadow-lg"
                    />
                    
                    {/* Tooltip */}
                    <div className="absolute bottom-full mb-2 left-1/2 transform -translate-x-1/2 bg-black/90 text-white text-xs rounded-lg px-2 py-1 opacity-0 group-hover:opacity-100 transition-opacity whitespace-nowrap">
                      <div>{activity.hour}:00</div>
                      <div>{activity.users} kullanıcı</div>
                    </div>
                  </div>
                  
                  <div className="text-xs text-[var(--text-secondary)] font-medium">
                    {activity.hour}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </motion.div>

      {/* Sistem Sağlığı */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.4 }}
        className="grid grid-cols-1 md:grid-cols-3 gap-6"
      >
        {/* Sistem Durumu */}
        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center gap-4 mb-4">
            <div className="p-3 bg-green-500/20 rounded-xl">
              <CheckCircle className="w-6 h-6 text-green-400" />
            </div>
            <div>
              <h3 className="text-lg font-bold text-[var(--text-primary)]">Sistem Durumu</h3>
              <p className="text-sm text-[var(--text-secondary)]">Tüm sistemler çalışıyor</p>
            </div>
          </div>
          <div className="text-3xl font-bold text-green-400 mb-1">99.9%</div>
          <p className="text-sm text-[var(--text-secondary)]">Uptime</p>
        </div>

        {/* Performans */}
        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center gap-4 mb-4">
            <div className="p-3 bg-blue-500/20 rounded-xl">
              <Zap className="w-6 h-6 text-blue-400" />
            </div>
            <div>
              <h3 className="text-lg font-bold text-[var(--text-primary)]">Performans</h3>
              <p className="text-sm text-[var(--text-secondary)]">Ortalama yanıt süresi</p>
            </div>
          </div>
          <div className="text-3xl font-bold text-blue-400 mb-1">127ms</div>
          <p className="text-sm text-[var(--text-secondary)]">Hızlı</p>
        </div>

        {/* Güvenlik */}
        <div className="bg-[var(--bg-secondary)] rounded-xl p-6 border border-[var(--border-primary)]">
          <div className="flex items-center gap-4 mb-4">
            <div className="p-3 bg-purple-500/20 rounded-xl">
              <Shield className="w-6 h-6 text-purple-400" />
            </div>
            <div>
              <h3 className="text-lg font-bold text-[var(--text-primary)]">Güvenlik</h3>
              <p className="text-sm text-[var(--text-secondary)]">Güvenlik durumu</p>
            </div>
          </div>
          <div className="text-3xl font-bold text-purple-400 mb-1">Güvenli</div>
          <p className="text-sm text-[var(--text-secondary)]">Tehdit yok</p>
        </div>
      </motion.div>
    </div>
  );
}
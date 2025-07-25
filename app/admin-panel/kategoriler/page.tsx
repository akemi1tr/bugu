'use client'

import { useState } from 'react'
import { motion } from 'framer-motion'
import { 
  Plus, 
  Edit3, 
  Trash2, 
  Tag,
  Hash,
  Palette,
  Eye,
  EyeOff
} from 'lucide-react'

interface Category {
  id: string
  name: string
  slug: string
  color: string
  description: string
  seriesCount: number
  isActive: boolean
  createdAt: string
}

export default function KategorilerPage() {
  const [categories, setCategories] = useState<Category[]>([
    {
      id: '1',
      name: 'Aksiyon',
      slug: 'aksiyon',
      color: '#ef4444',
      description: 'Heyecan verici aksiyon serileri',
      seriesCount: 45,
      isActive: true,
      createdAt: '2024-01-15'
    },
    {
      id: '2',
      name: 'Romantik',
      slug: 'romantik',
      color: '#ec4899',
      description: 'Aşk ve romantizm dolu hikayeler',
      seriesCount: 32,
      isActive: true,
      createdAt: '2024-01-10'
    },
    {
      id: '3',
      name: 'Fantastik',
      slug: 'fantastik',
      color: '#8b5cf6',
      description: 'Büyülü dünyalar ve fantastik maceralar',
      seriesCount: 28,
      isActive: true,
      createdAt: '2024-01-08'
    },
    {
      id: '4',
      name: 'Komedi',
      slug: 'komedi',
      color: '#f59e0b',
      description: 'Eğlenceli ve komik hikayeler',
      seriesCount: 19,
      isActive: false,
      createdAt: '2024-01-05'
    }
  ])

  const [showAddModal, setShowAddModal] = useState(false)
  const [editingCategory, setEditingCategory] = useState<Category | null>(null)
  const [newCategory, setNewCategory] = useState({
    name: '',
    slug: '',
    color: '#3b82f6',
    description: ''
  })

  const generateSlug = (name: string) => {
    return name
      .toLowerCase()
      .replace(/ğ/g, 'g')
      .replace(/ü/g, 'u')
      .replace(/ş/g, 's')
      .replace(/ı/g, 'i')
      .replace(/ö/g, 'o')
      .replace(/ç/g, 'c')
      .replace(/[^a-z0-9]/g, '-')
      .replace(/-+/g, '-')
      .replace(/^-|-$/g, '')
  }

  const handleNameChange = (name: string) => {
    setNewCategory({
      ...newCategory,
      name,
      slug: generateSlug(name)
    })
  }

  const handleAddCategory = () => {
    if (!newCategory.name || !newCategory.description) return

    const category: Category = {
      id: Date.now().toString(),
      name: newCategory.name,
      slug: newCategory.slug,
      color: newCategory.color,
      description: newCategory.description,
      seriesCount: 0,
      isActive: true,
      createdAt: new Date().toISOString().split('T')[0]
    }

    setCategories([...categories, category])
    setNewCategory({ name: '', slug: '', color: '#3b82f6', description: '' })
    setShowAddModal(false)
  }

  const handleEditCategory = (category: Category) => {
    setEditingCategory(category)
    setNewCategory({
      name: category.name,
      slug: category.slug,
      color: category.color,
      description: category.description
    })
    setShowAddModal(true)
  }

  const handleUpdateCategory = () => {
    if (!editingCategory || !newCategory.name || !newCategory.description) return

    setCategories(categories.map(cat => 
      cat.id === editingCategory.id 
        ? { ...cat, ...newCategory }
        : cat
    ))
    
    setEditingCategory(null)
    setNewCategory({ name: '', slug: '', color: '#3b82f6', description: '' })
    setShowAddModal(false)
  }

  const handleDeleteCategory = (id: string) => {
    setCategories(categories.filter(cat => cat.id !== id))
  }

  const toggleCategoryStatus = (id: string) => {
    setCategories(categories.map(cat => 
      cat.id === id ? { ...cat, isActive: !cat.isActive } : cat
    ))
  }

  const colorOptions = [
    '#ef4444', '#f97316', '#f59e0b', '#eab308', '#84cc16',
    '#22c55e', '#10b981', '#14b8a6', '#06b6d4', '#0ea5e9',
    '#3b82f6', '#6366f1', '#8b5cf6', '#a855f7', '#d946ef',
    '#ec4899', '#f43f5e', '#64748b', '#6b7280', '#374151'
  ]

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold text-[var(--text-primary)] mb-2">Kategori Yönetimi</h1>
          <p className="text-[var(--text-secondary)]">Seri kategorilerini yönetin</p>
        </div>
        <button
          onClick={() => setShowAddModal(true)}
          className="flex items-center gap-2 px-6 py-3 bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] text-white rounded-2xl hover:shadow-lg hover:shadow-[var(--accent)]/25 transition-all duration-300"
        >
          <Plus className="w-5 h-5" />
          Kategori Ekle
        </button>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        {categories.map((category) => (
          <motion.div
            key={category.id}
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            className="bg-[var(--bg-secondary)] rounded-2xl p-6 border border-[var(--border-primary)]/30 shadow-lg"
          >
            <div className="flex items-start justify-between mb-4">
              <div className="flex items-center gap-3">
                <div 
                  className="w-12 h-12 rounded-xl flex items-center justify-center shadow-lg"
                  style={{ backgroundColor: category.color }}
                >
                  <Tag className="w-6 h-6 text-white" />
                </div>
                <div>
                  <h3 className="font-semibold text-[var(--text-primary)]">{category.name}</h3>
                  <div className="flex items-center gap-1 text-sm text-[var(--text-passive)]">
                    <Hash className="w-3 h-3" />
                    <span>{category.slug}</span>
                  </div>
                </div>
              </div>
              <div className={`px-2 py-1 rounded-lg text-xs font-medium ${
                category.isActive 
                  ? 'bg-green-500/20 text-green-400 border border-green-500/30' 
                  : 'bg-red-500/20 text-red-400 border border-red-500/30'
              }`}>
                {category.isActive ? 'Aktif' : 'Pasif'}
              </div>
            </div>

            <p className="text-[var(--text-secondary)] text-sm mb-4 line-clamp-2">
              {category.description}
            </p>

            <div className="flex items-center justify-between text-sm mb-4">
              <div className="text-[var(--text-passive)]">
                <span className="font-medium text-[var(--text-primary)]">{category.seriesCount}</span> seri
              </div>
              <div className="text-[var(--text-passive)]">
                {new Date(category.createdAt).toLocaleDateString('tr-TR')}
              </div>
            </div>

            <div className="flex items-center gap-2 pt-3 border-t border-[var(--border-primary)]/20">
              <button
                onClick={() => toggleCategoryStatus(category.id)}
                className={`flex items-center gap-1 px-3 py-2 rounded-xl text-xs font-medium transition-all duration-200 ${
                  category.isActive
                    ? 'bg-red-500/20 text-red-400 hover:bg-red-500/30'
                    : 'bg-green-500/20 text-green-400 hover:bg-green-500/30'
                }`}
              >
                {category.isActive ? <EyeOff className="w-3 h-3" /> : <Eye className="w-3 h-3" />}
                {category.isActive ? 'Gizle' : 'Göster'}
              </button>
              
              <button
                onClick={() => handleEditCategory(category)}
                className="flex items-center gap-1 px-3 py-2 bg-blue-500/20 text-blue-400 hover:bg-blue-500/30 rounded-xl text-xs font-medium transition-all duration-200"
              >
                <Edit3 className="w-3 h-3" />
                Düzenle
              </button>
              
              <button
                onClick={() => handleDeleteCategory(category.id)}
                className="flex items-center gap-1 px-3 py-2 bg-red-500/20 text-red-400 hover:bg-red-500/30 rounded-xl text-xs font-medium transition-all duration-200"
              >
                <Trash2 className="w-3 h-3" />
                Sil
              </button>
            </div>
          </motion.div>
        ))}
      </div>

      {showAddModal && (
        <div className="fixed inset-0 bg-black/60 backdrop-blur-sm z-50 flex items-center justify-center p-4">
          <motion.div
            initial={{ opacity: 0, scale: 0.9 }}
            animate={{ opacity: 1, scale: 1 }}
            className="bg-[var(--bg-secondary)] rounded-2xl p-6 w-full max-w-md border border-[var(--border-primary)]/30 shadow-2xl"
          >
            <h2 className="text-xl font-bold text-[var(--text-primary)] mb-4">
              {editingCategory ? 'Kategoriyi Düzenle' : 'Yeni Kategori Ekle'}
            </h2>
            
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Kategori Adı
                </label>
                <input
                  type="text"
                  value={newCategory.name}
                  onChange={(e) => handleNameChange(e.target.value)}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                  placeholder="Kategori adını girin"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  URL Slug
                </label>
                <input
                  type="text"
                  value={newCategory.slug}
                  onChange={(e) => setNewCategory({ ...newCategory, slug: e.target.value })}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors"
                  placeholder="kategori-slug"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Kategori Rengi
                </label>
                <div className="grid grid-cols-10 gap-2 mb-2">
                  {colorOptions.map((color) => (
                    <button
                      key={color}
                      onClick={() => setNewCategory({ ...newCategory, color })}
                      className={`w-8 h-8 rounded-lg border-2 transition-all duration-200 ${
                        newCategory.color === color 
                          ? 'border-white shadow-lg scale-110' 
                          : 'border-transparent hover:scale-105'
                      }`}
                      style={{ backgroundColor: color }}
                    />
                  ))}
                </div>
                <input
                  type="color"
                  value={newCategory.color}
                  onChange={(e) => setNewCategory({ ...newCategory, color: e.target.value })}
                  className="w-full h-12 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl cursor-pointer"
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-[var(--text-secondary)] mb-2">
                  Açıklama
                </label>
                <textarea
                  value={newCategory.description}
                  onChange={(e) => setNewCategory({ ...newCategory, description: e.target.value })}
                  className="w-full px-4 py-3 bg-[var(--bg-tertiary)] border border-[var(--border-primary)]/30 rounded-xl text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent)] transition-colors resize-none"
                  rows={3}
                  placeholder="Kategori açıklamasını girin"
                />
              </div>
            </div>

            <div className="flex gap-3 mt-6">
              <button
                onClick={() => {
                  setShowAddModal(false)
                  setEditingCategory(null)
                  setNewCategory({ name: '', slug: '', color: '#3b82f6', description: '' })
                }}
                className="flex-1 px-4 py-3 bg-[var(--bg-tertiary)] text-[var(--text-secondary)] rounded-xl hover:bg-[var(--bg-tertiary)]/80 transition-colors"
              >
                İptal
              </button>
              <button
                onClick={editingCategory ? handleUpdateCategory : handleAddCategory}
                className="flex-1 px-4 py-3 bg-gradient-to-r from-[var(--accent)] to-[var(--accent-hover)] text-white rounded-xl hover:shadow-lg hover:shadow-[var(--accent)]/25 transition-all duration-300"
              >
                {editingCategory ? 'Güncelle' : 'Ekle'}
              </button>
            </div>
          </motion.div>
        </div>
      )}
    </div>
  )
}
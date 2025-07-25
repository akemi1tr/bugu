import Link from 'next/link'

interface WebtoonCardProps {
  id: number
  title: string
  slug: string
  image: string
  chapter: string
  rating: number
  isNew?: boolean
  genre?: string[]
  type?: string
  status?: string
  country?: string
}

export default function WebtoonCard({ 
  id, 
  title, 
  slug,
  image, 
  chapter, 
  rating, 
  isNew, 
  genre = ['Aksiyon', 'Fantezi'], 
  type = 'Manhwa',
  status = 'Devam Ediyor',
  country = 'kr'
}: WebtoonCardProps) {
  
  
  const currentChapterNum = parseInt(chapter.split(' ')[1]) || 1
  

  const getFlag = (countryCode: string) => {
    return `https://flagcdn.com/w40/${countryCode}.png`
  }

  const getStatusColor = (statusText: string) => {
    switch(statusText) {
      case 'Devam Ediyor':
        return 'bg-green-600'
      case 'Tamamlandı':
        return 'bg-blue-600'
      case 'Bırakıldı':
        return 'bg-red-600'
      default:
        return 'bg-orange-600'
    }
  }

  return (
    <div className="bg-[var(--bg-secondary)] rounded-lg overflow-hidden hover:transform hover:scale-[1.02] transition-all duration-300 shadow-lg hover:shadow-2xl flex h-[203.5px] w-full sm:w-[363.35px] border border-white/10">
      <Link href={`/seri/${slug}`} className="relative w-[40%] sm:w-[152.63px] flex-shrink-0">
        <img
          src={image}
          alt={title}
          className="w-full h-full object-cover"
        />

        <div className="absolute top-2 left-2 right-2 flex justify-between items-center">
          <span className={`${getStatusColor(status)} text-white text-[10px] px-1.5 py-0.5 rounded font-bold`}>
            {status}
          </span>
          <div className="bg-white/90 p-1 rounded">
            <img 
              src={getFlag(country)} 
              alt={type}
              className="w-6 h-4 object-cover"
            />
          </div>
        </div>
      </Link>

      <div className="flex-1 sm:w-[210.72px] sm:flex-none p-3 flex flex-col">
        <Link href={`/seri/${slug}`}>
          <h3 className="text-white font-bold text-base mb-1 line-clamp-1 hover:text-gray-300 transition-colors cursor-pointer truncate">
            {title}
          </h3>
        </Link>
        
        <div className="flex-1 flex flex-col justify-end">
          <div className="space-y-0">
            <Link
              href={`/seri/${slug}/bolum/${currentChapterNum}`}
              className="flex items-center justify-between text-sm hover:bg-white/10 px-1 py-2 rounded transition-colors group"
            >
              <span className="text-white hover:text-gray-300 visited:text-[var(--text-passive)] group-visited:text-[var(--text-passive)] truncate">Böl {currentChapterNum}</span>
              <span className="text-gray-500 text-xs hidden sm:inline ml-2 flex-shrink-0">Yeni</span>
            </Link>
            <div className="my-3 relative">
              <div className="absolute inset-0 flex items-center">
                <div className="w-full border-t border-dashed border-gray-600" style={{borderSpacing: '10px'}}></div>
              </div>
            </div>
            <Link
              href={`/seri/${slug}/bolum/${currentChapterNum - 1}`}
              className="flex items-center justify-between text-sm hover:bg-white/10 px-1 py-2 rounded transition-colors group"
            >
              <span className="text-gray-300 hover:text-white visited:text-[var(--text-passive)] group-visited:text-[var(--text-passive)] truncate">Böl {currentChapterNum - 1}</span>
              <span className="text-gray-600 text-xs hidden sm:inline ml-2 flex-shrink-0">28 Ağu 2024</span>
            </Link>
            <div className="my-3 relative">
              <div className="absolute inset-0 flex items-center">
                <div className="w-full border-t border-dashed border-gray-600" style={{borderSpacing: '10px'}}></div>
              </div>
            </div>
            <Link
              href={`/seri/${slug}/bolum/${currentChapterNum - 2}`}
              className="flex items-center justify-between text-sm hover:bg-white/10 px-1 py-2 rounded transition-colors group"
            >
              <span className="text-gray-300 hover:text-white visited:text-[var(--text-passive)] group-visited:text-[var(--text-passive)] truncate">Böl {currentChapterNum - 2}</span>
              <span className="text-gray-600 text-xs hidden sm:inline ml-2 flex-shrink-0">04 Ağu 2025</span>
            </Link>
            <div className="my-3 relative">
              <div className="absolute inset-0 flex items-center">
                <div className="w-full border-t border-dashed border-gray-600" style={{borderSpacing: '10px'}}></div>
              </div>
            </div>
            <Link
              href={`/seri/${slug}/bolum/${currentChapterNum - 3}`}
              className="flex items-center justify-between text-sm hover:bg-white/10 px-1 py-2 rounded transition-colors group"
            >
              <span className="text-gray-300 hover:text-white visited:text-[var(--text-passive)] group-visited:text-[var(--text-passive)] truncate">Böl {currentChapterNum - 3}</span>
              <span className="text-gray-600 text-xs hidden sm:inline ml-2 flex-shrink-0">20 Tem 2024</span>
            </Link>
          </div>
        </div>
      </div>
    </div>
  )
}

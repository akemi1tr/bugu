import { useState, useEffect } from 'react'

interface Series {
  id: number
  title: string
  slug: string
  image: string
  genre: string[]
  type: string
  status: string
  views: number
  isNew?: boolean
}

interface TopWebtoon extends Series {
  rank: number
}

export default function TopList() {
  const [topWebtoons, setTopWebtoons] = useState<TopWebtoon[]>([])
  const [loading, setLoading] = useState(true)

  const getStatusColor = (status: string) => {
    switch(status) {
      case 'Devam Ediyor':
        return 'bg-green-600/80'
      case 'Tamamlandı':
        return 'bg-blue-600/80'
      case 'Bırakıldı':
        return 'bg-red-600/80'
      default:
        return 'bg-green-600/80'
    }
  }

  useEffect(() => {
    const fetchTopSeries = async () => {
      try {
        const response = await fetch('/data/series.json')
        const series: Series[] = await response.json()
        
       
        const sortedByViews = series
          .sort((a, b) => b.views - a.views)
          .slice(0, 6)
          .map((serie, index) => ({
            ...serie,
            rank: index + 1
          }))
        
        setTopWebtoons(sortedByViews)
        setLoading(false)
      } catch (error) {
        console.error('Top seriler yüklenirken hata:', error)
        setLoading(false)
      }
    }

    fetchTopSeries()
  }, [])

  if (loading) {
    return (
      <div className="w-[400px] 2xl:flex flex-col hidden gap-4 h-fit mt-16 ml-4">
        <h2 className="text-2xl font-bold text-white">Trending</h2>
        <div className="animate-pulse">
          <div className="bg-white/10 rounded-xl h-48 mb-4"></div>
          {[...Array(5)].map((_, i) => (
            <div key={i} className="bg-white/10 rounded-xl h-[100px] mb-4"></div>
          ))}
        </div>
      </div>
    )
  }

  return (
    <div className="w-[400px] 2xl:flex flex-col hidden gap-4 h-fit mt-16 ml-4">
      <h2 className="text-2xl font-bold text-white">Trending</h2>
      
      {/* İlk sıradaki büyük kart */}
      {topWebtoons[0] && (
        <div className="group bg-white/10 hover:bg-white/20 rounded-xl transition-all border border-white/5 grid overflow-hidden">
          <a
            href={`/seri/${topWebtoons[0].slug}`}
            className="grid transition-all aspect-[2/1] w-full bg-white/10 bg-no-repeat bg-cover bg-center"
            style={{ backgroundImage: `url("${topWebtoons[0].image}")` }}
            title={topWebtoons[0].title}
          >
            <div className="flex flex-wrap gap-1 m-1">
              {topWebtoons[0].isNew && (
                <span className="bg-zinc-950/50 border border-white/5 backdrop-blur-3xl w-fit h-fit px-1 rounded-md text-xs">
                  Yeni
                </span>
              )}
              {topWebtoons[0].type && (
                <span className="bg-zinc-950/50 border border-white/5 backdrop-blur-3xl w-fit h-fit px-1 rounded-md text-xs">
                  {topWebtoons[0].type}
                </span>
              )}
              {topWebtoons[0].status && (
                <span className={`border border-white/5 ${getStatusColor(topWebtoons[0].status)} backdrop-blur-3xl w-fit h-fit px-1 rounded-md text-xs capitalize`}>
                  {topWebtoons[0].status}
                </span>
              )}
            </div>
          </a>
          <div className="flex gap-3.5 items-center justify-start sm:py-2.5 sm:px-3.5 py-[2vw] px-[2.5vw] w-full">
            <div className="text-3xl font-bold">#1</div>
            <div className="grid h-fit gap-1">
              <a
                href={`/seri/${topWebtoons[0].slug}`}
                className="grid"
                title={topWebtoons[0].title}
              >
                <h3 className="h-fit text-base line-clamp-2 leading-5 break-words">
                  {topWebtoons[0].title}
                </h3>
              </a>
              <div className="text-xs flex flex-wrap gap-1 leading-none">
                <div className="flex">
                  {topWebtoons[0].genre.map((genre, index) => (
                    <a
                      key={genre}
                      href={`/search?genre=${genre}`}
                      className="flex"
                      title={genre}
                    >
                      {genre}
                      {index < topWebtoons[0].genre.length - 1 && <span className="mr-0.5">,</span>}
                      <span className="mr-0.5"></span>
                    </a>
                  ))}
                </div>
              </div>
            </div>
          </div>
        </div>
      )}

      {topWebtoons.slice(1).map((webtoon) => (
        <div
          key={webtoon.id}
          className="group flex gap-3.5 p-3.5 items-center bg-white/10 hover:bg-white/20 rounded-xl transition-all h-[100px] w-[400px] border border-white/5 overflow-hidden"
        >
          <a
            href={`/seri/${webtoon.slug}`}
            className="grid transition-all aspect-[0.75/1] border border-white/10 h-full rounded-lg bg-white/10 bg-no-repeat bg-cover bg-center"
            style={{ backgroundImage: `url("${webtoon.image}")` }}
            title={webtoon.title}
          />
          <div className="text-4xl font-bold">{webtoon.rank}</div>
          <div className="grid h-fit gap-1">
            <a
              href={`/seri/${webtoon.slug}`}
              className="grid"
              title={webtoon.title}
            >
              <h3 className="h-fit text-base line-clamp-2 leading-5 break-words">
                {webtoon.title}
              </h3>
            </a>
            <div className="text-xs flex flex-wrap gap-1 leading-none">
              <div className="flex">
                {webtoon.genre.map((genre, index) => (
                  <a
                    key={genre}
                    href={`/search?genre=${genre}`}
                    className="flex"
                    title={genre}
                  >
                    {genre}
                    {index < webtoon.genre.length - 1 && <span className="mr-0.5">,</span>}
                    <span className="mr-0.5"></span>
                  </a>
                ))}
              </div>
            </div>
            <div className="flex flex-wrap gap-1.5 mt-0.5">
              {webtoon.type && (
                <span className="bg-zinc-950/50 border border-white/5 backdrop-blur-3xl w-fit h-fit px-1 rounded-md text-xs">
                  {webtoon.type}
                </span>
              )}
              {webtoon.status && (
                <span className={`border border-white/5 ${getStatusColor(webtoon.status)} backdrop-blur-3xl w-fit h-fit px-1 rounded-md text-xs capitalize`}>
                  {webtoon.status}
                </span>
              )}
            </div>
          </div>
        </div>
      ))}
    </div>
  )
}

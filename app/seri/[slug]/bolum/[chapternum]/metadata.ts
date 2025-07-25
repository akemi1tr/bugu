import { Metadata } from 'next'

interface Series {
  id: number
  title: string
  slug: string
  alternativeNames: string[]
  image: string
  banner: string
  chapter: string
  totalPages: number
  rating: number
  likes: number
  views: number
  isNew: boolean
  genre: string[]
  type: string
  status: string
  country: string
  releaseDate: string
  lastUpdated: string
  bookmarked: number
  about: string
  author: string
  createdDate: string
}

export async function generateMetadata({ 
  params 
}: { 
  params: { slug: string; chapternum: string } 
}): Promise<Metadata> {
  try {
    const response = await fetch(`${process.env.NEXT_PUBLIC_BASE_URL || 'http://localhost:3000'}/data/series.json`)
    const series: Series[] = await response.json()
    const serie = series.find(s => s.slug === params.slug)

    if (!serie) {
      return {
        title: 'Bölüm Bulunamadı | Wikie',
        description: 'Aradığınız bölüm bulunamadı.',
      }
    }

    const chapterNum = params.chapternum
    const title = `${serie.title} Bölüm ${chapterNum} Oku | Wikie`
    const description = `${serie.title} ${serie.type} Bölüm ${chapterNum} türkçe oku. ${serie.about.substring(0, 100)}... Yazar: ${serie.author}.`
    
    return {
      title,
      description,
      keywords: [
        serie.title,
        `bölüm ${chapterNum}`,
        `chapter ${chapterNum}`,
        serie.type.toLowerCase(),
        'türkçe',
        'oku',
        'okuma',
        serie.author,
        ...serie.genre.map(g => g.toLowerCase()),
        'manga',
        'webtoon',
        'manhwa'
      ],
      authors: [{ name: serie.author }],
      openGraph: {
        title,
        description,
        type: 'article',
        url: `https://wikie.com/seri/${serie.slug}/bolum/${chapterNum}`,
        images: [
          {
            url: serie.image,
            width: 800,
            height: 1200,
            alt: `${serie.title} Bölüm ${chapterNum}`,
          },
        ],
        siteName: 'Wikie',
        locale: 'tr_TR',
        publishedTime: serie.createdDate,
        modifiedTime: serie.lastUpdated,
        authors: [serie.author],
        section: serie.type,
        tags: [...serie.genre, `Bölüm ${chapterNum}`],
      },
      twitter: {
        card: 'summary_large_image',
        title,
        description,
        images: [serie.image],
      },
      alternates: {
        canonical: `/seri/${serie.slug}/bolum/${chapterNum}`,
      },
      other: {
        'article:author': serie.author,
        'article:published_time': serie.createdDate,
        'article:modified_time': serie.lastUpdated,
        'article:section': serie.type,
        'article:tag': [...serie.genre, `Bölüm ${chapterNum}`].join(', '),
      },
    }
  } catch (error) {
    console.error('Bölüm metadata oluşturma hatası:', error)
    return {
      title: 'Bölüm | Wikie',
      description: 'Webtoon ve manga bölümü oku.',
    }
  }
}
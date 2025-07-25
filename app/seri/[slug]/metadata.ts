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
  reactions: {
    like: number
    love: number
    laugh: number
    sad: number
    angry: number
  }
}

export async function generateMetadata({ params }: { params: { slug: string } }): Promise<Metadata> {
  try {
    const response = await fetch(`${process.env.NEXT_PUBLIC_BASE_URL || 'http://localhost:3000'}/data/series.json`)
    const series: Series[] = await response.json()
    const serie = series.find(s => s.slug === params.slug)

    if (!serie) {
      return {
        title: 'Seri Bulunamadı | Wikie',
        description: 'Aradığınız seri bulunamadı.',
      }
    }

    const title = `${serie.title} - ${serie.type} Oku | Wikie`
    const description = `${serie.title} ${serie.type} türkçe oku. ${serie.about.substring(0, 150)}... Yazar: ${serie.author}. ${serie.chapter} mevcut.`
    
    return {
      title,
      description,
      keywords: [
        serie.title,
        ...serie.alternativeNames,
        serie.type.toLowerCase(),
        'türkçe',
        'oku',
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
        url: `https://wikie.com/seri/${serie.slug}`,
        images: [
          {
            url: serie.image,
            width: 800,
            height: 1200,
            alt: `${serie.title} kapağı`,
          },
          {
            url: serie.banner,
            width: 1200,
            height: 630,
            alt: `${serie.title} banner`,
          },
        ],
        siteName: 'Wikie',
        locale: 'tr_TR',
        publishedTime: serie.createdDate,
        modifiedTime: serie.lastUpdated,
        authors: [serie.author],
        tags: serie.genre,
      },
      twitter: {
        card: 'summary_large_image',
        title,
        description,
        images: [serie.image],
      },
      alternates: {
        canonical: `/seri/${serie.slug}`,
      },
      other: {
        'article:author': serie.author,
        'article:published_time': serie.createdDate,
        'article:modified_time': serie.lastUpdated,
        'article:section': serie.type,
        'article:tag': serie.genre.join(', '),
      },
    }
  } catch (error) {
    console.error('Metadata oluşturma hatası:', error)
    return {
      title: 'Seri | Wikie',
      description: 'Webtoon ve manga oku.',
    }
  }
}
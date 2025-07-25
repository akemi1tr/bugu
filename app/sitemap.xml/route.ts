import { NextResponse } from 'next/server'

export async function GET() {
  try {
    // Series verilerini yükle
    const seriesResponse = await fetch(`${process.env.NEXT_PUBLIC_BASE_URL || 'http://localhost:3000'}/data/series.json`)
    const series = await seriesResponse.json()

    const baseUrl = 'https://wikie.com'
    const currentDate = new Date().toISOString()

    // Statik sayfalar
    const staticPages = [
      { url: '', priority: '1.0', changefreq: 'daily' },
      { url: '/series', priority: '0.9', changefreq: 'daily' },
      { url: '/search', priority: '0.8', changefreq: 'weekly' },
      { url: '/contact', priority: '0.6', changefreq: 'monthly' },
      { url: '/premium', priority: '0.7', changefreq: 'weekly' },
      { url: '/privacy', priority: '0.5', changefreq: 'yearly' },
      { url: '/terms', priority: '0.5', changefreq: 'yearly' },
    ]

    // XML sitemap oluştur
    const sitemap = `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${staticPages.map(page => `  <url>
    <loc>${baseUrl}${page.url}</loc>
    <lastmod>${currentDate}</lastmod>
    <changefreq>${page.changefreq}</changefreq>
    <priority>${page.priority}</priority>
  </url>`).join('\n')}
${series.map((serie: any) => {
  const serieUrl = `  <url>
    <loc>${baseUrl}/seri/${serie.slug}</loc>
    <lastmod>${serie.lastUpdated}T00:00:00.000Z</lastmod>
    <changefreq>weekly</changefreq>
    <priority>0.8</priority>
  </url>`

  // Her seri için bölüm URL'leri
  const totalChapters = parseInt(serie.chapter.split(' ')[1])
  const chapterUrls = Array.from({ length: Math.min(totalChapters, 50) }, (_, i) => {
    const chapterNum = i + 1
    return `  <url>
    <loc>${baseUrl}/seri/${serie.slug}/bolum/${chapterNum}</loc>
    <lastmod>${serie.lastUpdated}T00:00:00.000Z</lastmod>
    <changefreq>monthly</changefreq>
    <priority>0.7</priority>
  </url>`
  }).join('\n')

  return serieUrl + '\n' + chapterUrls
}).join('\n')}
</urlset>`

    return new NextResponse(sitemap, {
      headers: {
        'Content-Type': 'application/xml',
        'Cache-Control': 'public, max-age=3600, s-maxage=3600',
      },
    })
  } catch (error) {
    console.error('Sitemap oluşturma hatası:', error)
    return new NextResponse('Sitemap oluşturulamadı', { status: 500 })
  }
}


// ai dan alınmıştır düzenleme istiyo
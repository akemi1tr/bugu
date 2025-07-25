'use client'

import Slider from '@/components/Slider'
import SliderBottom from '@/components/SliderBottom'
import HomeSeriesList from '@/components/HomeSeriesList'
import TopList from '@/components/TopList'
import AdBanner from '@/components/AdBanner'
import Script from 'next/script'

export default function Home() {
  const structuredData = {
    "@context": "https://schema.org",
    "@type": "WebSite",
    "name": "Wikie",
    "description": "En popüler webtoon ve mangaları Türkçe oku. Solo Leveling, One Piece, Tower of God ve daha fazlası.",
    "url": "https://wikie.com",
    "potentialAction": {
      "@type": "SearchAction",
      "target": {
        "@type": "EntryPoint",
        "urlTemplate": "https://wikie.com/search?q={search_term_string}"
      },
      "query-input": "required name=search_term_string"
    },
    "publisher": {
      "@type": "Organization",
      "name": "Wikie",
      "url": "https://wikie.com"
    },
    "inLanguage": "tr-TR",
    "about": {
      "@type": "Thing",
      "name": "Webtoon ve Manga",
      "description": "Türkçe webtoon ve manga okuma platformu"
    }
  }

  return (
    <div>
      <Script
        id="structured-data"
        type="application/ld+json"
        dangerouslySetInnerHTML={{
          __html: JSON.stringify(structuredData),
        }}
      />
      <div>
        <Slider />

        <div className="container mx-auto px-4 mt-6">
          <SliderBottom />
          
          <div className="flex flex-col 2xl:flex-row gap-8 mt-4 justify-start items-start">
            <div className="flex-1 max-w-[1117px]">
              <div className="flex flex-col lg:flex-row gap-2 lg:gap-1 mb-8 justify-start">
                <AdBanner position="home-left" />
                <AdBanner position="home-right" className="hidden lg:flex lg:ml-[5px]" />
              </div>
              
              <HomeSeriesList />
            </div>
            
            <div className="w-full 2xl:w-80">
              <TopList />
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}

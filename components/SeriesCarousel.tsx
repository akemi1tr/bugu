'use client'

import { Swiper, SwiperSlide } from 'swiper/react'
import { Navigation } from 'swiper/modules'
import 'swiper/css'
import 'swiper/css/navigation'
import WebtoonCard from './WebtoonCard'
import Link from 'next/link'
import { ChevronRight } from 'lucide-react'

interface Series {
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

interface SeriesCarouselProps {
  title: string
  series: Series[]
  viewAllLink?: string
}

export default function SeriesCarousel({ title, series, viewAllLink }: SeriesCarouselProps) {
  return (
    <div className="mb-8">
      <div className="flex items-center justify-between mb-4">
        <h2 className="text-2xl font-bold text-white">{title}</h2>
        {viewAllLink && (
          <Link href={viewAllLink} className="text-sm text-gray-400 hover:text-white flex items-center gap-1">
            Tümünü Gör <ChevronRight className="w-4 h-4" />
          </Link>
        )}
      </div>
      <Swiper
        modules={[Navigation]}
        spaceBetween={16}
        slidesPerView={'auto'}
        navigation
        className="!pb-4"
      >
        {series.map((item) => (
          <SwiperSlide key={item.id} className="!w-[180px] md:!w-[220px]">
            <WebtoonCard {...item} />
          </SwiperSlide>
        ))}
      </Swiper>
    </div>
  )
}
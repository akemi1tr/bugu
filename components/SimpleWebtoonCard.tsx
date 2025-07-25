import Link from 'next/link'

interface SimpleWebtoonCardProps {
  id: number
  title: string
  slug: string
  image: string
}

export default function SimpleWebtoonCard({
  slug,
  image,
  title,
}: SimpleWebtoonCardProps) {
  return (
    <Link href={`/seri/${slug}`} className="block group">
      <div className="relative aspect-[2/3] rounded-md overflow-hidden transition-transform duration-300 ease-in-out group-hover:scale-105">
        <img
          src={image}
          alt={title}
          className="w-full h-full object-cover"
        />
        <div className="absolute inset-0 flex items-end bg-gradient-to-t from-black/80 via-black/50 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-300 ease-in-out">
          <h4 className="p-3 text-white font-bold text-base line-clamp-2">
            {title}
          </h4>
        </div>
      </div>
    </Link>
  )
}
import SeriesList from '@/components/SeriesList'

export default function SeriesPage() {
  return (
    <div className="bg-[var(--bg-primary)] min-h-screen">
      <div className="container mx-auto px-4 py-8">
        <SeriesList />
      </div>
    </div>
  )
}
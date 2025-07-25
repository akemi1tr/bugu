interface SliderBottomProps {
  variant?: 'default' | 'series'
}

export default function SliderBottom({ variant = 'default' }: SliderBottomProps) {
  if (variant === 'series') {
    return (
      <div className="container mx-auto px-4">
        <div className="mb-8 flex flex-col lg:flex-row gap-4 max-w-6xl mx-auto">
          <div className="w-full lg:w-1/3 min-h-[76px] bg-[var(--bg-secondary)] border border-[var(--border-primary)]/50 rounded-2xl px-4 sm:px-6 py-4 sm:py-0 flex items-center">
            <div>
              <h3 className="text-lg font-bold text-[var(--text-primary)]">Wikie Paylaş</h3>
              <p className="text-gray-400 text-xs">arkadaşlarınla paylaş</p>
            </div>
          </div>
          <div className="w-full lg:w-1/3 min-h-[76px] bg-gradient-to-r from-[var(--text-secondary)] to-[var(--accent)] rounded-2xl px-4 sm:px-6 py-4 sm:py-0 flex items-center justify-between">
            <div>
              <h3 className="text-lg font-bold text-white drop-shadow-md">Sosyal Medya</h3>
              <p className="text-white drop-shadow-md text-xs">daha fazlasını keşfet</p>
            </div>
            <a href="#" className="bg-[#5865F2] text-white px-4 sm:px-6 py-2 rounded-full text-xs sm:text-sm">Discord</a>
          </div>
          <div className="w-full lg:w-1/3 min-h-[76px] bg-[var(--bg-secondary)] border border-[var(--border-primary)]/50 rounded-2xl px-4 sm:px-6 py-4 sm:py-0 flex items-center justify-between">
            <div className="flex items-center gap-3">
              <img src="/mascot.png" alt="mascot" className="w-12 sm:w-16 h-12 sm:h-16 object-contain" />
              <div>
                <h3 className="text-lg font-bold text-[var(--text-primary)]">Bağış Yap</h3>
                <p className="text-gray-400 text-xs">bizi destekle</p>
              </div>
            </div>
            <a href="#" className="bg-[#00b9fe] text-white px-4 sm:px-6 py-2 rounded-full text-xs sm:text-sm">Ko-fi</a>
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="mb-8 flex flex-col lg:flex-row gap-4 justify-center">
      <div className="w-full lg:w-[512px] min-h-[76px] bg-[var(--bg-secondary)] border border-[var(--border-primary)]/50 rounded-2xl px-4 sm:px-6 py-4 sm:py-0 flex items-center">
        <div>
          <h3 className="text-lg font-bold text-[var(--text-primary)]">Wikie Paylaş</h3>
          <p className="text-gray-400 text-xs">arkadaşlarınla paylaş</p>
        </div>
      </div>
      <div className="w-full lg:w-[512px] min-h-[76px] bg-gradient-to-r from-[var(--text-secondary)] to-[var(--accent)] rounded-2xl px-4 sm:px-6 py-4 sm:py-0 flex items-center justify-between">
        <div>
          <h3 className="text-lg font-bold text-white drop-shadow-md">Sosyal Medya</h3>
          <p className="text-white drop-shadow-md text-xs">daha fazlasını keşfet</p>
        </div>
        <a href="#" className="bg-[#5865F2] text-white px-4 sm:px-6 py-2 rounded-full text-xs sm:text-sm">Discord</a>
      </div>
      <div className="w-full lg:w-[512px] min-h-[76px] bg-[var(--bg-secondary)] border border-[var(--border-primary)]/50 rounded-2xl px-4 sm:px-6 py-4 sm:py-0 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <img src="/mascot.png" alt="mascot" className="w-12 sm:w-16 h-12 sm:h-16 object-contain" />
          <div>
            <h3 className="text-lg font-bold text-[var(--text-primary)]">Bağış Yap</h3>
            <p className="text-gray-400 text-xs">bizi destekle</p>
          </div>
        </div>
        <a href="#" className="bg-[#00b9fe] text-white px-4 sm:px-6 py-2 rounded-full text-xs sm:text-sm">Ko-fi</a>
      </div>
    </div>
  )
}

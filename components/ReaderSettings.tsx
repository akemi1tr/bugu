'use client'

import { useState, useEffect } from 'react'

interface ReaderSettingsProps {
  isOpen: boolean
  onClose: () => void
  onSettingsChange?: (settings: {
    readingMode: string
    zoomLevel: number
    theme: string
  }) => void
}

export default function ReaderSettings({ isOpen, onClose, onSettingsChange }: ReaderSettingsProps) {
  const [readingMode, setReadingMode] = useState('webtoon')
  const [autoScroll, setAutoScroll] = useState(false)
  const [scrollSpeed, setScrollSpeed] = useState(3)
  const [persistAutoScroll, setPersistAutoScroll] = useState(false)
  const [theme, setTheme] = useState('default')
  const [zoomLevel, setZoomLevel] = useState(100)

  useEffect(() => {
    const savedSettings = localStorage.getItem('readerSettings')
    if (savedSettings) {
      const settings = JSON.parse(savedSettings)
      setReadingMode(settings.readingMode || 'webtoon')
      setAutoScroll(settings.autoScroll || false)
      setScrollSpeed(settings.scrollSpeed || 3)
      setPersistAutoScroll(settings.persistAutoScroll || false)
      setTheme(settings.theme || 'default')
      setZoomLevel(settings.zoomLevel || 100)
    }
  }, [])

  const saveSettings = () => {
    const settings = {
      readingMode,
      autoScroll,
      scrollSpeed,
      persistAutoScroll,
      theme,
      zoomLevel
    }
    localStorage.setItem('readerSettings', JSON.stringify(settings))
    
    if (onSettingsChange) {
      onSettingsChange({
        readingMode,
        zoomLevel,
        theme
      })
    }
  }

  useEffect(() => {
    saveSettings()
  }, [readingMode, autoScroll, scrollSpeed, persistAutoScroll, theme, zoomLevel])

  if (!isOpen) return null

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
      <div className="fixed inset-0 bg-black/80 backdrop-blur-md" onClick={onClose}></div>
      
      <div className="relative bg-background border border-border/60 text-foreground p-6 gap-6 shadow-xl w-[95vw] max-h-[90vh] overflow-y-auto backdrop-blur-sm rounded-lg max-w-md md:max-w-lg">
        <div className="flex flex-col space-y-1.5 text-center sm:text-left px-1">
          <h2 className="tracking-tight text-foreground text-xl font-bold flex items-center gap-2">
            <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-settings h-5 w-5 text-primary">
              <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"></path>
              <circle cx="12" cy="12" r="3"></circle>
            </svg>
            Okuyucu Ayarları
          </h2>
        </div>

        <div className="grid gap-6 py-2">
          <div className="space-y-4">
            <div>
              <h3 className="text-lg font-medium text-foreground mb-1">Okuma Modu</h3>
              <p className="text-sm text-muted-foreground">Webtoon kaydırma veya manga-stili sayfa okuma arasından seçim yapın</p>
              {readingMode === 'manga' && (
                <p className="text-sm text-orange-400 mt-1">Manga modu tek bir sayfayı gösterir. Sayfalar arasında gezinmek için ok tuşlarını veya yan boşluklara tıklayın.</p>
              )}
            </div>
            <div className="flex items-center justify-center gap-4 mt-1">
              <button 
                onClick={() => setReadingMode('webtoon')}
                className={`inline-flex items-center justify-center whitespace-nowrap rounded-md text-sm font-medium ring-offset-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 h-11 min-h-[2.75rem] px-4 py-2 flex-1 transition-all duration-200 ${
                  readingMode === 'webtoon' 
                    ? 'bg-background hover:bg-secondary/80 text-foreground border-border/50 ring-2 ring-primary border-none' 
                    : 'border hover:text-accent-foreground bg-secondary hover:bg-secondary/80 text-foreground border-border/50'
                }`}
              >
                <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="mr-2 h-5 w-5">
                  <rect x="3" y="3" width="18" height="18" rx="2"></rect>
                  <path d="M3 9h18"></path>
                  <path d="M3 15h18"></path>
                </svg>
                Webtoon
              </button>
              <button 
                onClick={() => setReadingMode('manga')}
                className={`inline-flex items-center justify-center whitespace-nowrap rounded-md text-sm font-medium ring-offset-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 h-11 min-h-[2.75rem] px-4 py-2 flex-1 transition-all duration-200 ${
                  readingMode === 'manga' 
                    ? 'bg-background hover:bg-secondary/80 text-foreground border-border/50 ring-2 ring-primary border-none' 
                    : 'border hover:text-accent-foreground bg-secondary hover:bg-secondary/80 text-foreground border-border/50'
                }`}
              >
                <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="mr-2 h-5 w-5">
                  <path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1 0-5H20"></path>
                </svg>
                Manga
              </button>
            </div>
          </div>

          <div className="shrink-0 h-[1px] w-full bg-border/40"></div>


          <div className="space-y-4">
            <div>
              <h3 className="text-lg font-medium text-foreground mb-1">Okuma Alanı Teması</h3>
              <p className="text-sm text-muted-foreground">Sadece okuma alanının arka plan rengini değiştirir</p>
            </div>
            <div className="grid grid-cols-3 gap-2 mt-1">
              <button
                onClick={() => setTheme('default')}
                className={`inline-flex items-center justify-center whitespace-nowrap rounded-md text-sm font-medium ring-offset-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 h-11 min-h-[2.75rem] px-3 py-2 transition-all duration-200 ${
                  theme === 'default'
                    ? 'bg-background hover:bg-secondary/80 text-foreground border-border/50 ring-2 ring-primary border-none'
                    : 'border hover:text-accent-foreground bg-secondary hover:bg-secondary/80 text-foreground border-border/50'
                }`}
              >
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="mr-1 h-4 w-4">
                  <circle cx="12" cy="12" r="3"></circle>
                  <path d="M12 1v6m0 6v6"></path>
                  <path d="m15.5 3.5-1.5 1.5"></path>
                  <path d="m10 12-1.5 1.5"></path>
                  <path d="m15.5 20.5-1.5-1.5"></path>
                  <path d="M4 12H0"></path>
                  <path d="M24 12h-4"></path>
                </svg>
                Default
              </button>
              <button
                onClick={() => setTheme('light')}
                className={`inline-flex items-center justify-center whitespace-nowrap rounded-md text-sm font-medium ring-offset-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 h-11 min-h-[2.75rem] px-3 py-2 transition-all duration-200 ${
                  theme === 'light'
                    ? 'bg-background hover:bg-secondary/80 text-foreground border-border/50 ring-2 ring-primary border-none'
                    : 'border hover:text-accent-foreground bg-secondary hover:bg-secondary/80 text-foreground border-border/50'
                }`}
              >
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="mr-1 h-4 w-4">
                  <circle cx="12" cy="12" r="4"></circle>
                  <path d="M12 2v2"></path>
                  <path d="M12 20v2"></path>
                  <path d="m4.93 4.93 1.41 1.41"></path>
                  <path d="m17.66 17.66 1.41 1.41"></path>
                  <path d="M2 12h2"></path>
                  <path d="M20 12h2"></path>
                  <path d="m6.34 17.66-1.41 1.41"></path>
                  <path d="m19.07 4.93-1.41 1.41"></path>
                </svg>
                Aydınlık
              </button>
              <button
                onClick={() => setTheme('dark')}
                className={`inline-flex items-center justify-center whitespace-nowrap rounded-md text-sm font-medium ring-offset-background focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 h-11 min-h-[2.75rem] px-3 py-2 transition-all duration-200 ${
                  theme === 'dark'
                    ? 'bg-background hover:bg-secondary/80 text-foreground border-border/50 ring-2 ring-primary border-none'
                    : 'border hover:text-accent-foreground bg-secondary hover:bg-secondary/80 text-foreground border-border/50'
                }`}
              >
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="mr-1 h-4 w-4">
                  <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"></path>
                </svg>
                Koyu
              </button>
            </div>
          </div>

          <div className="shrink-0 h-[1px] w-full bg-border/40"></div>

          <div className="space-y-4">
            <div>
              <h3 className="text-lg font-medium text-foreground mb-1">Yakınlaştırma</h3>
              <p className="text-sm text-muted-foreground">Sayfa yakınlaştırma seviyesini ayarlayın</p>
            </div>
            <div className="space-y-2">
              <div className="flex items-center justify-between">
                <label className="peer-disabled:cursor-not-allowed peer-disabled:opacity-70 text-sm font-medium" htmlFor="zoom-level">
                  Yakınlaştırma Seviyesi
                </label>
                <span className="text-xs text-muted-foreground">%{zoomLevel}</span>
              </div>
              <div className="relative flex w-full touch-none select-none items-center">
                <div className="relative h-2 w-full grow overflow-hidden rounded-full bg-gray-100 dark:bg-gray-800">
                  <div
                    className="absolute h-full bg-primary transition-all"
                    style={{ width: `${((zoomLevel - 50) / 150) * 100}%` }}
                  ></div>
                </div>
                <input
                  type="range"
                  min="50"
                  max="200"
                  value={zoomLevel}
                  onChange={(e) => setZoomLevel(parseInt(e.target.value))}
                  className="absolute w-full h-2 opacity-0 cursor-pointer"
                  id="zoom-level"
                />
              </div>
              <div className="flex justify-between pt-1 text-xs text-muted-foreground">
                <span>%50</span>
                <span>%200</span>
              </div>
              <div className="flex items-center gap-2 pt-2">
                <button
                  onClick={() => setZoomLevel(Math.max(50, zoomLevel - 10))}
                  className="px-3 py-1 bg-secondary hover:bg-secondary/80 text-foreground rounded text-sm transition-colors"
                >
                  -
                </button>
                <button
                  onClick={() => setZoomLevel(100)}
                  className="px-3 py-1 bg-secondary hover:bg-secondary/80 text-foreground rounded text-sm transition-colors"
                >
                  Sıfırla
                </button>
                <button
                  onClick={() => setZoomLevel(Math.min(200, zoomLevel + 10))}
                  className="px-3 py-1 bg-secondary hover:bg-secondary/80 text-foreground rounded text-sm transition-colors"
                >
                  +
                </button>
              </div>
            </div>
          </div>
        </div>

        <button 
          type="button" 
          onClick={onClose}
          className="absolute right-4 top-4 rounded-sm opacity-70 ring-offset-background transition-opacity hover:opacity-100 focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2 disabled:pointer-events-none"
        >
          <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-x h-4 w-4">
            <path d="M18 6 6 18"></path>
            <path d="m6 6 12 12"></path>
          </svg>
          <span className="sr-only">Close</span>
        </button>
      </div>
    </div>
  )
}
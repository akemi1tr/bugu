'use client'

import { useState, useRef, SyntheticEvent, useEffect } from 'react'
import { Image, Send, GitBranch, User, Eye, EyeOff, X } from 'lucide-react'
import { GiphyFetch } from '@giphy/js-fetch-api'
import { Grid } from '@giphy/react-components'
import type { IGif } from '@giphy/js-types'

const giphyFetch = new GiphyFetch('eVJklBLyoFZhogVAxGcGdEDuNoYic87d')

interface CommentFormProps {
  onSubmit: (content: string, image: string | null, gif: string | null, isSpoiler: boolean) => void;
  placeholder: string;
  isReply?: boolean;
  submitButtonText?: string;
  userAvatar?: string;
}


function useDebounce(value: string, delay: number) {
  const [debouncedValue, setDebouncedValue] = useState(value);
  useEffect(() => {
    const handler = setTimeout(() => {
      setDebouncedValue(value);
    }, delay);
    return () => {
      clearTimeout(handler);
    };
  }, [value, delay]);
  return debouncedValue;
}


export default function CommentForm({ 
  onSubmit, 
  placeholder, 
  isReply = false,
  submitButtonText = 'Gönder',
  userAvatar
}: CommentFormProps) {
  const [content, setContent] = useState('')
  const [selectedImage, setSelectedImage] = useState<string | null>(null)
  const [selectedGif, setSelectedGif] = useState<string | null>(null)
  const [isSpoiler, setIsSpoiler] = useState(false)
  const [showGiphy, setShowGiphy] = useState(false)
  const [searchTerm, setSearchTerm] = useState('')
  const debouncedSearchTerm = useDebounce(searchTerm, 500);

  const fileInputRef = useRef<HTMLInputElement>(null)

  const handleImageSelect = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0]
    if (file) {
      const reader = new FileReader()
      reader.onload = (e) => {
        setSelectedImage(e.target?.result as string)
        setSelectedGif(null) 
      }
      reader.readAsDataURL(file)
    }
  }

  const handleGifSelect = (gif: IGif, e: SyntheticEvent<HTMLElement, Event>) => {
    e.preventDefault();
    setSelectedGif(gif.images.original.url);
    setSelectedImage(null);
    setShowGiphy(false);
  }

  const removeMedia = () => {
    setSelectedImage(null)
    setSelectedGif(null)
    if (fileInputRef.current) {
      fileInputRef.current.value = ''
    }
  }

  const handleSubmit = () => {
    if (content.trim() || selectedGif || selectedImage) {
      onSubmit(content.trim(), selectedImage, selectedGif, isSpoiler)
      setContent('')
      setSelectedImage(null)
      setSelectedGif(null)
      setIsSpoiler(false)
      if (fileInputRef.current) {
        fileInputRef.current.value = ''
      }
    }
  }

  const fetchGifs = (offset: number) => {
    if (debouncedSearchTerm) {
      return giphyFetch.search(debouncedSearchTerm, { offset, limit: 20 });
    }
    return giphyFetch.trending({ offset, limit: 20 });
  };

  return (
    <>
      <div className={`bg-[var(--bg-primary)] rounded-xl p-3 sm:p-5 border border-white/10 shadow-inner ${isReply ? 'mt-3 sm:mt-4' : ''}`}>
        <div className="flex items-start gap-2 sm:gap-4">
          {!isReply && (
              <div className="w-10 h-10 sm:w-12 sm:h-12 rounded-full bg-indigo-500 flex items-center justify-center ring-2 ring-white/10 flex-shrink-0">
                  {userAvatar ? (
                    <img src={userAvatar} alt="Kullanıcı avatarı" className="w-full h-full rounded-full object-cover" />
                  ) : (
                    <User className="w-5 h-5 sm:w-6 sm:h-6 text-white" />
                  )}
              </div>
          )}
          <div className="flex-1 min-w-0">
            <textarea
              value={content}
              onChange={(e) => setContent(e.target.value)}
              placeholder={placeholder}
              className="w-full h-20 sm:h-24 bg-[var(--bg-secondary)] text-white placeholder-gray-400 rounded-lg p-3 sm:p-4 border border-white/10 focus:border-purple-500 focus:outline-none resize-none transition-colors text-sm sm:text-base"
              maxLength={500}
            />
            {(selectedImage || selectedGif) && (
              <div className="relative inline-block mt-2">
                <img
                  src={selectedImage || selectedGif!}
                  alt="Seçilen medya"
                  className="max-w-full sm:max-w-xs max-h-24 sm:max-h-32 md:max-h-48 rounded-lg border border-white/20 object-cover"
                />
                <button
                  onClick={removeMedia}
                  className="absolute -top-1 -right-1 sm:-top-2 sm:-right-2 w-5 h-5 sm:w-6 sm:h-6 bg-red-500 text-white rounded-full flex items-center justify-center text-xs sm:text-sm hover:bg-red-600 transition-colors z-10"
                >
                  ×
                </button>
              </div>
            )}
          </div>
        </div>
        <div className={`flex flex-col sm:flex-row justify-between items-start sm:items-center mt-3 sm:mt-4 gap-3 sm:gap-0 ${isReply ? '' : 'sm:pl-16'}`}>
          <div className="flex flex-wrap items-center gap-2 sm:gap-3 w-full sm:w-auto comment-form-controls">
            <input
              ref={fileInputRef}
              type="file"
              accept="image/jpeg,image/jpg,image/png,image/gif,image/webp"
              onChange={handleImageSelect}
              className="hidden"
            />
            <button
              type="button"
              onClick={(e) => {
                e.preventDefault();
                e.stopPropagation();
                fileInputRef.current?.click();
              }}
              className="flex items-center gap-1 sm:gap-1.5 md:gap-2 text-gray-400 hover:text-white transition-colors px-1.5 sm:px-2 md:px-3 py-1 sm:py-1.5 md:py-2 rounded-md sm:rounded-lg hover:bg-white/5 text-xs sm:text-sm cursor-pointer"
            >
              <Image className="w-3 h-3 sm:w-3.5 sm:h-3.5 md:w-4 md:h-4" />
              <span className="text-xs sm:text-xs md:text-sm">Resim</span>
            </button>
            <button
              type="button"
              onClick={() => setShowGiphy(true)}
              className="flex items-center gap-1 sm:gap-1.5 md:gap-2 text-gray-400 hover:text-white transition-colors px-1.5 sm:px-2 md:px-3 py-1 sm:py-1.5 md:py-2 rounded-md sm:rounded-lg hover:bg-white/5 text-xs sm:text-sm"
            >
              <GitBranch className="w-3 h-3 sm:w-3.5 sm:h-3.5 md:w-4 md:h-4" />
              <span className="text-xs sm:text-xs md:text-sm">GIF</span>
            </button>
            <button
              onClick={() => setIsSpoiler(!isSpoiler)}
              className={`flex items-center gap-1 sm:gap-1.5 md:gap-2 transition-colors px-1.5 sm:px-2 md:px-3 py-1 sm:py-1.5 md:py-2 rounded-md sm:rounded-lg hover:bg-white/5 text-xs sm:text-sm ${isSpoiler ? 'text-purple-400' : 'text-gray-400'}`}
            >
              {isSpoiler ? <EyeOff className="w-3 h-3 sm:w-3.5 sm:h-3.5 md:w-4 md:h-4" /> : <Eye className="w-3 h-3 sm:w-3.5 sm:h-3.5 md:w-4 md:h-4" />}
              <span className="text-xs sm:text-xs md:text-sm">Spoiler</span>
            </button>
          </div>
          <button
            onClick={handleSubmit}
            disabled={!content.trim() && !selectedImage && !selectedGif}
            className="flex items-center gap-2 bg-gradient-to-r from-purple-600 to-pink-600 text-white px-4 sm:px-6 py-2 sm:py-2.5 rounded-lg font-medium hover:from-purple-500 hover:to-pink-500 transition-all duration-300 disabled:opacity-50 disabled:cursor-not-allowed shadow-lg hover:shadow-xl text-sm sm:text-base w-full sm:w-auto justify-center"
          >
            <Send className="w-3.5 h-3.5 sm:w-4 sm:h-4" />
            {submitButtonText}
          </button>
        </div>
      </div>

      {showGiphy && (
        <div className="fixed inset-0 bg-black/60 z-50 flex items-center justify-center p-2 sm:p-4" onClick={() => setShowGiphy(false)}>
          <div className="bg-[var(--bg-primary)] rounded-xl border border-white/10 shadow-lg w-full max-w-xs sm:max-w-sm md:max-w-lg h-[60vh] sm:h-[70vh] flex flex-col modal-fade-in" onClick={e => e.stopPropagation()}>
            <div className="p-2 sm:p-3 md:p-4 border-b border-white/10 flex flex-col gap-2 sm:gap-3">
              <div className="flex justify-between items-center">
                <h3 className="text-sm sm:text-base md:text-lg font-semibold text-white">GIF Seç</h3>
                <button onClick={() => setShowGiphy(false)} className="text-gray-500 hover:text-white transition-colors">
                  <X className="w-4 h-4 sm:w-5 sm:h-5 md:w-6 md:h-6" />
                </button>
              </div>
              <input
                type="text"
                placeholder="GIPHY'de ara..."
                value={searchTerm}
                onChange={(e) => setSearchTerm(e.target.value)}
                className="w-full bg-[var(--bg-secondary)] text-white placeholder-gray-400 rounded-lg p-2 sm:p-2.5 md:p-3 border border-white/10 focus:border-purple-500 focus:outline-none transition-colors text-xs sm:text-sm md:text-base"
              />
            </div>
            <div className="flex-1 overflow-y-auto custom-scrollbar">
              <Grid
                key={debouncedSearchTerm}
                onGifClick={handleGifSelect}
                fetchGifs={fetchGifs}
                width={window.innerWidth < 480 ? 250 : window.innerWidth < 640 ? 300 : 500}
                columns={window.innerWidth < 480 ? 2 : window.innerWidth < 640 ? 2 : 3}
                gutter={window.innerWidth < 480 ? 2 : 4}
              />
            </div>
          </div>
        </div>
      )}
    </>
  )
}
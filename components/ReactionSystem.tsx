'use client'

import { useState } from 'react'
import { ThumbsUp, Heart, Smile, Frown, Angry } from 'lucide-react'

interface Reactions {
  like: number
  love: number
  laugh: number
  sad: number
  angry: number
}

interface ReactionSystemProps {
  reactions: Reactions
  seriesSlug: string
  className?: string
}

export default function ReactionSystem({ reactions, seriesSlug, className = '' }: ReactionSystemProps) {
  const [currentReactions, setCurrentReactions] = useState<Reactions>(reactions)
  const [userReaction, setUserReaction] = useState<string | null>(null)

  const reactionEmojis = [
    { 
      key: 'like', 
      icon: ThumbsUp,
      label: 'Beğendim', 
      bgColor: 'bg-[var(--accent)]' 
    },
    { 
      key: 'love', 
      icon: Heart,
      label: 'Sevdim', 
      bgColor: 'bg-red-500' 
    },
    { 
      key: 'laugh', 
      icon: Smile,
      label: 'Komik', 
      bgColor: 'bg-yellow-500' 
    },
    { 
      key: 'sad', 
      icon: Frown,
      label: 'Üzücü', 
      bgColor: 'bg-gray-500' 
    },
    { 
      key: 'angry', 
      icon: Angry,
      label: 'Kızgın', 
      bgColor: 'bg-orange-500' 
    }
  ]

  const handleReaction = (reactionKey: string) => {
    setCurrentReactions(prev => {
      const newReactions = { ...prev }
      
      
      if (userReaction === reactionKey) {
        newReactions[reactionKey as keyof Reactions] = Math.max(0, newReactions[reactionKey as keyof Reactions] - 1)
        setUserReaction(null)
      } else {
      
        if (userReaction) {
          newReactions[userReaction as keyof Reactions] = Math.max(0, newReactions[userReaction as keyof Reactions] - 1)
        }
      
        newReactions[reactionKey as keyof Reactions] = newReactions[reactionKey as keyof Reactions] + 1
        setUserReaction(reactionKey)
      }
      
      return newReactions
    })
  }

  return (
    <div className={`bg-transparent ${className}`}>
      {/* Reaksiyon Sistemi - Responsive */}
      <div className="container mx-auto px-4">
        <div className="flex items-center justify-center py-6">
          <div className="grid grid-cols-5 gap-4 sm:gap-6 md:gap-8 lg:gap-12 max-w-4xl w-full">
            {reactionEmojis.map((reaction) => (
              <button
                key={reaction.key}
                onClick={() => handleReaction(reaction.key)}
                className={`flex flex-col items-center transition-all duration-300 ${
                  userReaction === reaction.key 
                    ? 'transform scale-110' 
                    : 'hover:transform hover:scale-105'
                }`}
              >
                {/* Icon Daire */}
                <div className={`w-10 h-10 sm:w-12 sm:h-12 md:w-14 md:h-14 rounded-full flex items-center justify-center mb-2 md:mb-3 ${reaction.bgColor} shadow-lg text-white`}>
                  <reaction.icon className="w-4 h-4 sm:w-5 sm:h-5 md:w-6 md:h-6" />
                </div>
                
                {/* Sayı */}
                <div className="text-white font-bold text-lg sm:text-xl md:text-2xl mb-1">
                  {currentReactions[reaction.key as keyof Reactions]}
                </div>
                
                {/* Etiket */}
                <div className="text-gray-400 text-xs sm:text-sm font-medium text-center">
                  {reaction.label}
                </div>
              </button>
            ))}
          </div>
        </div>
      </div>
    </div>
  )
}

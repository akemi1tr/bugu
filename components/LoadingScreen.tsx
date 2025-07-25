'use client'

import { useState, useEffect } from 'react'

interface LoadingScreenProps {
  isLoading?: boolean
}

export default function LoadingScreen({ isLoading = false }: LoadingScreenProps) {
  if (!isLoading) {
    return null
  }

  return (
    <div className="min-h-screen bg-[var(--bg-primary)] flex items-center justify-center">
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-[var(--accent)]"></div>
      </div>
    </div>
  )
}

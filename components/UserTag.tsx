'use client'

import React from 'react';

interface UserTagProps {
  icon: string;
  text: string;
  color: string;
  className?: string;
  expandOnHover?: boolean;
}

export default function UserTag({ icon, text, color, className = '', expandOnHover = false }: UserTagProps) {
  if (expandOnHover) {
    return (
      <div
        className={`group relative flex items-center h-12 w-12 hover:w-44 rounded-full shadow-lg cursor-pointer transition-all duration-300 ease-in-out overflow-hidden ${className}`}
        style={{
          backgroundColor: color.slice(0, 7),
          borderColor: color.slice(0, 7),
          borderWidth: '2px',
          '--tag-color': color
        } as React.CSSProperties}
      >
        <div className="absolute inset-0 bg-gradient-to-r from-transparent via-black/20 to-black/50 opacity-0 group-hover:opacity-100 transition-opacity duration-300"></div>
        <div className="absolute left-0 top-0 h-full w-12 flex items-center justify-center">
          <img src={icon} alt={text} className="w-9 h-9 z-10" />
        </div>
        <span className="absolute left-14 text-white font-semibold text-sm opacity-0 group-hover:opacity-100 transition-opacity duration-300 whitespace-nowrap z-10">
          {text}
        </span>
      </div>
    );
  }

  return (
    <div
      className={`inline-flex items-center gap-2 h-8 px-2.5 rounded-full transition-all duration-300 group shadow-lg border border-white/20 ${className}`}
      style={{
        backgroundColor: color,
        '--tag-glow-color': color,
      } as React.CSSProperties}
    >
      <div className="relative">
        <img src={icon} alt={text} className="w-8 h-8 z-10 transition-transform duration-300 group-hover:scale-110 drop-shadow-md" />
        <div
          className="absolute -inset-1 bg-white/20 rounded-full blur-sm opacity-0 group-hover:opacity-100 transition-opacity duration-300"
        ></div>
      </div>
      <span
        className="font-bold text-sm text-white drop-shadow-lg tracking-wide"
        style={{
          textShadow: '0 1px 2px rgba(0,0,0,0.8), 0 2px 4px rgba(0,0,0,0.3)'
        }}
      >
        {text}
      </span>
    </div>
  )
}
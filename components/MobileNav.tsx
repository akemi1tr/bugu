'use client'

import Link from 'next/link'
import { usePathname } from 'next/navigation'

export default function MobileNav() {
  const pathname = usePathname()
  
  const navItems = [
    {
      href: '/',
      icon: (
        <svg className="w-6 h-6" fill="currentColor" viewBox="0 0 20 20">
          <path d="M10.707 2.293a1 1 0 00-1.414 0l-7 7a1 1 0 001.414 1.414L4 10.414V17a1 1 0 001 1h2a1 1 0 001-1v-2a1 1 0 011-1h2a1 1 0 011 1v2a1 1 0 001 1h2a1 1 0 001-1v-6.586l.293.293a1 1 0 001.414-1.414l-7-7z" />
        </svg>
      ),
      label: 'Ana Sayfa'
    },
    {
      href: '/series',
      icon: (
        <svg className="w-6 h-6" fill="currentColor" viewBox="0 0 20 20">
          <path d="M7 3a1 1 0 000 2h6a1 1 0 100-2H7zM4 7a1 1 0 011-1h10a1 1 0 110 2H5a1 1 0 01-1-1zM2 11a2 2 0 012-2h12a2 2 0 012 2v4a2 2 0 01-2 2H4a2 2 0 01-2-2v-4z" />
        </svg>
      ),
      label: 'Seriler'
    },
    {
      href: '/search',
      icon: (
        <svg className="w-6 h-6" fill="currentColor" viewBox="0 0 20 20">
          <path d="M9 9a2 2 0 114 0 2 2 0 01-4 0z" />
          <path fillRule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm1-13a4 4 0 00-3.446 6.032l-2.261 2.26a1 1 0 101.414 1.415l2.261-2.261A4 4 0 1011 5z" clipRule="evenodd" />
        </svg>
      ),
      label: 'Keşfet'
    }
  ]

  return (
    <nav className="fixed bottom-0 left-0 right-0 bg-[var(--bg-primary)]/98 backdrop-blur-2xl border-t border-[var(--border-primary)]/30 hidden max-[968px]:block z-50">
      {/* Glassmorphism overlay */}
      <div className="absolute inset-0 bg-gradient-to-t from-[var(--bg-secondary)]/20 to-transparent pointer-events-none"></div>
      
      <div className="safe-area-inset-bottom relative">
        <div className="flex justify-around items-center h-20 px-2">
          {navItems.map((item) => {
            const isActive = pathname === item.href
            return (
              <Link
                key={item.href}
                href={item.href}
                className={`relative flex flex-col items-center justify-center flex-1 h-full transition-all duration-300 ease-out group ${
                  isActive 
                    ? 'text-[var(--text-primary)]' 
                    : 'text-[var(--text-primary)]/60 hover:text-[var(--text-primary)]/90 active:scale-95'
                }`}
              >
                {/* Active top indicator */}
                {isActive && (
                  <div className="absolute top-0 left-1/2 -translate-x-1/2 w-12 h-1 bg-gradient-to-r from-[var(--text-primary)] to-[var(--text-secondary)] rounded-b-full shadow-lg" />
                )}
                
                {/* Icon container with advanced styling */}
                <div className={`relative p-3 rounded-2xl transition-all duration-300 transform ${
                  isActive 
                    ? 'bg-gradient-to-br from-[var(--text-primary)]/20 to-[var(--text-secondary)]/10 scale-110 shadow-lg' 
                    : 'hover:bg-[var(--text-primary)]/10 group-active:scale-95'
                }`}>
                  <div className={`transition-all duration-200 ${
                    isActive ? 'scale-110' : 'group-hover:scale-105'
                  }`}>
                    {item.icon}
                  </div>
                  
                  {/* Glow effect for active state */}
                  {isActive && (
                    <>
                      <div className="absolute inset-0 bg-gradient-to-br from-[var(--text-primary)]/10 to-[var(--text-secondary)]/5 rounded-2xl blur-sm" />
                      <div className="absolute inset-0 bg-gradient-to-br from-[var(--text-primary)]/5 to-transparent rounded-2xl" />
                    </>
                  )}
                </div>
                
                {/* Label with enhanced typography */}
                <span className={`text-xs mt-2 font-medium transition-all duration-300 ${
                  isActive 
                    ? 'scale-105 font-semibold text-[var(--text-primary)]' 
                    : 'group-hover:scale-105 group-hover:font-medium'
                }`}>
                  {item.label}
                </span>
                
                {/* Ripple effect container */}
                <div className="absolute inset-0 rounded-2xl overflow-hidden">
                  <div className={`absolute inset-0 bg-gradient-to-br from-[var(--text-primary)]/10 to-[var(--text-secondary)]/5 transform scale-0 group-active:scale-100 transition-transform duration-200 ease-out rounded-2xl`} />
                </div>

                {/* Pulse animation for active state */}
                {isActive && (
                  <div className="absolute inset-0 rounded-2xl animate-pulse bg-gradient-to-br from-[var(--text-primary)]/5 to-transparent opacity-50" />
                )}
              </Link>
            )
          })}
        </div>
      </div>
    </nav>
  )
}

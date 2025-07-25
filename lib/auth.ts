export interface User {
  id: number
  username: string
  email: string
  role: 'admin' | 'user'
  avatar?: string
}

export interface AuthToken {
  token: string
  user: User
  expiresAt: number
}

const JWT_SECRET = 'wikie-secret-key-2024'
const TOKEN_EXPIRY = 24 * 60 * 60 * 1000

const users: User[] = [
  {
    id: 1,
    username: 'admin',
    email: 'admin@wikie.com',
    role: 'admin',
    avatar: 'https://i.pinimg.com/736x/58/e9/8f/58e98fb8877a960fb12378d1114b82bf.jpg'
  },
  {
    id: 2,
    username: 'kullanici',
    email: 'kullanici@wikie.com',
    role: 'user',
    avatar: 'https://i.pinimg.com/736x/30/97/c2/3097c2968d790b2422b94995d897104f.jpg'
  }
]

function encodeBase64(data: string): string {
  if (typeof window !== 'undefined') {
    return btoa(data)
  }
  return Buffer.from(data).toString('base64')
}

function decodeBase64(data: string): string {
  if (typeof window !== 'undefined') {
    return atob(data)
  }
  return Buffer.from(data, 'base64').toString()
}

function createJWT(user: User): string {
  const header = {
    alg: 'HS256',
    typ: 'JWT'
  }

  const payload = {
    id: user.id,
    username: user.username,
    email: user.email,
    role: user.role,
    iat: Date.now(),
    exp: Date.now() + TOKEN_EXPIRY
  }

  const encodedHeader = encodeBase64(JSON.stringify(header))
  const encodedPayload = encodeBase64(JSON.stringify(payload))
  
  return `${encodedHeader}.${encodedPayload}.signature`
}

function verifyJWT(token: string): User | null {
  try {
    const parts = token.split('.')
    if (parts.length !== 3) return null

    const payload = JSON.parse(decodeBase64(parts[1]))
    
    if (payload.exp < Date.now()) {
      return null
    }

    return {
      id: payload.id,
      username: payload.username,
      email: payload.email,
      role: payload.role
    }
  } catch {
    return null
  }
}

export function login(username: string, password: string): AuthToken | null {
  const user = users.find(u => u.username === username)
  if (!user || password !== 'admin123') {
    return null
  }

  const token = createJWT(user)
  return {
    token,
    user,
    expiresAt: Date.now() + TOKEN_EXPIRY
  }
}

export function validateToken(token: string): User | null {
  return verifyJWT(token)
}

export function getStoredAuth(): AuthToken | null {
  if (typeof window === 'undefined') return null

  try {
    const stored = localStorage.getItem('wikie_auth')
    if (!stored) return null

    const auth: AuthToken = JSON.parse(stored)
    
    if (auth.expiresAt < Date.now()) {
      localStorage.removeItem('wikie_auth')
      return null
    }

    const user = validateToken(auth.token)
    if (!user) {
      localStorage.removeItem('wikie_auth')
      return null
    }

    return auth
  } catch {
    localStorage.removeItem('wikie_auth')
    return null
  }
}

export function storeAuth(auth: AuthToken): void {
  if (typeof window === 'undefined') return
  localStorage.setItem('wikie_auth', JSON.stringify(auth))
}

export function logout(): void {
  if (typeof window === 'undefined') return
  localStorage.removeItem('wikie_auth')
}

export function isAdmin(user: User | null): boolean {
  return user?.role === 'admin'
}

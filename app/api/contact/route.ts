import { NextResponse, NextRequest } from 'next/server';
import { verify } from 'hcaptcha';

export async function POST(request: NextRequest) {
  const { token } = await request.json();

  if (!token) {
    return NextResponse.json({ error: 'Captcha token gereklidir.' }, { status: 400 });
  }

  try {
    const secret = process.env.HCAPTCHA_SECRET_KEY;
    if (!secret) {
      throw new Error('HCAPTCHA_SECRET_KEY ortam değişkeni ayarlanmamış.');
    }
    
    const ip = request.headers.get('x-forwarded-for');
    const data = await verify(secret, token, ip ?? undefined);

    if (!data.success) {
      console.error('hCaptcha verification failed:', data['error-codes']);
      return NextResponse.json({ error: 'Captcha doğrulaması başarısız.' }, { status: 400 });
    }

    return NextResponse.json({ success: true, message: 'Doğrulama başarılı.' });

  } catch (error) {
    console.error('Captcha doğrulama hatası:', error);
    const errorMessage = error instanceof Error ? error.message : 'Bilinmeyen bir hata oluştu.';
    return NextResponse.json({ error: `Doğrulama başarısız oldu. Hata: ${errorMessage}` }, { status: 500 });
  }
}
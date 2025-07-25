'use client'

import { useState, useEffect, useRef } from 'react';
import { FileText, User, Copyright, MessageSquare, Ban, AlertTriangle, Settings, Power, Gavel, Mail } from 'lucide-react';

const sections = [
  {
    id: 'kullanim-kosullari',
    title: 'Kullanım Koşulları',
    icon: <FileText className="w-7 h-7" />,
    content: `Wikie web sitesine erişerek veya siteyi kullanarak, bu kullanım şartlarını ve yürürlükteki tüm yasalara ve düzenlemelere uymayı kabul etmiş olursunuz. Bu şartları kabul etmiyorsanız, siteyi kullanmaktan kaçınmalısınız.
      <p class="mt-4">Bu kullanım şartları, Wikie ile kullanıcılar arasındaki ilişkiyi düzenleyen yasal bir sözleşmedir. Siteyi kullanmaya devam etmeniz, bu şartları kabul ettiğiniz anlamına gelir.</p>`
  },
  {
    id: 'hesap-olusturma',
    title: 'Hesap Oluşturma ve Güvenlik',
    icon: <User className="w-7 h-7" />,
    content: `Sitemizin bazı bölümlerine erişmek için bir hesap oluşturmanız gerekebilir. Hesap oluşturduğunuzda:
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li>Doğru, güncel ve eksiksiz bilgiler sağlamayı kabul edersiniz.</li>
        <li>Şifrenizi gizli tutmak ve hesabınızın güvenliğini sağlamak sizin sorumluluğunuzdadır.</li>
        <li>Hesabınız altında gerçekleşen tüm etkinliklerden siz sorumlusunuz.</li>
        <li>Hesabınızla ilgili herhangi bir güvenlik ihlali veya yetkisiz kullanım durumunda bizi derhal bilgilendirmelisiniz.</li>
      </ul>
      <p class="mt-4">13 yaşın altındaki kişilerin sitemizde hesap oluşturmasına izin verilmez. 18 yaşın altındaki kullanıcılar, ebeveyn veya yasal vasi gözetiminde siteyi kullanabilirler.</p>`
  },
  {
    id: 'telif-haklari',
    title: 'İçerik ve Telif Hakları',
    icon: <Copyright className="w-7 h-7" />,
    content: `Sitede sunulan tüm içerikler (metin, grafikler, logolar, simgeler, resimler, ses klipleri, dijital indirmeler, veri derlemeleri ve yazılımlar dahil) Wikie'nin veya içerik sağlayıcılarının mülkiyetindedir ve telif hakkı yasaları tarafından korunmaktadır.
      <p class="mt-4">Sitedeki içerikleri şu şekilde kullanabilirsiniz:</p>
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li>Kişisel, ticari olmayan kullanım için görüntüleyebilir ve okuyabilirsiniz.</li>
        <li>İçerikleri kopyalayamaz, çoğaltamaz, dağıtamaz, yayınlayamaz, değiştiremez veya başka şekillerde kullanamaz veya istismar edemezsiniz.</li>
        <li>İçerikleri, önceden yazılı izin almadan ticari amaçlarla kullanamazsınız.</li>
      </ul>
      <p class="mt-4">Telif hakkı ihlali iddialarını ciddiye alıyoruz. Telif hakkı ihlali bildirimi için lütfen DMCA Bildirimi sayfamızı ziyaret edin.</p>`
  },
  {
    id: 'kullanici-icerigi',
    title: 'Kullanıcı İçeriği',
    icon: <MessageSquare className="w-7 h-7" />,
    content: `Sitemize yorum, inceleme, forum gönderileri veya diğer içerikleri ("Kullanıcı İçeriği") gönderdiğinizde:
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li>Bu içeriğin sahibi olmaya devam edersiniz, ancak Wikie'ye bu içeriği kullanma, değiştirme, çoğaltma, dağıtma ve görüntüleme hakkı verirsiniz.</li>
        <li>Gönderdiğiniz içeriğin yasalara uygun olduğunu ve başkalarının haklarını ihlal etmediğini garanti edersiniz.</li>
        <li>Gönderdiğiniz içerikten tamamen siz sorumlusunuz ve bu içerikten kaynaklanabilecek herhangi bir sorumluluk veya zarardan Wikie'yi muaf tutarsınız.</li>
      </ul>
      <p class="mt-4">Wikie, uygunsuz, saldırgan veya yasalara aykırı olduğunu düşündüğü herhangi bir Kullanıcı İçeriğini kaldırma hakkını saklı tutar.</p>`
  },
  {
    id: 'yasaklanan-davranislar',
    title: 'Yasaklanan Davranışlar',
    icon: <Ban className="w-7 h-7" />,
    content: `Sitemizi kullanırken aşağıdaki davranışlardan kaçınmalısınız:
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li>Yasalara aykırı, zararlı, tehdit edici, taciz edici, karalayıcı, müstehcen, küfürlü, nefret dolu veya başka şekilde sakıncalı içerik göndermek.</li>
        <li>Başkalarının kişisel bilgilerini izinsiz paylaşmak.</li>
        <li>Başka bir kişi veya kuruluş gibi davranmak veya kimliğinizi yanlış tanıtmak.</li>
        <li>Virüs, kötü amaçlı yazılım veya diğer zararlı kodları yaymak.</li>
        <li>Siteye veya sunucularımıza zarar verebilecek eylemler gerçekleştirmek.</li>
        <li>Siteyi otomatik araçlarla taramak, veri madenciliği yapmak veya içerik toplamak.</li>
        <li>Sitenin normal işleyişini engellemek veya aşırı yük bindirmek.</li>
        <li>Siteyi ticari amaçlarla izinsiz kullanmak.</li>
      </ul>
      <p class="mt-4">Bu yasaklanan davranışları gerçekleştirmeniz durumunda, hesabınızı askıya alma veya sonlandırma ve gerektiğinde yasal işlem başlatma hakkımızı saklı tutarız.</p>`
  },
  {
    id: 'sorumluluk-reddi',
    title: 'Sorumluluk Reddi',
    icon: <AlertTriangle className="w-7 h-7" />,
    content: `Sitemiz "olduğu gibi" ve "mevcut olduğu şekliyle" sunulmaktadır. Wikie, sitenin kesintisiz, hatasız veya güvenli olacağını garanti etmez.
      <p class="mt-4">Yasaların izin verdiği azami ölçüde, Wikie ve ortakları, aşağıdakilerle ilgili olarak açık veya zımni hiçbir garanti vermez:</p>
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li>Sitenin kullanımından kaynaklanan sonuçlar</li>
        <li>Sitenin doğruluğu, güvenilirliği veya içeriği</li>
        <li>Sitenin kesintisiz, zamanında, güvenli veya hatasız olacağı</li>
      </ul>
      <p class="mt-4">Hiçbir durumda Wikie, siteyi kullanmanızdan veya kullanamamanızdan kaynaklanan doğrudan, dolaylı, özel, arızi veya sonuç olarak ortaya çıkan zararlardan sorumlu olmayacaktır.</p>`
  },
  {
    id: 'hizmet-degisiklikleri',
    title: 'Hizmet Değişiklikleri',
    icon: <Settings className="w-7 h-7" />,
    content: `Wikie, herhangi bir zamanda ve herhangi bir nedenle:
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li>Bu kullanım şartlarını değiştirme</li>
        <li>Siteyi veya herhangi bir özelliğini değiştirme, askıya alma veya sonlandırma</li>
        <li>Yeni kısıtlamalar veya sınırlamalar getirme</li>
        <li>Ücretli hizmetler için ücretleri değiştirme</li>
      </ul>
      hakkını saklı tutar. Önemli değişiklikler hakkında sizi bilgilendirmek için makul çaba göstereceğiz, ancak düzenli olarak bu sayfayı kontrol etmenizi öneririz.`
  },
  {
    id: 'hesap-sonlandirma',
    title: 'Hesap Sonlandırma',
    icon: <Power className="w-7 h-7" />,
    content: `Hesabınızı istediğiniz zaman sonlandırabilirsiniz. Ayrıca, Wikie aşağıdaki durumlarda hesabınızı askıya alma veya sonlandırma hakkını saklı tutar:
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li>Bu kullanım şartlarını ihlal etmeniz</li>
        <li>Yasalara aykırı davranışlar sergilemeniz</li>
        <li>Uzun süre hesap etkinliği olmaması</li>
        <li>Teknik veya güvenlik sorunları</li>
      </ul>
      <p class="mt-4">Hesabınız sonlandırıldığında, hesabınızla ilişkili tüm içeriklere erişiminiz sona erebilir ve bu içerikler kaldırılabilir.</p>`
  },
  {
    id: 'gecerli-yasa',
    title: 'Geçerli Yasa ve Yargı Yetkisi',
    icon: <Gavel className="w-7 h-7" />,
    content: `Bu kullanım şartları, Türkiye Cumhuriyeti yasalarına tabidir ve bu yasalara göre yorumlanacaktır. Bu şartlarla ilgili herhangi bir anlaşmazlık durumunda, Türkiye Cumhuriyeti mahkemeleri münhasır yargı yetkisine sahip olacaktır.`
  },
  {
    id: 'iletisim',
    title: 'İletişim',
    icon: <Mail className="w-7 h-7" />,
    content: `Bu kullanım şartları hakkında sorularınız veya endişeleriniz varsa, lütfen bizimle aşağıdaki yollardan iletişime geçin:
      <ul class="list-none space-y-2 mt-4 pl-4">
        <li><strong>E-posta:</strong> <a href="mailto:info@wikie.com" class="text-[var(--accent)] hover:underline">info@wikie.com</a></li>
        <li><strong>İletişim Formu:</strong> İletişim Sayfası</li>
      </ul>`
  }
];

export default function TermsOfServicePage() {
  const [activeSection, setActiveSection] = useState('kullanim-kosullari');
  const sectionRefs = useRef<Record<string, HTMLElement | null>>({});

  useEffect(() => {
    const observer = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            setActiveSection(entry.target.id);
          }
        });
      },
      { rootMargin: "-40% 0px -60% 0px" }
    );

    const handleScroll = () => {
     
      if (window.innerHeight + Math.round(window.scrollY) >= document.body.offsetHeight) {
        setActiveSection('iletisim');
      }
    };

    window.addEventListener('scroll', handleScroll, { passive: true });

    Object.values(sectionRefs.current).forEach((ref) => {
      if (ref) observer.observe(ref);
    });

    return () => {
      window.removeEventListener('scroll', handleScroll);
      Object.values(sectionRefs.current).forEach((ref) => {
        if (ref) observer.unobserve(ref);
      });
    };
  }, []);

  const handleScrollToSection = (e: React.MouseEvent<HTMLAnchorElement>, id: string) => {
    e.preventDefault();
    const element = sectionRefs.current[id];
    if (element) {
      element.scrollIntoView({
        behavior: 'smooth',
        block: 'start',
      });
    }
  };

  return (
    <div className="min-h-screen bg-[var(--bg-primary)] text-[var(--text-primary)]">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-12 md:py-20">
        <div className="text-center mb-16">
          <h1 className="text-4xl md:text-5xl font-bold mb-4 bg-gradient-to-r from-[var(--text-primary)] to-[var(--text-secondary)] bg-clip-text text-transparent">
            Kullanım Şartları
          </h1>
          <p className="text-[var(--text-passive)]">Son Güncelleme: 29.06.2025</p>
        </div>

        <div className="flex flex-col md:flex-row gap-8 lg:gap-16">
          {/* Sticky Table of Contents */}
          <aside className="w-full md:w-1/3 lg:w-1/4 md:sticky top-24 self-start">
            <nav>
              <ul className="space-y-2">
                {sections.map((section) => (
                  <li key={section.id}>
                    <a
                      href={`#${section.id}`}
                      onClick={(e) => handleScrollToSection(e, section.id)}
                      className={`flex items-center gap-3 p-3 rounded-lg text-left transition-all duration-200 border-l-4
                        ${activeSection === section.id
                          ? 'bg-[var(--accent)]/10 border-[var(--accent)] text-[var(--text-primary)]'
                          : 'border-transparent text-[var(--text-passive)] hover:bg-[var(--bg-secondary)] hover:text-[var(--text-primary)]'
                        }`
                      }
                    >
                      {section.icon}
                      <span className="font-semibold text-sm">{section.title}</span>
                    </a>
                  </li>
                ))}
              </ul>
            </nav>
          </aside>

          {/* Main Content */}
          <main className="w-full md:w-2/3 lg:w-3/4">
            <div className="space-y-16">
              {sections.map((section) => (
                <section
                  key={section.id}
                  id={section.id}
                  ref={(el) => { sectionRefs.current[section.id] = el; }}
                  className="scroll-mt-24"
                >
                  <div className="flex items-center gap-4 mb-6">
                     <div className="p-3 bg-[var(--accent)]/10 rounded-lg text-[var(--accent)]">
                        {section.icon}
                     </div>
                     <h2 className="text-3xl font-bold text-[var(--text-primary)]">{section.title}</h2>
                  </div>
                  <div 
                    className="prose prose-lg prose-invert max-w-none text-[var(--text-muted)] leading-relaxed"
                    dangerouslySetInnerHTML={{ __html: section.content }}
                  />
                </section>
              ))}
            </div>
          </main>
        </div>
      </div>
      <style jsx global>{`
        .prose strong {
          color: var(--text-tertiary);
        }
        .prose a {
          color: var(--accent);
        }
        .prose a:hover {
          text-decoration: underline;
        }
        .prose ul {
          text-align: left;
        }
      `}</style>
    </div>
  );
}
'use client'

import { useState, useEffect, useRef } from 'react';
import { Database, Cookie, Share2, Lock, UserCheck, Users, FileText, Mail } from 'lucide-react';

const sections = [
  {
    id: 'toplanan-bilgiler',
    title: 'Toplanan Bilgiler',
    icon: <Database className="w-6 h-6" />,
    content: `Sitemizi kullanırken, sizden belirli kişisel bilgileri sağlamanızı isteyebiliriz. Topladığımız bilgiler şunları içerebilir:
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li><strong>Hesap Bilgileri:</strong> Sitemize kayıt olduğunuzda, adınız, e-posta adresiniz, kullanıcı adınız ve şifreniz gibi bilgileri toplarız.</li>
        <li><strong>Profil Bilgileri:</strong> Profil sayfanızda paylaşmayı tercih ettiğiniz profil resmi, biyografi ve diğer kişisel bilgiler.</li>
        <li><strong>Kullanım Verileri:</strong> Sitemizi nasıl kullandığınıza dair bilgiler, ziyaret ettiğiniz sayfalar, tıkladığınız bağlantılar, görüntülediğiniz içerikler ve site ile etkileşimleriniz.</li>
        <li><strong>Cihaz Bilgileri:</strong> IP adresi, tarayıcı türü, işletim sistemi, cihaz türü ve diğer teknik bilgiler.</li>
      </ul>`
  },
  {
    id: 'bilgilerin-kullanimi',
    title: 'Bilgilerin Kullanımı',
    icon: <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="w-6 h-6"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/></svg>,
    content: `Topladığımız bilgileri aşağıdaki amaçlar için kullanırız:
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li>Hesabınızı oluşturmak ve yönetmek</li>
        <li>Size hizmetlerimizi sunmak ve geliştirmek</li>
        <li>Tercihlerinizi hatırlamak ve kişiselleştirilmiş bir deneyim sunmak</li>
        <li>Sitemizin kullanımını analiz etmek ve iyileştirmek</li>
        <li>Güvenlik ve doğrulama amacıyla</li>
        <li>Sizinle iletişim kurmak ve destek sağlamak</li>
        <li>Yasal yükümlülüklerimizi yerine getirmek</li>
      </ul>`
  },
  {
    id: 'cerezler',
    title: 'Çerezler ve Takip Teknolojileri',
    icon: <Cookie className="w-6 h-6" />,
    content: `Sitemiz, deneyiminizi geliştirmek ve analiz amacıyla çerezler ve benzer takip teknolojileri kullanmaktadır. Çerezler, tarayıcınız tarafından cihazınıza yerleştirilen küçük metin dosyalarıdır.
      <p class="mt-2">Kullandığımız çerez türleri şunlardır:</p>
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li><strong>Zorunlu Çerezler:</strong> Sitemizin düzgün çalışması için gerekli olan çerezler.</li>
        <li><strong>Tercih Çerezleri:</strong> Dil tercihi gibi ayarlarınızı hatırlamamızı sağlayan çerezler.</li>
        <li><strong>Analitik Çerezler:</strong> Sitemizin nasıl kullanıldığını anlamamıza yardımcı olan çerezler.</li>
        <li><strong>Pazarlama Çerezleri:</strong> İlgi alanlarınıza göre reklamlar göstermek için kullanılan çerezler.</li>
      </ul>
      <p class="mt-4">Çoğu web tarayıcısı, çerezleri kabul etmeyi veya reddetmeyi seçmenize olanak tanır. Tarayıcı ayarlarınızı değiştirerek çerezleri devre dışı bırakabilirsiniz, ancak bu, sitemizin bazı özelliklerinin düzgün çalışmamasına neden olabilir.</p>`
  },
  {
    id: 'bilgilerin-paylasimi',
    title: 'Bilgilerin Paylaşımı',
    icon: <Share2 className="w-6 h-6" />,
    content: `Kişisel bilgilerinizi aşağıdaki durumlarda üçüncü taraflarla paylaşabiliriz:
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li><strong>Hizmet Sağlayıcılar:</strong> Hizmetlerimizi sunmamıza yardımcı olan üçüncü taraf hizmet sağlayıcılarla (örneğin, hosting sağlayıcıları, ödeme işlemcileri).</li>
        <li><strong>Yasal Gereklilikler:</strong> Yasal bir yükümlülüğe uymak, yasal haklarımızı korumak veya yasal bir sürece yanıt vermek için gerekli olduğunda.</li>
        <li><strong>İş Ortakları:</strong> Size daha iyi hizmet sunmak için iş birliği yaptığımız güvenilir ortaklarla.</li>
        <li><strong>Kullanıcı İzni:</strong> Açık izniniz olduğunda.</li>
      </ul>
      <p class="mt-4">Kişisel bilgilerinizi, bu gizlilik politikasında belirtilen amaçlar dışında üçüncü taraflara satmayız, kiralamayız veya paylaşmayız.</p>`
  },
  {
    id: 'veri-guvenligi',
    title: 'Veri Güvenliği',
    icon: <Lock className="w-6 h-6" />,
    content: `Kişisel bilgilerinizin güvenliğini sağlamak için uygun teknik ve organizasyonel önlemler alıyoruz. Verilerinizi kayıp, yetkisiz erişim, değiştirme veya ifşa edilmeye karşı korumak için endüstri standardı güvenlik protokolleri kullanıyoruz.
      <p class="mt-4">Ancak, internet üzerinden hiçbir veri iletiminin veya elektronik depolamanın %100 güvenli olmadığını unutmayın. Kişisel bilgilerinizi korumak için makul çaba gösterirken, mutlak güvenliği garanti edemeyiz.</p>`
  },
  {
    id: 'kullanici-haklari',
    title: 'Kullanıcı Hakları',
    icon: <UserCheck className="w-6 h-6" />,
    content: `Kişisel verilerinizle ilgili olarak aşağıdaki haklara sahipsiniz:
      <ul class="list-disc list-inside space-y-2 mt-4 pl-4">
        <li><strong>Erişim Hakkı:</strong> Hakkınızda hangi bilgileri tuttuğumuzu öğrenme hakkı.</li>
        <li><strong>Düzeltme Hakkı:</strong> Yanlış veya eksik bilgilerin düzeltilmesini isteme hakkı.</li>
        <li><strong>Silme Hakkı:</strong> Belirli koşullar altında kişisel verilerinizin silinmesini isteme hakkı.</li>
        <li><strong>İşleme Sınırlandırma Hakkı:</strong> Belirli koşullar altında kişisel verilerinizin işlenmesini sınırlandırma hakkı.</li>
        <li><strong>Veri Taşınabilirliği Hakkı:</strong> Verilerinizi yapılandırılmış, yaygın olarak kullanılan ve makine tarafından okunabilir bir formatta alma hakkı.</li>
        <li><strong>İtiraz Hakkı:</strong> Belirli koşullar altında kişisel verilerinizin işlenmesine itiraz etme hakkı.</li>
      </ul>
      <p class="mt-4">Bu haklarınızı kullanmak için lütfen aşağıdaki İletişim bölümünde belirtilen bilgiler aracılığıyla bizimle iletişime geçin.</p>`
  },
  {
    id: 'cocuklarin-gizliligi',
    title: 'Çocukların Gizliliği',
    icon: <Users className="w-6 h-6" />,
    content: `Hizmetlerimiz 13 yaşın altındaki çocuklara yönelik değildir. 13 yaşın altındaki çocuklardan bilerek kişisel bilgi toplamıyoruz. Eğer 13 yaşın altındaki bir çocuğun bize kişisel bilgi sağladığını fark ederseniz, lütfen bizimle iletişime geçin ve bu bilgileri sistemlerimizden kaldıralım.`
  },
  {
    id: 'politika-degisiklikleri',
    title: 'Politika Değişiklikleri',
    icon: <FileText className="w-6 h-6" />,
    content: `Bu gizlilik politikasını zaman zaman güncelleyebiliriz. Politikada yapılan önemli değişiklikleri, sitemizde bir bildirim yayınlayarak veya size doğrudan bildirim göndererek size bildireceğiz. Değişikliklerin yürürlüğe girdiği tarih, bu politikanın sonunda belirtilecektir.
      <p class="mt-4">Sitemizi kullanmaya devam etmeniz, güncellenmiş gizlilik politikasını kabul ettiğiniz anlamına gelir. Düzenli olarak bu sayfayı ziyaret ederek, gizlilik uygulamalarımızdaki değişikliklerden haberdar olmanızı öneririz.</p>`
  },
  {
    id: 'iletisim',
    title: 'İletişim',
    icon: <Mail className="w-6 h-6" />,
    content: `Bu gizlilik politikasını veya kişisel verilerinizin işlenmesi hakkında sorularınız, endişeleriniz veya talepleriniz varsa, lütfen bizimle aşağıdaki yollardan iletişime geçin:
      <ul class="list-none space-y-2 mt-4 pl-4">
        <li><strong>E-posta:</strong> <a href="mailto:privacy@wikie.com" class="text-[var(--accent)] hover:underline">privacy@wikie.com</a></li>
        <li><strong>İletişim Formu:</strong> İletişim Sayfası</li>
      </ul>`
  }
];

export default function PrivacyPolicyPage() {
  const [activeSection, setActiveSection] = useState('toplanan-bilgiler');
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

    Object.values(sectionRefs.current).forEach((ref) => {
      if (ref) observer.observe(ref);
    });

    return () => {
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
            Gizlilik Politikası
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
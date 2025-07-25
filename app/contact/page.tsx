'use client'

import { useState, useRef, useEffect } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import { Send, CheckCircle, Bot } from 'lucide-react';
import LoadingScreen from '@/components/LoadingScreen';

type Message = {
  id: number;
  type: 'bot' | 'user';
  text: string | React.ReactNode;
};

type Step = 'name' | 'topic' | 'message' | 'email' | 'finished';

const ChatMessage = ({ type, children }: { type: 'bot' | 'user', children: React.ReactNode }) => (
  <motion.div
    initial={{ opacity: 0, y: 20 }}
    animate={{ opacity: 1, y: 0 }}
    className={`flex items-end gap-2 mb-4 ${type === 'user' ? 'justify-end' : ''}`}
  >
    {type === 'bot' && (
      <div className="w-8 h-8 bg-gradient-to-br from-pink-500 to-purple-600 rounded-full flex items-center justify-center flex-shrink-0">
        <Bot size={18} className="text-white" />
      </div>
    )}
    <div className={`${type === 'user' ? 'bg-[var(--accent)] text-white rounded-br-none' : 'bg-[var(--bg-secondary)] rounded-bl-none'} p-3 rounded-lg max-w-md`}>
      {children}
    </div>
  </motion.div>
);

export default function ContactPage() {
  const [loading, setLoading] = useState(true);
  const [step, setStep] = useState<Step>('name');
  const [userInfo, setUserInfo] = useState({ name: '', topic: '', message: '', email: '' });
  const [messages, setMessages] = useState<Message[]>([
    { id: 1, type: 'bot', text: "Merhaba! Ben Wikie'nin yapay zeka asistanıyım. Size nasıl yardımcı olabilirim? Başlamak için adınızı öğrenebilir miyim?" }
  ]);
  const [inputValue, setInputValue] = useState('');
  const chatContainerRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const hasLoaded = sessionStorage.getItem('contact_loaded')
    if (!hasLoaded) {
      const timer = setTimeout(() => {
        setLoading(false);
        sessionStorage.setItem('contact_loaded', 'true');
      }, 1000);
      return () => clearTimeout(timer);
    } else {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (chatContainerRef.current) {
      chatContainerRef.current.scrollTop = chatContainerRef.current.scrollHeight;
    }
  }, [messages]);

  const addMessage = (type: 'bot' | 'user', text: string | React.ReactNode) => {
    setMessages(prev => [...prev, { id: Date.now(), type, text }]);
  };

  const handleFormSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!inputValue.trim()) return;

    addMessage('user', inputValue);
    const currentInput = inputValue;
    setInputValue('');

    switch (step) {
      case 'name':
        setUserInfo(prev => ({ ...prev, name: currentInput }));
        setStep('topic');
        setTimeout(() => {
          addMessage('bot', `Memnun oldum, ${currentInput}. Konu nedir?`);
        }, 200);
        break;
      case 'message':
        setUserInfo(prev => ({ ...prev, message: currentInput }));
        setStep('email');
        setTimeout(() => {
          addMessage('bot', 'Anladım. Size geri dönebilmemiz için e-posta adresinizi alabilir miyim?');
        }, 200);
        break;
      case 'email':
        setUserInfo(prev => ({ ...prev, email: currentInput }));
        setStep('finished');
        setTimeout(() => {
          addMessage('bot', <>Harika, teşekkürler! Discord sunucumuza yönlendiriliyorsunuz... <CheckCircle className="inline w-5 h-5 text-green-400"/></>);
          setTimeout(() => {
            window.location.href = 'https://discord.gg/wikie';
          }, 2500);
        }, 500);
        break;
    }
  };

  const handleTopicSelect = (topic: string) => {
    addMessage('user', topic);
    setUserInfo(prev => ({ ...prev, topic }));
    setStep('message');
    setTimeout(() => {
      addMessage('bot', `Anlaşıldı. "${topic}" hakkında daha fazla bilgi verebilir misiniz?`);
    }, 200);
  };
  
  const getPlaceholder = () => {
    switch(step) {
      case 'name': return 'Adınızı yazın...';
      case 'topic': return 'Konu seçin...';
      case 'message': return 'Mesajınızı yazın...';
      case 'email': return 'E-posta adresinizi yazın...';
      default: return '...';
    }
  }

  if (loading) {
    return <LoadingScreen isLoading={loading} />
  }

  return (
    <div className="flex-grow flex flex-col items-center justify-end p-4 sm:p-6 md:p-8">
      <div className="w-full max-w-2xl bg-[var(--bg-secondary)]/50 border border-white/10 rounded-2xl shadow-2xl flex flex-col" style={{height: '85vh', maxHeight: '700px'}}>
        <div className="p-4 border-b border-white/10 text-center">
          <h2 className="font-bold text-lg">Wikie Destek</h2>
          <p className="text-xs text-green-400">● Çevrimiçi</p>
        </div>
        
        <div ref={chatContainerRef} className="flex-1 p-4 overflow-y-auto">
          <AnimatePresence initial={false}>
            {messages.map(msg => (
              <ChatMessage key={msg.id} type={msg.type}>{msg.text}</ChatMessage>
            ))}
          </AnimatePresence>
       </div>

        <div className="p-4 border-t border-white/10">
          {step === 'topic' ? (
            <div className="flex flex-wrap justify-center gap-2">
              <button onClick={() => handleTopicSelect('Teknik Sorun')} className="bg-white/10 rounded-full py-2 px-5 hover:bg-[var(--accent)] transition-all">Teknik Sorun</button>
              <button onClick={() => handleTopicSelect('Hesap Yönetimi')} className="bg-white/10 rounded-full py-2 px-5 hover:bg-[var(--accent)] transition-all">Hesap Yönetimi</button>
              <button onClick={() => handleTopicSelect('Seri Önerisi')} className="bg-white/10 rounded-full py-2 px-5 hover:bg-[var(--accent)] transition-all">Seri Önerisi</button>
              <button onClick={() => handleTopicSelect('Diğer')} className="bg-white/10 rounded-full py-2 px-5 hover:bg-[var(--accent)] transition-all">Diğer</button>
            </div>
          ) : step !== 'finished' ? (
            <form onSubmit={handleFormSubmit} className="flex gap-2">
              <input
                value={inputValue}
                onChange={e => setInputValue(e.target.value)}
                type={step === 'email' ? 'email' : 'text'}
                required
                placeholder={getPlaceholder()}
                className="flex-1 bg-white/10 rounded-full py-2.5 px-5 outline-none focus:ring-2 focus:ring-[var(--accent)] transition-all"
              />
              <button type="submit" className="bg-[var(--accent)] rounded-full p-3 text-white">
                <Send size={20}/>
              </button>
            </form>
          ) : (
             <p className="text-center text-sm text-[var(--text-passive)]">Görüşmeniz için teşekkürler!</p>
          )}
        </div>
      </div>
    </div>
  );
}
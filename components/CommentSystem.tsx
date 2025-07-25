'use client'

import { useState, useRef, useEffect } from 'react'
import { ThumbsUp, ThumbsDown, MoreHorizontal, Reply, Flag, X, MessageCircle } from 'lucide-react';
import CommentForm from './CommentForm';
import ReactionSystem from './ReactionSystem';
import { useToast } from '../context/ToastContext';
import UserTag from './UserTag';

type UserTagType = 'Admin' | 'Wikie' | 'Premium' | 'Editör' | 'Çevirmen';

interface Badge {
  id: string;
  name: string;
  icon: string;
  color: string;
}

interface Comment {
  id: number
  username: string
  avatar: string
  content: string
  date: string
  likes: number
  dislikes: number;
  replies: Comment[]
  image?: string
  gif?: string;
  spoiler: boolean;
  userTag?: UserTagType;
}


const mockSession = {
  isLoggedIn: true,
  user: {
    name: 'Erdem',
    image: 'https://ui-avatars.com/api/?name=ER&background=a78bfa&color=fff',
    tag: 'Admin' as UserTagType
  }
};



const mockReactions = {
  like: 3421,
  love: 2876,
  laugh: 1234,
  sad: 234,
  angry: 156,
};


const tagMapping: Record<UserTagType, string> = {
  Admin: 'Admin',
  Wikie: 'Wikie',
  Premium: 'Premium',
  Editör: 'Editör',
  Çevirmen: 'Çevirmen'
};

interface CommentSystemProps {
  initialComments?: Comment[]
  seriesSlug?: string
}

export default function CommentSystem({ initialComments = [], seriesSlug = "some-series" }: CommentSystemProps) {
  const { showToast } = useToast();
  const [showComments, setShowComments] = useState(false);
  const [sortBy, setSortBy] = useState('newest')
  const [revealedSpoilers, setRevealedSpoilers] = useState<number[]>([]);
  const [replyingTo, setReplyingTo] = useState<number | null>(null);
  const [userVotes, setUserVotes] = useState<Record<number, 'like' | 'dislike' | null>>({});
  const [flaggingCommentId, setFlaggingCommentId] = useState<number | null>(null);
  const [showOtherReason, setShowOtherReason] = useState(false);
  const [selectedReason, setSelectedReason] = useState<string | null>(null);
  const [badges, setBadges] = useState<Badge[]>([]);
  const [openMenuId, setOpenMenuId] = useState<number | null>(null);
  
  const [comments, setComments] = useState<Comment[]>(initialComments.length > 0 ? initialComments : [
    {
      id: 1,
      username: 'Hic_Kimse',
      avatar: 'https://ui-avatars.com/api/?name=HI&background=facc15&color=000',
      content: 'Bu bir spoiler içeren yorumdur. İçeriği görmek için tıklayın.',
      date: '2025-06-30T10:30:00Z',
      likes: 15,
      dislikes: 2,
      spoiler: true,
      userTag: 'Admin',
      replies: [
        {
          id: 2,
          username: 'Sekekama',
          avatar: 'https://ui-avatars.com/api/?name=SE&background=f87171&color=fff',
          content: 'Katılıyorum, harika bir bölümdü!',
          date: '2025-06-30T11:15:00Z',
          likes: 5,
          dislikes: 0,
          spoiler: false,
          userTag: 'Premium',
          replies: []
        }
      ]
    },
    {
      id: 3,
      username: 'erd',
      avatar: 'https://ui-avatars.com/api/?name=ER&background=4fd1c5&color=fff',
      content: 'Ben bir Wikie üyesiyim!',
      date: '2025-06-29T14:20:00Z',
      likes: 10,
      dislikes: 1,
      spoiler: false,
      userTag: 'Wikie',
      replies: []
    },
    {
      id: 4,
      username: 'Cokkucukayran',
      avatar: 'https://ui-avatars.com/api/?name=CO&background=95e1d3&color=000',
      content: 'Bu serinin çevirisi bana ait.',
      date: '2025-06-28T16:45:00Z',
      likes: 8,
      dislikes: 3,
      spoiler: false,
      userTag: 'Çevirmen',
      replies: []
    },
    {
      id: 5,
      username: 'EditörBey',
      avatar: 'https://ui-avatars.com/api/?name=ED&background=f472b6&color=fff',
      content: 'Tüm düzenlemeler tamamlandı, keyifli okumalar.',
      date: '2025-06-27T09:10:00Z',
      likes: 2,
      dislikes: 0,
      spoiler: false,
      userTag: 'Editör',
      replies: [],
    }
  ]);

  useEffect(() => {
    const loadBadges = async () => {
      try {
        const response = await fetch('/data/badges.json');
        const data = await response.json();
        setBadges(data.rozetler);
      } catch (error) {
        console.error('Rozet verileri yüklenirken hata:', error);
      }
    };

    loadBadges();
  }, []);

  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      const target = event.target as Element;
      if (!target.closest('.menu-container')) {
        setOpenMenuId(null);
      }
    };
    document.addEventListener('mousedown', handleClickOutside);
    return () => {
      document.removeEventListener('mousedown', handleClickOutside);
    };
  }, []);

  const formatDate = (dateStr: string) => {
    const date = new Date(dateStr)
    const now = new Date()
    const diffInHours = Math.floor((now.getTime() - date.getTime()) / (1000 * 60 * 60))
    
    if (diffInHours < 1) return 'Az önce'
    if (diffInHours < 24) return `${diffInHours} saat önce`
    if (diffInHours < 168) return `${Math.floor(diffInHours / 24)} gün önce`
    
    return date.toLocaleDateString('tr-TR', {
      year: 'numeric',
      month: 'long',
      day: 'numeric'
    })
  }

  const sortedComments = [...comments].sort((a, b) => {
    switch (sortBy) {
      case 'oldest':
        return new Date(a.date).getTime() - new Date(b.date).getTime()
      case 'most_liked':
        return (b.likes - b.dislikes) - (a.likes - a.dislikes)
      default: 
        return new Date(b.date).getTime() - new Date(a.date).getTime()
    }
  })

  const handleRevealSpoiler = (id: number) => {
    setRevealedSpoilers(prev => [...prev, id]);
  };

  const handleVote = (commentId: number, voteType: 'like' | 'dislike') => {
    setComments(prevComments => {
      const updateVotes = (comments: Comment[]): Comment[] => {
        return comments.map(comment => {
          if (comment.id === commentId) {
            const userVote = userVotes[commentId];
            let newLikes = comment.likes;
            let newDislikes = comment.dislikes;

            if (userVote === voteType) {
              if (voteType === 'like') newLikes--;
              else newDislikes--;
              setUserVotes(prev => ({ ...prev, [commentId]: null }));
            } else {
              if (userVote === 'like') newLikes--;
              if (userVote === 'dislike') newDislikes--;
              
              if (voteType === 'like') newLikes++;
              else newDislikes++;
              setUserVotes(prev => ({ ...prev, [commentId]: voteType }));
            }
            return { ...comment, likes: newLikes, dislikes: newDislikes, replies: updateVotes(comment.replies) };
          }
          if (comment.replies.length > 0) {
            return { ...comment, replies: updateVotes(comment.replies) };
          }
          return comment;
        });
      };
      return updateVotes(prevComments);
    });
  };

  const createCommentObject = (content: string, image: string | null, gif: string | null, isSpoiler: boolean): Comment => {
    const isLoggedIn = mockSession && mockSession.isLoggedIn;
    return {
      id: Date.now(),
      username: isLoggedIn ? mockSession.user.name : 'Anonim',
      avatar: isLoggedIn ? mockSession.user.image : 'https://ui-avatars.com/api/?name=AN&background=6c757d&color=fff',
      userTag: isLoggedIn ? mockSession.user.tag : undefined,
      content,
      date: new Date().toISOString(),
      likes: 0,
      dislikes: 0,
      replies: [],
      image: image || undefined,
      gif: gif || undefined,
      spoiler: isSpoiler,
    };
  };

  const handleAddComment = (content: string, image: string | null, gif: string | null, isSpoiler: boolean) => {
    const newCommentObj = createCommentObject(content, image, gif, isSpoiler);
    setComments([newCommentObj, ...comments]);
    showToast("Yorumun başarıyla gönderildi.");
  };

  const getCommentDepth = (comments: Comment[], targetId: number, currentDepth = 0): number => {
    for (const comment of comments) {
      if (comment.id === targetId) {
        return currentDepth;
      }
      if (comment.replies && comment.replies.length > 0) {
        const depth = getCommentDepth(comment.replies, targetId, currentDepth + 1);
        if (depth !== -1) return depth;
      }
    }
    return -1;
  };

  const findLastCommentInThread = (comments: Comment[], targetId: number): number => {
    const findComment = (comments: Comment[]): Comment | null => {
      for (const comment of comments) {
        if (comment.id === targetId) {
          return comment;
        }
        if (comment.replies && comment.replies.length > 0) {
          const found = findComment(comment.replies);
          if (found) return found;
        }
      }
      return null;
    };

    const getLastReplyId = (comment: Comment): number => {
      if (!comment.replies || comment.replies.length === 0) {
        return comment.id;
      }
      return getLastReplyId(comment.replies[comment.replies.length - 1]);
    };

    const targetComment = findComment(comments);
    if (!targetComment) return -1;

    let current = targetComment;
    while (current.replies && current.replies.length > 0) {
      current = current.replies[current.replies.length - 1];
    }
    
    return current.id;
  };

  const handleAddReply = (targetId: number, content: string, image: string | null, gif: string | null, isSpoiler: boolean) => {
    const newReply = createCommentObject(content, image, gif, isSpoiler);
    const targetDepth = getCommentDepth(comments, targetId);

    const addReplyToComment = (comments: Comment[], targetId: number, newReply: Comment): Comment[] => {
      return comments.map(comment => {
        if (comment.id === targetId) {
          return { ...comment, replies: [newReply, ...comment.replies] };
        }
        if (comment.replies && comment.replies.length > 0) {
          return { ...comment, replies: addReplyToComment(comment.replies, targetId, newReply) };
        }
        return comment;
      });
    };

    if (targetDepth >= 2) {
      const lastCommentId = findLastCommentInThread(comments, targetId);
      setComments(prevComments => addReplyToComment(prevComments, lastCommentId, newReply));
    } else {
      setComments(prevComments => addReplyToComment(prevComments, targetId, newReply));
    }

    setReplyingTo(null);
    showToast("Yanıtın başarıyla gönderildi.");
  };

  const totalComments = comments.reduce((acc, comment) => {
    const countReplies = (c: Comment): number => c.replies.reduce((sum, reply) => sum + 1 + countReplies(reply), 0);
    return acc + 1 + countReplies(comment);
  }, 0);

  const totalReactions = Object.values(mockReactions).reduce((sum, count) => sum + count, 0);

  const findCommentById = (commentsToSearch: Comment[], id: number): Comment | null => {
    for (const comment of commentsToSearch) {
      if (comment.id === id) return comment;
      if (comment.replies && comment.replies.length > 0) {
        const foundInReply = findCommentById(comment.replies, id);
        if (foundInReply) return foundInReply;
      }
    }
    return null;
  };

  const flaggedComment = flaggingCommentId ? findCommentById(comments, flaggingCommentId) : null;

  const handleFlagSubmit = (reason: string) => {
    if (!flaggedComment || !reason) return;
    console.log(`Yorum ${flaggedComment.id} ("${reason}") nedeniyle şikayet edildi.`);
    closeFlagModal();
    showToast("Şikayetiniz başarıyla gönderildi.");
  }

  const closeFlagModal = () => {
    setFlaggingCommentId(null);
    setShowOtherReason(false);
    setSelectedReason(null);
  }

  const handleDeleteComment = (commentId: number) => {
    const deleteFromComments = (comments: Comment[]): Comment[] => {
      return comments.filter(comment => {
        if (comment.id === commentId) {
          return false;
        }
        if (comment.replies && comment.replies.length > 0) {
          comment.replies = deleteFromComments(comment.replies);
        }
        return true;
      });
    };

    setComments(prevComments => deleteFromComments(prevComments));
    setOpenMenuId(null);
    showToast("Yorum başarıyla silindi.");
  };

  const isAdmin = mockSession.isLoggedIn && mockSession.user.tag === 'Admin';

  const CommentItem = ({ comment, isReply = false, depth = 0 }: { comment: Comment, isReply?: boolean, depth?: number }) => {
    const flattenReplies = (replies: Comment[], currentDepth: number): Array<{comment: Comment, depth: number}> => {
      const result: Array<{comment: Comment, depth: number}> = [];
      
      replies.forEach(reply => {
        const displayDepth = Math.min(currentDepth, 3);
        result.push({ comment: reply, depth: displayDepth });
        
        if (reply.replies && reply.replies.length > 0) {
          result.push(...flattenReplies(reply.replies, currentDepth + 1));
        }
      });
      
      return result;
    };

    return (
      <div className="flex-1 min-w-0">
        <div className="flex items-start sm:items-center justify-between mb-2 gap-2">
          <div className="flex flex-col sm:flex-row sm:items-center gap-1 sm:gap-2 flex-shrink-0 min-w-0">
            <div className="flex items-center gap-2 min-w-0">
              <span className={`font-semibold ${isReply ? 'text-sm' : 'text-sm sm:text-base'} text-white truncate`}>{comment.username}</span>
              {comment.userTag && badges.length > 0 && (() => {
                const mappedBadgeName = tagMapping[comment.userTag];
                const badge = badges.find(b => b.name === mappedBadgeName);
                return badge ? (
                  <UserTag
                    icon={badge.icon}
                    text={comment.userTag}
                    color={badge.color}
                  />
                ) : null;
              })()}
            </div>
            {(!comment.spoiler || revealedSpoilers.includes(comment.id)) && (
              <span className="text-gray-400 text-xs">{formatDate(comment.date)}</span>
            )}
          </div>
          <div className="flex items-center gap-2 flex-shrink-0">
            {comment.spoiler && !revealedSpoilers.includes(comment.id) && (
              <span className="text-gray-400 text-xs hidden sm:block">{formatDate(comment.date)}</span>
            )}
            <div className="relative menu-container">
              <button onClick={() => setOpenMenuId(openMenuId === comment.id ? null : comment.id)} className="text-gray-400 hover:text-white transition-colors p-1 rounded">
                <MoreHorizontal className="w-4 h-4" />
              </button>
              {openMenuId === comment.id && (
                <div className="absolute top-full right-0 mt-2 w-40 bg-[var(--bg-primary)] border border-white/10 rounded-lg shadow-xl z-20 popover-fade-in">
                  <button
                    onClick={() => { setFlaggingCommentId(comment.id); setOpenMenuId(null); }}
                    className="w-full flex items-center gap-3 px-4 py-2.5 text-sm text-left text-gray-300 hover:bg-white/5 transition-colors"
                  >
                    <Flag className="w-4 h-4" />
                    <span>Şikayet Et</span>
                  </button>
                  {isAdmin && (
                    <button
                      onClick={() => {
                        if (confirm('Bu yorumu silmek istediğinizden emin misiniz? Bu işlem geri alınamaz.')) {
                          handleDeleteComment(comment.id);
                        }
                      }}
                      className="w-full flex items-center gap-3 px-4 py-2.5 text-sm text-left text-red-400 hover:bg-red-500/10 transition-colors border-t border-white/10"
                    >
                      <X className="w-4 h-4" />
                      <span>Yorumu Sil</span>
                    </button>
                  )}
                </div>
              )}
            </div>
          </div>
        </div>

        <div className="relative">
        <div className={`${comment.spoiler && !revealedSpoilers.includes(comment.id) ? 'blur-md' : ''}`}>
          <p className="text-gray-300 leading-relaxed break-words">{comment.content}</p>
          {comment.image && (
            <div className="mt-2">
              <img
                src={comment.image}
                alt="Yorum resmi"
                className="max-w-full sm:max-w-sm max-h-32 sm:max-h-48 md:max-h-64 rounded-lg border border-white/20 object-cover"
              />
            </div>
          )}
          {comment.gif && (
            <div className="mt-2">
              <img
                src={comment.gif}
                alt="Yorum GIF"
                className="max-w-full sm:max-w-sm max-h-32 sm:max-h-48 md:max-h-64 rounded-lg border border-white/20 object-cover"
              />
            </div>
          )}
        </div>
        {comment.spoiler && !revealedSpoilers.includes(comment.id) && (
          <div
            className="absolute top-0 left-0 right-0 bottom-12 flex items-center justify-center z-10 cursor-pointer p-1 sm:p-2 md:p-4"
            onClick={() => handleRevealSpoiler(comment.id)}
          >
            <div className="bg-black text-center p-1.5 sm:p-2 md:p-4 rounded-md sm:rounded-lg border border-gray-700 shadow-lg max-w-full mx-1">
              <p className="text-white font-medium text-xs sm:text-sm md:text-base leading-tight">Bu yorum spoiler içeriyor.</p>
              <p className="text-gray-400 text-xs sm:text-xs md:text-sm mt-0.5 sm:mt-1">Okumak için tıkla.</p>
            </div>
          </div>
        )}
      </div>

      <div className="flex flex-wrap items-center gap-3 sm:gap-4 text-xs text-gray-400 mt-3">
        <button onClick={() => handleVote(comment.id, 'like')} className={`flex items-center gap-1.5 transition-colors ${userVotes[comment.id] === 'like' ? 'text-green-500' : 'hover:text-green-400'}`}>
          <ThumbsUp className="w-4 h-4" />
          <span>{comment.likes}</span>
        </button>
        <button onClick={() => handleVote(comment.id, 'dislike')} className={`flex items-center gap-1.5 transition-colors ${userVotes[comment.id] === 'dislike' ? 'text-red-500' : 'hover:text-red-400'}`}>
          <ThumbsDown className="w-4 h-4" />
          <span>{comment.dislikes}</span>
        </button>
        <button onClick={() => setReplyingTo(replyingTo === comment.id ? null : comment.id)} className="flex items-center gap-1.5 hover:text-gray-300 transition-colors">
          <Reply className="w-4 h-4" />
          <span className="hidden sm:inline">Yanıtla</span>
        </button>
      </div>

      {replyingTo === comment.id && (
        <div className="mt-3 sm:mt-4">
          <CommentForm
            onSubmit={(content, image, gif, isSpoiler) => handleAddReply(comment.id, content, image, gif, isSpoiler)}
            placeholder={`@${comment.username} kullanıcısına yanıt ver...`}
            isReply={true}
            submitButtonText="Yanıtla"
            userAvatar={mockSession.isLoggedIn ? mockSession.user.image : undefined}
          />
        </div>
      )}

      {comment.replies && comment.replies.length > 0 && (
        <div className="mt-3 sm:mt-4 space-y-3 sm:space-y-4">
          {flattenReplies(comment.replies, depth + 1).map(({ comment: reply, depth: replyDepth }) => {
            let marginClass = '';
            if (replyDepth === 1) marginClass = 'sm:ml-12 md:ml-16';
            else if (replyDepth === 2) marginClass = 'sm:ml-24 md:ml-32';
            else if (replyDepth === 3) marginClass = 'sm:ml-36 md:ml-48';
            
            return (
              <div
                key={reply.id}
                className={`flex items-start gap-2 sm:gap-3 ${marginClass}`}
              >
                <img
                  src={reply.avatar}
                  alt={reply.username}
                  className="w-8 h-8 sm:w-10 sm:h-10 rounded-full ring-1 ring-white/10 flex-shrink-0"
                />
                <CommentItem comment={{...reply, replies: []}} isReply={true} depth={0} />
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
  };

  if (!showComments) {
    return (
      <div className="bg-[var(--bg-secondary)] rounded-xl border border-white/10 w-full shadow-lg p-4 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4">
        <div className="flex items-center gap-3 sm:gap-4 min-w-0 flex-1">
          <div className="bg-purple-500/20 p-2 sm:p-3 rounded-lg flex-shrink-0">
            <MessageCircle className="w-5 h-5 sm:w-6 sm:h-6 text-purple-400" />
          </div>
          <div className="min-w-0">
            <h3 className="font-semibold text-white text-sm sm:text-base">Yorumlar</h3>
            <p className="text-xs sm:text-sm text-gray-400 truncate">{totalReactions} tepki • {totalComments} yorum</p>
          </div>
        </div>
        <button
          onClick={() => setShowComments(true)}
          className="px-4 sm:px-6 py-2 sm:py-2.5 bg-gradient-to-r from-purple-600 to-pink-600 text-white rounded-lg font-medium hover:from-purple-500 hover:to-pink-500 transition-all text-sm sm:text-base flex-shrink-0 w-full sm:w-auto"
        >
          Göster
        </button>
      </div>
    )
  }

  return (
    <div className="space-y-6 sm:space-y-8">
      <div className="bg-[var(--bg-secondary)] rounded-xl border border-white/10 w-full shadow-lg p-4 sm:p-6">
        <h3 className="text-lg sm:text-xl font-bold text-center text-white mb-2">Bölüm Nasıldı?</h3>
        <p className="text-center text-gray-400 mb-4 sm:mb-6 text-sm sm:text-base">{totalReactions} toplam yanıt</p>
        <ReactionSystem reactions={mockReactions} seriesSlug={seriesSlug} />
      </div>

      <div className="bg-[var(--bg-secondary)] rounded-xl border border-white/10 w-full shadow-lg p-4 sm:p-6 space-y-4 sm:space-y-6 relative">
        <CommentForm
          onSubmit={handleAddComment}
          placeholder="Düşüncelerini paylaş..."
          userAvatar={mockSession.isLoggedIn ? mockSession.user.image : undefined}
        />
        <div className="space-y-4 sm:space-y-6">
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3 sm:gap-0">
            <h4 className="text-white font-medium text-base sm:text-lg">Yorumlar ({totalComments})</h4>
            <select
              value={sortBy}
              onChange={(e) => setSortBy(e.target.value)}
              className="bg-[var(--bg-primary)] text-white text-sm rounded-lg px-3 sm:px-4 py-2 border border-white/10 focus:border-purple-500 focus:outline-none w-full sm:w-auto"
            >
              <option value="newest">En Yeni</option>
              <option value="most_liked">En Beğenilen</option>
              <option value="oldest">En Eski</option>
            </select>
          </div>
          <div className="space-y-4 sm:space-y-6">
            {sortedComments.map(comment => (
              <div key={comment.id} className="bg-[var(--bg-primary)] rounded-xl p-3 sm:p-5 border border-white/10">
                <div className="flex items-start gap-3 sm:gap-4">
                  <img
                    src={comment.avatar}
                    alt={comment.username}
                    className="w-10 h-10 sm:w-12 sm:h-12 rounded-full ring-1 ring-white/10 flex-shrink-0"
                  />
                  <CommentItem comment={comment} depth={0} />
                </div>
              </div>
            ))}
          </div>
        </div>

        {flaggedComment && (
          <div className="fixed inset-0 bg-black/60 z-50 flex items-center justify-center p-4" onClick={closeFlagModal}>
            <div className="bg-[var(--bg-primary)] rounded-xl border border-white/10 shadow-lg w-full max-w-md modal-fade-in" onClick={e => e.stopPropagation()}>
              <div className="relative p-4 sm:p-6">
                <button onClick={closeFlagModal} className="absolute top-3 right-3 sm:top-4 sm:right-4 text-gray-500 hover:text-white transition-colors">
                  <X className="w-5 h-5 sm:w-6 sm:h-6" />
                </button>
                <h3 className="text-base sm:text-lg font-semibold text-white mb-2 pr-8">Yorumu Şikayet Et</h3>
                <p className="text-gray-400 mb-4 sm:mb-6 text-sm">
                  <span className="font-bold text-white">{flaggedComment.username}</span> kullanıcısının yorumunu şikayet ediyorsunuz.
                </p>
                
                {!showOtherReason ? (
                  <div className="space-y-2 sm:space-y-3">
                    {['Uygunsuz İçerik', 'Spoiler', 'Hakaret / Taciz', 'Spam'].map(reason => (
                      <button
                        key={reason}
                        onClick={() => setSelectedReason(reason)}
                        className={`w-full text-left px-3 sm:px-4 py-2.5 sm:py-3 rounded-lg border transition-all text-white text-sm sm:text-base ${selectedReason === reason ? 'bg-purple-500/20 border-purple-500' : 'bg-[var(--bg-secondary)] border-white/10 hover:border-purple-500 hover:bg-purple-500/10'}`}
                      >
                        {reason}
                      </button>
                    ))}
                    <button
                      onClick={() => { setSelectedReason('Diğer'); setShowOtherReason(true); }}
                      className="w-full text-left px-3 sm:px-4 py-2.5 sm:py-3 bg-gray-700/40 rounded-lg border border-white/10 hover:border-gray-500 hover:bg-gray-700/60 transition-all text-gray-300 text-sm sm:text-base"
                    >
                      Diğer...
                    </button>
                  </div>
                ) : (
                  <textarea
                    name="reason"
                    placeholder="Lütfen şikayet nedeninizi belirtin..."
                    className="w-full h-24 sm:h-28 bg-[var(--bg-secondary)] text-white placeholder-gray-400 rounded-lg p-3 sm:p-4 border border-white/10 focus:border-purple-500 focus:outline-none resize-none transition-colors text-sm sm:text-base"
                    onChange={(e) => setSelectedReason(e.target.value)}
                    required
                  />
                )}
              </div>
              <div className="px-4 sm:px-6 pb-4 sm:pb-6 flex flex-col sm:flex-row justify-end gap-3 sm:gap-4">
                <button
                  onClick={closeFlagModal}
                  className="px-4 sm:px-5 py-2.5 bg-gray-700/50 rounded-lg hover:bg-gray-600/50 transition-colors text-white font-medium text-sm sm:text-base order-2 sm:order-1"
                >
                  İptal
                </button>
                <button
                  onClick={() => handleFlagSubmit(selectedReason!)}
                  disabled={!selectedReason || selectedReason.trim().length === 0}
                  className="px-5 sm:px-6 py-2.5 bg-gradient-to-r from-purple-600 to-pink-600 text-white rounded-lg font-medium hover:from-purple-500 hover:to-pink-500 transition-all disabled:opacity-50 disabled:cursor-not-allowed text-sm sm:text-base order-1 sm:order-2"
                >
                  Gönder
                </button>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

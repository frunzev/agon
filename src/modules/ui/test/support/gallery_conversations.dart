import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

import 'gallery/gallery_chat.dart';
import 'gallery/gallery_moments.dart';

const String _finishedSentence = '.';

ChatMessage _streamUnfinishedReply(ChatMessage finishedReply) {
  final String finishedText = finishedReply.text;
  final int unfinishedLength = finishedText.length - _finishedSentence.length;

  return ChatMessage(
    at: finishedReply.at,
    author: finishedReply.author,
    text: finishedText.substring(0, unfinishedLength),
    isError: finishedReply.isError,
    waitingToSend: finishedReply.waitingToSend,
  );
}

final Conversation galleryConversationReplying = Conversation(
  messages: <ChatMessage>[
    ...galleryRunChat.take(galleryRunChat.length - 1),
    _streamUnfinishedReply(galleryRunChat.last),
  ],
  linkLostAt: null,
  agentActivity: AgentActivity.replying,
);

final Conversation galleryConversationReconnecting = Conversation(
  messages: <ChatMessage>[
    ...galleryRunChat,
    ChatMessage(
      at: galleryToday(14, 9, 30),
      author: ChatAuthor.you,
      text: 'Also bump the build number to 215.',
      isError: false,
      waitingToSend: true,
    ),
  ],
  linkLostAt: galleryToday(14, 9, 5),
  agentActivity: AgentActivity.idle,
);

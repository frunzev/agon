import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/repository/chat_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/rules/run_conversation.dart';
import 'package:agent_orchestration/shared/data/rules/unicode_white_space.dart';
import 'package:flutter/foundation.dart';

import '../attached_file_samples.dart';
import '../gallery/gallery_file_texts.dart';
import '../record_changes.dart';

final class FakeChatRepository extends ChangeNotifier
    implements ChatRepository {
  FakeChatRepository({
    required Map<RunId, Conversation> conversations,
    required TaskRepository taskRepository,
    required Clock clock,
  }) : _seededConversations = Map<RunId, Conversation>.unmodifiable(
         conversations,
       ),
       _taskRepository = taskRepository,
       _clock = clock;

  final Clock _clock;
  int _attachedFileCount = 0;
  final TaskRepository _taskRepository;
  final Map<RunId, Conversation> _seededConversations;
  final Map<RunId, List<ChatMessage>> _sentMessages =
      <RunId, List<ChatMessage>>{};

  @override
  Conversation findConversation(RunId runId) {
    final Conversation conversation =
        _seededConversations[runId] ??
        buildConversationFromRun(_taskRepository.findRun(runId));
    final List<ChatMessage>? sentMessages = _sentMessages[runId];
    if (sentMessages == null) {
      return conversation;
    }
    return conversation.withMessages(<ChatMessage>[
      ...conversation.messages,
      ...sentMessages,
    ]);
  }

  @override
  Future<ChatMessage> sendMessage(
    RunId runId,
    String text, {
    AgentChoice? choice,
    String? forStep,
  }) async {
    final String trimmedText = trimUnicodeWhiteSpace(text);
    if (trimmedText.isEmpty) {
      throw PeopleFacingRefusal('Write a message first');
    }

    findConversation(runId);
    final ChatMessage message = ChatMessage(
      at: _clock.now(),
      author: ChatAuthor.you,
      text: trimmedText,
      isError: false,
      waitingToSend: false,
      choice: choice,
      forStep: forStep,
    );

    _sentMessages[runId] = <ChatMessage>[...?_sentMessages[runId], message];
    notifyListeners();
    return message;
  }

  @override
  Future<AttachedFile> attachFile(RunId runId, String path) async {
    return AttachedFile(
      id: buildAttachedFileId(_attachedFileCount += 1),
      name: path.split('/').last,
    );
  }

  @override
  Future<Uint8List> readPicture(RunId runId, AttachedFile file) async {
    return galleryIconBytes;
  }
}

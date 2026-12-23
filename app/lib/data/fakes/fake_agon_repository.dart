import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/repository/agon_repository.dart';

typedef AgonAnswering = String? Function(String message);
typedef AgonLookingUp = Future<Object?> Function(AgonAction action);

final class FakeAgonRepository extends ChangeNotifier
    implements AgonRepository {
  FakeAgonRepository({
    required Clock clock,
    required AgonAnswering answer,
    required AgonLookingUp lookUp,
  }) : _clock = clock,
       _answer = answer,
       _lookUp = lookUp;

  final Clock _clock;
  final AgonAnswering _answer;
  final AgonLookingUp _lookUp;
  AgonChat? _chat;

  @override
  AgonChat? get chat => _chat;

  @override
  Future<void> sendMessage(String text) async {
    final String? answer = _answer(text);
    final List<ChatMessage> earlierMessages =
        _chat?.messages ?? const <ChatMessage>[];
    _chat = AgonChat(
      messages: <ChatMessage>[
        ...earlierMessages,
        _write(ChatAuthor.you, text),
        if (answer != null) _write(ChatAuthor.agent, answer),
      ],
      turn: answer == null ? AgonTurn.working : AgonTurn.answered,
    );
    notifyListeners();
  }

  @override
  void leaveChat() {
    _chat = null;
    notifyListeners();
  }

  @override
  Future<Object?> lookUp(AgonAction action) => _lookUp(action);

  ChatMessage _write(ChatAuthor author, String text) {
    return ChatMessage(
      at: _clock.now(),
      author: author,
      text: text,
      isError: false,
      waitingToSend: false,
    );
  }
}

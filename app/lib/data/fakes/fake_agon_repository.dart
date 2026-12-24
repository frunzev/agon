import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/repository/agon_repository.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';

const AgentChoice _defaultChoice = AgentChoice(agent: AgentKind.claudeCode);
const String _otherAgentProblem = 'Start a new chat to use another agent';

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
  Future<void> sendMessage(
    String text, {
    AgentChoice? choice,
    RunnerTarget? runnerOfNewChat,
  }) async {
    final AgentChoice openChoice = _chat?.choice ?? _defaultChoice;
    final AgentChoice nextChoice = choice ?? openChoice;
    if (_chat != null && nextChoice.agent != openChoice.agent) {
      throw PeopleFacingRefusal(_otherAgentProblem);
    }

    final RunnerTarget runner =
        _chat?.runsOn ?? runnerOfNewChat ?? const AnyFreeRunner();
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
      choice: nextChoice,
      runsOn: runner,
    );
    notifyListeners();
  }

  @override
  Future<void> stop() async {
    final AgonChat? chat = _chat;
    if (chat == null || chat.turn != AgonTurn.working) {
      throw PeopleFacingRefusal(nothingToStopProblem);
    }

    _chat = AgonChat(
      messages: chat.messages,
      turn: AgonTurn.stopped,
      choice: chat.choice,
      runsOn: chat.runsOn,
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

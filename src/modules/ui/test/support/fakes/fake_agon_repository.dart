import 'dart:async';

import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/data/repository/chat_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter/foundation.dart';

const RunId _agonRunId = RunId('agon-run');

const AgentChoice _defaultChoice = AgentChoice(agent: AgentKind.claudeCode);
const String _otherAgentProblem = 'Start a new chat to use another agent';
const String _awayProblem = 'The app server is away';

typedef AgonAnswering = String? Function(String message);
typedef AgonLookingUp = Future<Object?> Function(AgonAction action);

final class LossyRequests {
  int lossesLeft = 0;

  void passOne() {
    if (lossesLeft > 0) {
      lossesLeft -= 1;
      throw AppServerUnreachable(_awayProblem);
    }
  }
}

final class FakeAgonRepository extends ChangeNotifier
    implements AgonRepository {
  FakeAgonRepository({
    required Clock clock,
    required AgonAnswering answer,
    required AgonLookingUp lookUp,
    required ChatRepository chatRepository,
    required WorkspaceRepository workspaceRepository,
  }) : _clock = clock,
       _answer = answer,
       _lookUp = lookUp,
       _chatRepository = chatRepository,
       _workspaceRepository = workspaceRepository;

  final Clock _clock;
  final AgonAnswering _answer;
  final AgonLookingUp _lookUp;
  final ChatRepository _chatRepository;
  final WorkspaceRepository _workspaceRepository;
  final List<ChatMessage> _messagesOfAnotherDevice = <ChatMessage>[];
  final LossyRequests reads = LossyRequests();
  final LossyRequests sends = LossyRequests();
  final LossyRequests sendReplies = LossyRequests();
  Completer<void>? slowSend;
  AgonChat? _chat;

  @override
  AgonChat? get chat => _chat;

  @override
  Future<ChatMessage?> sendMessage(
    String text, {
    AgentChoice? choice,
    RunnerTarget? runnerOfNewChat,
  }) async {
    await slowSend?.future;
    sends.passOne();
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
    final ChatMessage sent = _write(ChatAuthor.you, text);
    _chat = AgonChat(
      messages: <ChatMessage>[
        ...earlierMessages,
        sent,
        if (answer != null) _write(ChatAuthor.agent, answer),
      ],
      turn: answer == null ? AgonTurn.working : AgonTurn.answered,
      choice: nextChoice,
      runsOn: runner,
    );
    notifyListeners();
    sendReplies.passOne();
    return sent;
  }

  void writeOnAnotherDevice(String text) {
    _messagesOfAnotherDevice.add(_write(ChatAuthor.you, text));
  }

  @override
  Future<void> refreshChat() async {
    reads.passOne();
    final AgonChat chat = _chat!;
    final int messagesBeforeTheAnswer = chat.messages.length - 1;
    _change(chat, chat.turn, <ChatMessage>[
      ...chat.messages.take(messagesBeforeTheAnswer),
      ..._messagesOfAnotherDevice,
      chat.messages.last,
    ]);
    _messagesOfAnotherDevice.clear();
  }

  @override
  Future<void> stop() async {
    final AgonChat? chat = _chat;
    if (chat == null || chat.turn != AgonTurn.working) {
      throw PeopleFacingRefusal(nothingToStopProblem);
    }

    _change(chat, AgonTurn.stopped, chat.messages);
  }

  void failNow(String problem) {
    final AgonChat chat = _chat!;
    _change(chat, AgonTurn.stopped, chat.messages, problem: problem);
  }

  void answerNow(String answer) => _say(answer, AgonTurn.answered);

  void answerAndKeepWorking(String answer) => _say(answer, AgonTurn.working);

  @override
  void leaveChat() {
    _chat = null;
    notifyListeners();
  }

  @override
  Future<Object?> lookUp(AgonAction action) => _lookUp(action);

  @override
  Future<AttachedFile> attachFile(String path) {
    return _chatRepository.attachFile(_agonRunId, path);
  }

  @override
  Future<Uint8List> readPicture(AttachedFile file) {
    return _chatRepository.readPicture(_agonRunId, file);
  }

  @override
  Future<void> openWorkspace(WorkspaceId workspaceId) async {
    await _workspaceRepository.switchWorkspace(workspaceId);
  }

  void _say(String answer, AgonTurn nextTurn) {
    final AgonChat chat = _chat!;
    _change(chat, nextTurn, <ChatMessage>[
      ...chat.messages,
      _write(ChatAuthor.agent, answer),
    ]);
  }

  void _change(
    AgonChat chat,
    AgonTurn turn,
    List<ChatMessage> messages, {
    String? problem,
  }) {
    _chat = AgonChat(
      messages: messages,
      turn: turn,
      choice: chat.choice,
      runsOn: chat.runsOn,
      problem: problem ?? chat.problem,
    );
    notifyListeners();
  }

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

import 'dart:async';

import 'package:agent_orchestration/agon/agon_desktop_text.dart';
import 'package:agent_orchestration/agon/agon_message_settings.dart';
import 'package:agent_orchestration/agon/agon_note.dart';
import 'package:agent_orchestration/agon/agon_reply.dart';
import 'package:agent_orchestration/agon/agon_results_message.dart';
import 'package:agent_orchestration/agon/agon_shown_page.dart';
import 'package:agent_orchestration/agon/agon_stage.dart';
import 'package:agent_orchestration/agon/agon_worker.dart';
import 'package:agent_orchestration/agon/listenable_waiting.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agent_subscription.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/agon_repository.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/desktop/desktop_control.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';

const String _unreadableBlock = 'the block of commands';

typedef _SentMessage = (DateTime, String);

final class AgonSession {
  AgonSession({required AppDependencies dependencies})
    : _dependencies = dependencies;

  final AppDependencies _dependencies;
  late final AgonMessageSettings messageSettings = AgonMessageSettings(
    dependencies: _dependencies,
  );
  final Set<_SentMessage> _unansweredMessages = <_SentMessage>{};
  late AgonWorker _worker;
  AgonPermission _permission = AgonPermission.onlyLooking;
  Future<void>? _following;
  bool _isDisposed = false;

  AgonRepository get _agon => _dependencies.agonRepository;

  TaskRepository get _tasks => _dependencies.taskRepository;

  DesktopControl? get _desktopControl => _dependencies.desktopGate?.control;

  Future<void> sendUserMessage(
    String text, {
    required AppNavigation navigation,
    AgentChoice? choice,
    RunnerTarget? runnerOfNewChat,
  }) async {
    if (_namesAnotherAgent(choice)) {
      _agon.leaveChat();
      await _following;
    }

    final String message = addShownPage(
      message: text,
      route: navigation.currentRoute,
      dependencies: _dependencies,
    );
    _worker = AgonWorker(
      dependencies: _dependencies,
      navigation: navigation,
      stage: _dependencies.agonStage,
      onTaskAgentAsked: _bringBackAnswerInBackground,
    );
    await _send(
      addDesktopCommands(
        message: message,
        chat: _agon.chat,
        desktopControl: _desktopControl,
      ),
      AgonPermission.everything,
      choice: choice,
      runnerOfNewChat: runnerOfNewChat,
    );
  }

  bool _namesAnotherAgent(AgentChoice? choice) {
    final AgentSubscription? openAgent = _agon.chat?.choice?.subscription;
    return choice != null &&
        openAgent != null &&
        choice.subscription != openAgent;
  }

  Future<void> stop() async {
    final AgonStage stage = _dependencies.agonStage;
    if (stage.isCarryingOut) {
      _permission = AgonPermission.onlyLooking;
      stage.stopCarryingOut();
      _desktopControl?.withdrawQuestion();
    } else {
      await _agon.stop();
    }
  }

  void dispose() {
    _isDisposed = true;
    messageSettings.dispose();
  }

  Future<void> _send(
    String text,
    AgonPermission permission, {
    AgentChoice? choice,
    RunnerTarget? runnerOfNewChat,
  }) async {
    final int earlierAnswerCount = _agon.chat?.answers.length ?? 0;
    await _sendToAgon(text, choice: choice, runnerOfNewChat: runnerOfNewChat);
    _permission = permission;
    _following ??= _follow(earlierAnswerCount).whenComplete(_stopFollowing);
  }

  Future<void> _sendToAgon(
    String text, {
    AgentChoice? choice,
    RunnerTarget? runnerOfNewChat,
  }) async {
    final ChatMessage? sent = await _agon.sendMessage(
      text,
      choice: choice,
      runnerOfNewChat: runnerOfNewChat,
    );
    if (sent != null) {
      _unansweredMessages.add((sent.at, text));
    }
  }

  void _stopFollowing() {
    _following = null;
  }

  Future<void> _follow(int earlierAnswerCount) async {
    int handledAnswerCount = earlierAnswerCount;
    while (true) {
      await waitUntil(
        _agon,
        () => _isDisposed || _hasEnded(_agon.chat, handledAnswerCount),
      );
      if (_isDisposed || _agon.chat?.turn != AgonTurn.answered) {
        return;
      }

      await _agon.refreshChat();
      final AgonChat? chat = _agon.chat;
      if (_isDisposed || chat == null) {
        return;
      }

      handledAnswerCount = chat.answers.length;
      final List<AgonResult> results = await _carryOutOwnAnswer(chat);
      final AgonChat? openChat = _agon.chat;
      if (_isDisposed || openChat == null) {
        return;
      }
      if (results.isNotEmpty) {
        await _sendToAgon(
          writeAgonResults(results: results, desktopControl: _desktopControl),
        );
      } else if (openChat.turn != AgonTurn.working) {
        return;
      }
    }
  }

  bool _hasEnded(AgonChat? chat, int earlierAnswerCount) {
    if (chat == null) {
      return true;
    }
    return switch (chat.turn) {
      AgonTurn.working => false,
      AgonTurn.stopped => true,
      AgonTurn.answered => chat.answers.length > earlierAnswerCount,
    };
  }

  Future<List<AgonResult>> _carryOutOwnAnswer(AgonChat chat) async {
    final ChatMessage? asked = chat.latestAnsweredMessage;
    final bool isOwnAnswer =
        asked != null && _unansweredMessages.remove((asked.at, asked.text));
    if (!isOwnAnswer) {
      return const <AgonResult>[];
    }
    return await _carryOut(chat.answers.last);
  }

  Future<List<AgonResult>> _carryOut(String answer) async {
    final List<AgonAction> actions;
    try {
      actions = readAgonActions(answer);
    } on FormatException catch (problem) {
      return <AgonResult>[_refuse(_unreadableBlock, problem.message)];
    }

    final AgonStage stage = _dependencies.agonStage;
    final List<AgonResult> results = <AgonResult>[];
    stage.startCarryingOut();
    try {
      for (final AgonAction action in actions) {
        final AgonResult result = stage.isStopped
            ? _refuse(action.name, stoppedByUserProblem)
            : await _worker.carryOut(action, _permission);
        results.add(result);
        final bool isRefused = result.problem != null && !stage.isStopped;
        if (isRefused || _agon.chat == null) {
          break;
        }
      }
    } finally {
      stage.finishCarryingOut();
    }
    return results;
  }

  AgonResult _refuse(String command, String problem) {
    return AgonResult(
      command: command,
      item: null,
      reply: null,
      problem: problem,
    );
  }

  void _bringBackAnswerInBackground(
    Task task,
    RunId runId,
    int earlierAnswerCount,
  ) {
    unawaited(_bringBackAnswer(task, runId, earlierAnswerCount));
  }

  Future<void> _bringBackAnswer(
    Task task,
    RunId runId,
    int earlierAnswerCount,
  ) async {
    _tasks.watchRun(runId);
    try {
      await waitUntil(
        _tasks,
        () =>
            _isDisposed || _hasEnded(_findTaskChat(runId), earlierAnswerCount),
      );
    } finally {
      _tasks.stopWatchingRun(runId);
    }
    while (_following != null) {
      await _following;
    }

    final AgonChat? taskChat = _findTaskChat(runId);
    final bool isAnswered =
        taskChat != null && taskChat.turn == AgonTurn.answered;
    if (_isDisposed || _agon.chat == null || !isAnswered) {
      return;
    }

    final TaskAnswerNote note = TaskAnswerNote(
      taskTitle: task.title,
      answer: taskChat.answers.last,
    );
    await _send(writeAgonNote(note), AgonPermission.onlyLooking);
  }

  AgonChat? _findTaskChat(RunId runId) {
    try {
      return readTaskChat(_tasks.findRun(runId));
    } on RecordNotFound {
      return null;
    }
  }
}

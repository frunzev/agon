import 'dart:async';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_answer_work.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_desktop_text.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_settings.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_restart_report.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_results_message.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_shown_page.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_task_answer.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_worker.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/listenable_waiting.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/sandboxed_agon.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/agon_progress.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/data/server_waiting.dart';
import 'package:agent_orchestration/shared/data/work_in_order.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';

typedef _Question = ({
  ChatMessage message,
  AppNavigation navigation,
  AgonPermission permission,
  int stopCount,
});

typedef _AnswerWork = FutureOr<List<AgonResult>> Function(
  _Question question,
  AgonExchange exchange,
);

final class AgonSession {
  AgonSession({required AppDependencies dependencies})
    : _dependencies = dependencies;

  final AppDependencies _dependencies;
  late final AgonMessageSettings messageSettings = AgonMessageSettings(
    dependencies: _dependencies,
  );
  late final MessageFiles messageFiles = MessageFiles(
    attachFile: _agon.attachFile,
  );
  final WorkInOrder _answerWork = WorkInOrder();
  AgonPermission _permission = AgonPermission.onlyLooking;
  int _stopCount = 0;
  bool _isDisposed = false;

  AgonRepository get _agon => _dependencies.agonRepository;

  DesktopControl? get _desktopControl => _dependencies.desktopGate?.control;

  DeviceId get _thisDevice =>
      _dependencies.deviceRepository.currentDevice().id;

  Future<void> sendUserMessage(
    String text, {
    required AppNavigation navigation,
    AgentChoice? choice,
    RunnerTarget? runnerOfNewChat,
  }) async {
    if (_namesAnotherAgent(choice)) {
      _agon.leaveChat();
    }

    final String message = addShownPage(
      message: text,
      route: navigation.currentRoute,
      dependencies: _dependencies,
    );
    final int earlierStopCount = _stopCount;
    final ChatMessage? sent = await _agon.sendMessage(
      addDesktopCommands(
        message: message,
        chat: _agon.chat,
        desktopControl: _desktopControl,
      ),
      choice: choice,
      runnerOfNewChat: runnerOfNewChat,
    );
    if (earlierStopCount == _stopCount) {
      _permission = AgonPermission.everything;
    }
    _followInBackground(sent, navigation, _carryOut);
  }

  Future<void> reportAfterRestart(AppNavigation navigation) async {
    final AgonChat? chat = _agon.chat;
    final AgonProgress? progress = await _dependencies.agonProgressStore
        .readProgress();
    if (chat == null) {
      return;
    }

    final List<ChatMessage> cutOffQuestions = listCutOffQuestions(
      chat: chat,
      progress: progress,
      writtenOn: _thisDevice,
    );
    for (final ChatMessage message in cutOffQuestions) {
      _followInBackground(
        message,
        navigation,
        (_Question _, AgonExchange exchange) => reportCutOffAnswer(
          exchange: exchange,
          progress: progress,
          dependencies: _dependencies,
        ),
      );
    }
  }

  bool _namesAnotherAgent(AgentChoice? choice) {
    final AgentSubscription? openAgent = _agon.chat?.choice?.subscription;
    return choice != null &&
        openAgent != null &&
        choice.subscription != openAgent;
  }

  Future<void> stop() async {
    _permission = AgonPermission.onlyLooking;
    _stopCount += 1;

    final AgonStage stage = _dependencies.agonStage;
    if (stage.isCarryingOut) {
      stage.stopCarryingOut();
      _desktopControl?.withdrawQuestion();
    } else {
      await _agon.stop();
    }
  }

  void dispose() {
    _isDisposed = true;
    messageSettings.dispose();
    messageFiles.dispose();
  }

  void _followInBackground(
    ChatMessage? sent,
    AppNavigation navigation,
    _AnswerWork work,
  ) {
    if (sent == null) {
      return;
    }

    final _Question question = (
      message: sent,
      navigation: navigation,
      permission: _permission,
      stopCount: _stopCount,
    );
    unawaited(_answerWork.run(() => _follow(question, work)));
  }

  Future<void> _follow(_Question question, _AnswerWork work) async {
    final AgonExchange? exchange = await _waitForAnswer(question.message);
    if (_isDisposed ||
        exchange == null ||
        exchange.turn != AgonTurn.answered) {
      return;
    }

    final List<AgonResult> results = await work(question, exchange);
    if (results.isEmpty) {
      return;
    }

    final ChatMessage? sent = await askUntilServerAnswers<ChatMessage?>(
      () => _sendResultsOnce(question.message, results),
      isUnwanted: () => _isLeft(question.message),
    );
    _followInBackground(sent, question.navigation, _carryOut);
  }

  Future<ChatMessage?> _sendResultsOnce(
    ChatMessage question,
    List<AgonResult> results,
  ) async {
    await _agon.refreshChat();
    if (_isLeft(question)) {
      return null;
    }

    final String note = writeAgonResults(
      results: isAgonKeptAway(_dependencies)
          ? results.map(hideResultFacts).toList()
          : results,
      askedAt: question.at,
      desktopControl: _desktopControl,
      writtenOn: _thisDevice,
    );
    return _agon.chat?.findLaterMessage(note, after: question) ??
        await _agon.sendMessage(note);
  }

  bool _isLeft(ChatMessage question) {
    return _isDisposed || _findExchange(question) == null;
  }

  Future<AgonExchange?> _waitForAnswer(ChatMessage question) async {
    while (true) {
      await waitUntil(
        _agon,
        () => _isDisposed || _findExchange(question)?.turn != AgonTurn.working,
      );
      await askUntilServerAnswers(
        _agon.refreshChat,
        isUnwanted: () => _isDisposed || _agon.chat == null,
      );

      final AgonExchange? exchange = _findExchange(question);
      if (_isDisposed || exchange?.turn != AgonTurn.working) {
        return exchange;
      }
    }
  }

  AgonExchange? _findExchange(ChatMessage question) {
    return _agon.chat?.findExchange(question);
  }

  Future<List<AgonResult>> _carryOut(
    _Question question,
    AgonExchange exchange,
  ) async {
    if (question.stopCount != _stopCount) {
      return refuseStoppedAnswer(exchange);
    }

    final AgonWorker worker = AgonWorker(
      dependencies: _dependencies,
      navigation: question.navigation,
      stage: _dependencies.agonStage,
      onTaskAgentAsked: (Task task, RunId runId, int earlierAnswerCount) =>
          unawaited(
            _bringBackAnswer(
              task,
              runId,
              earlierAnswerCount,
              question.navigation,
            ),
          ),
    );
    return await carryOutAnswer(
      exchange: exchange,
      dependencies: _dependencies,
      carryOut: (AgonAction action) =>
          worker.carryOut(action, question.permission),
    );
  }

  Future<void> _bringBackAnswer(
    Task task,
    RunId runId,
    int earlierAnswerCount,
    AppNavigation navigation,
  ) async {
    final String? answer = await waitForTaskAnswer(
      runId: runId,
      earlierAnswerCount: earlierAnswerCount,
      taskRepository: _dependencies.taskRepository,
      isUnwanted: () => _isDisposed,
    );
    await _answerWork.waitUntilIdle();
    if (_isDisposed || _agon.chat == null || answer == null) {
      return;
    }

    final TaskAnswerNote note = TaskAnswerNote(
      taskTitle: task.title,
      answer: answer,
    );
    final ChatMessage? sent = await _agon.sendMessage(
      writeAgonNote(
        isAgonKeptAway(_dependencies) ? hideAnswerFacts(note) : note,
        writtenOn: _thisDevice,
      ),
    );
    _permission = AgonPermission.onlyLooking;
    _followInBackground(sent, navigation, _carryOut);
  }
}

import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum StepStatus implements WireNamed {
  waiting('waiting'),
  running('running'),
  waitingForApproval('waiting_for_approval'),
  waitingForPerson('waiting_for_person'),
  done('done'),
  failed('failed'),
  skipped('skipped');

  StepStatus(this.wireName);

  @override
  final String wireName;

  static StepStatus decode(Object? json) => decodeWireName(values, json);
}

final class EarlierRound {
  const EarlierRound({
    required this.status,
    required this.startedAt,
    required this.finishedAt,
    required this.result,
    required this.outcome,
  });

  final StepStatus status;
  final DateTime? startedAt;
  final DateTime? finishedAt;
  final String? result;
  final String? outcome;
}

final class RunStep {
  RunStep({
    required this.name,
    required this.agentId,
    required this.runner,
    required this.status,
    required this.startedAt,
    required this.finishedAt,
    required this.result,
    required this.outcome,
    required this.loopSource,
    required List<EarlierRound> earlierRounds,
    List<String> slashCommands = const <String>[],
  }) : earlierRounds = List<EarlierRound>.unmodifiable(earlierRounds),
       slashCommands = List<String>.unmodifiable(slashCommands);

  final String name;
  final WorkflowAgentId? agentId;
  final DeviceId? runner;
  final StepStatus status;
  final DateTime? startedAt;
  final DateTime? finishedAt;
  final String? result;
  final String? outcome;
  final String? loopSource;
  final List<EarlierRound> earlierRounds;
  final List<String> slashCommands;

  RunStep withSlashCommands(List<String> nextCommands) {
    return RunStep(
      name: name,
      agentId: agentId,
      runner: runner,
      status: status,
      startedAt: startedAt,
      finishedAt: finishedAt,
      result: result,
      outcome: outcome,
      loopSource: loopSource,
      earlierRounds: earlierRounds,
      slashCommands: nextCommands,
    );
  }
}

final class RunNote {
  const RunNote({required this.at, required this.text});

  final DateTime at;
  final String text;
}

enum RunStatus implements WireNamed {
  queued('queued'),
  running('running'),
  waitingForApproval('waiting_for_approval'),
  failed('failed'),
  cancelled('cancelled'),
  done('done');

  RunStatus(this.wireName);

  @override
  final String wireName;

  static RunStatus decode(Object? json) => decodeWireName(values, json);
}

final class LogLine {
  const LogLine({
    required this.at,
    required this.stepName,
    required this.text,
    required this.isError,
    required this.toolActivity,
  });

  final DateTime at;
  final String stepName;
  final String text;
  final bool isError;
  final ToolActivity? toolActivity;
}

enum ChatAuthor implements WireNamed {
  you('you'),
  agent('agent'),
  tool('tool');

  ChatAuthor(this.wireName);

  @override
  final String wireName;

  static ChatAuthor decode(Object? json) => decodeWireName(values, json);
}

final class ChatMessage {
  const ChatMessage({
    required this.at,
    required this.author,
    required this.text,
    required this.isError,
    required this.waitingToSend,
    this.choice,
    this.forStep,
    this.readAt,
  });

  final DateTime at;
  final ChatAuthor author;
  final String text;
  final bool isError;
  final bool waitingToSend;
  final AgentChoice? choice;
  final String? forStep;
  final DateTime? readAt;

  ChatMessage withReadAt(DateTime moment) {
    return ChatMessage(
      at: at,
      author: author,
      text: text,
      isError: isError,
      waitingToSend: waitingToSend,
      choice: choice,
      forStep: forStep,
      readAt: moment,
    );
  }
}

final class RunFailure {
  const RunFailure({
    required this.stepName,
    required this.runner,
    required this.reason,
    required this.retryRunsOnSameRunner,
  });

  final String stepName;
  final DeviceId? runner;
  final String reason;
  final bool retryRunsOnSameRunner;
}

final class Run {
  Run({
    required this.id,
    required this.taskId,
    required this.number,
    required this.status,
    required List<RunStep> steps,
    required List<LogLine> log,
    required List<ChatMessage> chat,
    required this.failure,
    required this.link,
    required this.linkLostAt,
    required this.agentSession,
    required this.worktreeBranch,
    required this.startedBy,
    required this.startedAt,
    required this.finishedAt,
    required List<RunNote> notes,
  }) : steps = List<RunStep>.unmodifiable(steps),
       log = List<LogLine>.unmodifiable(log),
       chat = List<ChatMessage>.unmodifiable(chat),
       notes = List<RunNote>.unmodifiable(notes);

  final RunId id;
  final TaskId taskId;
  final int number;
  final RunStatus status;
  final List<RunStep> steps;
  final List<LogLine> log;
  final List<ChatMessage> chat;
  final RunFailure? failure;
  final RunnerLink link;
  final DateTime? linkLostAt;
  final String? agentSession;
  final String? worktreeBranch;
  final DeviceId startedBy;
  final DateTime startedAt;
  final DateTime? finishedAt;
  final List<RunNote> notes;

  Run withProgress({
    required RunStatus nextStatus,
    required List<RunStep> nextSteps,
    required DateTime? nextFinishedAt,
  }) {
    return Run(
      id: id,
      taskId: taskId,
      number: number,
      status: nextStatus,
      steps: nextSteps,
      log: log,
      chat: chat,
      failure: failure,
      link: link,
      linkLostAt: linkLostAt,
      agentSession: agentSession,
      worktreeBranch: worktreeBranch,
      startedBy: startedBy,
      startedAt: startedAt,
      finishedAt: nextFinishedAt,
      notes: notes,
    );
  }

  Run withLog(List<LogLine> nextLog) {
    return Run(
      id: id,
      taskId: taskId,
      number: number,
      status: status,
      steps: steps,
      log: nextLog,
      chat: chat,
      failure: failure,
      link: link,
      linkLostAt: linkLostAt,
      agentSession: agentSession,
      worktreeBranch: worktreeBranch,
      startedBy: startedBy,
      startedAt: startedAt,
      finishedAt: finishedAt,
      notes: notes,
    );
  }

  Run withFailure(RunFailure? nextFailure) {
    return Run(
      id: id,
      taskId: taskId,
      number: number,
      status: status,
      steps: steps,
      log: log,
      chat: chat,
      failure: nextFailure,
      link: link,
      linkLostAt: linkLostAt,
      agentSession: agentSession,
      worktreeBranch: worktreeBranch,
      startedBy: startedBy,
      startedAt: startedAt,
      finishedAt: finishedAt,
      notes: notes,
    );
  }
}

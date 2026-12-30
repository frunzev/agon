import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_step_progress.dart';

import 'run_step_status_change.dart';

RunStep placeStepOnRunner(RunStep step, DeviceId? runner) {
  return RunStep(
    name: step.name,
    agentId: step.agentId,
    runner: runner,
    status: step.status,
    startedAt: step.startedAt,
    finishedAt: step.finishedAt,
    result: step.result,
    outcome: step.outcome,
    loopSource: step.loopSource,
    earlierRounds: step.earlierRounds,
  );
}

RunStep rescheduleStep({
  required RunStep template,
  required StepStatus status,
  required DateTime? startedAt,
  required DateTime? finishedAt,
}) {
  return RunStep(
    name: template.name,
    agentId: template.agentId,
    runner: template.runner,
    status: status,
    startedAt: startedAt,
    finishedAt: finishedAt,
    result: template.result,
    outcome: template.outcome,
    loopSource: template.loopSource,
    earlierRounds: template.earlierRounds,
  );
}

Run waitForNextStep(
  Run run, {
  required int doneCount,
  required DeviceId? runner,
}) {
  final List<RunStep> steps = <RunStep>[
    for (final RunStep step in run.steps.take(doneCount))
      step.withStatus(StepStatus.done),
  ];
  for (final RunStep step in run.steps.skip(doneCount)) {
    final RunStep waiting = rescheduleStep(
      template: step,
      status: StepStatus.waiting,
      startedAt: null,
      finishedAt: null,
    );
    steps.add(placeStepOnRunner(waiting, runner));
  }
  return run.withProgress(
    nextStatus: deriveRunStatus(steps),
    nextSteps: steps,
    nextFinishedAt: null,
  );
}

Run copyRunWith(
  Run run, {
  required RunId id,
  required TaskId taskId,
  required int number,
  required RunStatus status,
  required List<RunStep> steps,
  required List<LogLine> log,
  required List<ChatMessage> chat,
  String? worktreeBranch,
  RunFailure? failure,
  List<RunNote>? notes,
}) {
  return Run(
    id: id,
    taskId: taskId,
    number: number,
    status: status,
    steps: steps,
    log: log,
    chat: chat,
    failure: failure ?? run.failure,
    link: run.link,
    linkLostAt: run.linkLostAt,
    agentSession: run.agentSession,
    worktreeBranch: worktreeBranch ?? run.worktreeBranch,
    startedBy: run.startedBy,
    startedAt: run.startedAt,
    finishedAt: run.finishedAt,
    notes: notes ?? run.notes,
  );
}

Run copyRunWithLog(Run run, List<LogLine> log) {
  return copyRunWith(
    run,
    id: run.id,
    taskId: run.taskId,
    number: run.number,
    status: run.status,
    steps: run.steps,
    log: log,
    chat: run.chat,
  );
}

Run copyRunWithChat(Run run, List<ChatMessage> chat) {
  return copyRunWith(
    run,
    id: run.id,
    taskId: run.taskId,
    number: run.number,
    status: run.status,
    steps: run.steps,
    log: run.log,
    chat: chat,
  );
}

Run copyRunWithFailure(Run run, RunFailure failure) {
  return copyRunWith(
    run,
    id: run.id,
    taskId: run.taskId,
    number: run.number,
    status: run.status,
    steps: run.steps,
    log: run.log,
    chat: run.chat,
    failure: failure,
  );
}

Run copyRunWithNotes(Run run, List<RunNote> notes) {
  return copyRunWith(
    run,
    id: run.id,
    taskId: run.taskId,
    number: run.number,
    status: run.status,
    steps: run.steps,
    log: run.log,
    chat: run.chat,
    notes: notes,
  );
}

Run copyRunOnBranch(Run run, String branch) {
  return copyRunWith(
    run,
    id: run.id,
    taskId: run.taskId,
    number: run.number,
    status: run.status,
    steps: run.steps,
    log: run.log,
    chat: run.chat,
    worktreeBranch: branch,
  );
}

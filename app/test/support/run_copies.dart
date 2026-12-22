import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';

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

Run copyRunWith(
  Run run, {
  required RunId id,
  required TaskId taskId,
  required int number,
  required RunStatus status,
  required List<RunStep> steps,
}) {
  return Run(
    id: id,
    taskId: taskId,
    number: number,
    status: status,
    steps: steps,
    log: run.log,
    chat: run.chat,
    failure: run.failure,
    link: run.link,
    linkLostAt: run.linkLostAt,
    agentSession: run.agentSession,
    worktreeBranch: run.worktreeBranch,
    startedBy: run.startedBy,
    startedAt: run.startedAt,
    finishedAt: run.finishedAt,
    notes: run.notes,
  );
}

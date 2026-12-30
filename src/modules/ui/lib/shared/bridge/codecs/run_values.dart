import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_chat_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_round_values.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

export 'package:agent_orchestration/shared/data/models/run.dart'
    show Run, RunFailure, RunStatus, RunStep, StepStatus;

RunStep decodeRunStep(Object? json) {
  final JsonObject fields = decodeObject(json);
  final String name = readField(fields, 'name', decodeText);
  final WorkflowAgentId? agentId = readOptionalField(
    fields,
    'agent_id',
    decodeWorkflowAgentId,
  );
  final DeviceId? runner = readOptionalField(fields, 'runner', decodeDeviceId);
  final EarlierRound currentRound = decodeEarlierRound(fields);

  return RunStep(
    name: name,
    agentId: agentId,
    runner: runner,
    status: currentRound.status,
    startedAt: currentRound.startedAt,
    finishedAt: currentRound.finishedAt,
    result: currentRound.result,
    outcome: currentRound.outcome,
    loopSource: readOptionalField(fields, 'loop_source', decodeText),
    earlierRounds: readListFieldWhenPresent(
      fields,
      'earlier_rounds',
      decodeEarlierRound,
    ),
    slashCommands: readListFieldWhenPresent(
      fields,
      'slash_commands',
      decodeText,
    ),
  );
}

JsonObject encodeRunStep(RunStep step) {
  return <String, Object?>{
    'name': step.name,
    'agent_id': step.agentId?.value,
    'runner': step.runner?.value,
    'status': step.status.wireName,
    'started_at': encodeOptionalMoment(step.startedAt),
    'finished_at': encodeOptionalMoment(step.finishedAt),
    'result': step.result,
    'outcome': step.outcome,
    'loop_source': step.loopSource,
    'earlier_rounds': encodeEach(step.earlierRounds, encodeEarlierRound),
    'slash_commands': step.slashCommands,
  };
}

RunFailure decodeRunFailure(Object? json) {
  final JsonObject fields = decodeObject(json);
  return RunFailure(
    stepName: readField(fields, 'step_name', decodeText),
    runner: readOptionalField(fields, 'runner', decodeDeviceId),
    reason: readField(fields, 'reason', decodeText),
    retryRunsOnSameRunner: readField(
      fields,
      'retry_runs_on_same_runner',
      decodeFlag,
    ),
  );
}

JsonObject encodeRunFailure(RunFailure failure) {
  return <String, Object?>{
    'step_name': failure.stepName,
    'runner': failure.runner?.value,
    'reason': failure.reason,
    'retry_runs_on_same_runner': failure.retryRunsOnSameRunner,
  };
}

Run decodeRun(Object? json) {
  final JsonObject fields = decodeObject(json);
  return Run(
    id: readField(fields, 'id', decodeRunId),
    taskId: readField(fields, 'task_id', decodeTaskId),
    number: readField(fields, 'number', decodeCount),
    status: readField(fields, 'status', RunStatus.decode),
    steps: readListField(fields, 'steps', decodeRunStep),
    log: readListField(fields, 'log', decodeLogLine),
    chat: readListField(fields, 'chat', decodeChatMessage),
    failure: readOptionalField(fields, 'failure', decodeRunFailure),
    link: readField(fields, 'link', RunnerLink.decode),
    linkLostAt: readOptionalField(fields, 'link_lost_at', decodeMoment),
    agentSession: readOptionalField(fields, 'agent_session', decodeText),
    worktreeBranch: readOptionalField(fields, 'worktree_branch', decodeText),
    startedBy: readField(fields, 'started_by', decodeDeviceId),
    startedAt: readField(fields, 'started_at', decodeMoment),
    finishedAt: readOptionalField(fields, 'finished_at', decodeMoment),
    notes: readListFieldWhenPresent(fields, 'notes', decodeRunNote),
  );
}

JsonObject encodeRun(Run run) {
  final RunFailure? failure = run.failure;
  return <String, Object?>{
    'id': run.id.value,
    'task_id': run.taskId.value,
    'number': run.number,
    'status': run.status.wireName,
    'steps': encodeEach(run.steps, encodeRunStep),
    'log': encodeEach(run.log, encodeLogLine),
    'chat': encodeEach(run.chat, encodeChatMessage),
    'failure': failure == null ? null : encodeRunFailure(failure),
    'link': run.link.wireName,
    'link_lost_at': encodeOptionalMoment(run.linkLostAt),
    'agent_session': run.agentSession,
    'worktree_branch': run.worktreeBranch,
    'started_by': run.startedBy.value,
    'started_at': encodeMoment(run.startedAt),
    'finished_at': encodeOptionalMoment(run.finishedAt),
    'notes': encodeEach(run.notes, encodeRunNote),
  };
}

import 'package:agent_orchestration/shared/data/models/run.dart';

import 'live_run_views.dart';

ShownRecord describeWholeStep(RunStep step) {
  return <Object?>[step.status, ...describeStepBesidesStatus(step)];
}

ShownRecord describeRunNote(RunNote note) => <Object?>[note.at, note.text];

ShownRecord describeRunFailure(RunFailure failure) {
  return <Object?>[
    failure.stepName,
    failure.runner,
    failure.reason,
    failure.retryRunsOnSameRunner,
  ];
}

ShownRecord describeRunBesidesLink(Run run) {
  final RunFailure? failure = run.failure;
  return <Object?>[
    run.id,
    run.taskId,
    run.number,
    run.status,
    <ShownRecord>[
      for (final RunStep step in run.steps) describeWholeStep(step),
    ],
    describeLog(run.log),
    describeChat(run.chat),
    if (failure == null) null else describeRunFailure(failure),
    run.agentSession,
    run.worktreeBranch,
    run.startedBy,
    run.startedAt,
    run.finishedAt,
    <ShownRecord>[for (final RunNote note in run.notes) describeRunNote(note)],
  ];
}

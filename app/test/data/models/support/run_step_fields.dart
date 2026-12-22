import 'package:agent_orchestration/data/models/run.dart';

List<Object?> describeStepWithoutRounds(RunStep step) {
  return <Object?>[
    step.name,
    step.agentId,
    step.runner,
    step.status,
    step.startedAt,
    step.finishedAt,
    step.result,
    step.outcome,
    step.loopSource,
  ];
}

import 'package:agent_orchestration/shared/data/models/run.dart';

extension RunStepStatusChange on RunStep {
  RunStep withStatus(StepStatus nextStatus) {
    return RunStep(
      name: name,
      agentId: agentId,
      runner: runner,
      status: nextStatus,
      startedAt: startedAt,
      finishedAt: finishedAt,
      result: result,
      outcome: outcome,
      loopSource: loopSource,
      earlierRounds: earlierRounds,
    );
  }
}

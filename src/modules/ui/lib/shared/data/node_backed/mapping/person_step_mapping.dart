import 'package:agent_orchestration/shared/bridge/codecs/person_step_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/person_step.dart';

OpenPersonStep mapOpenPersonStepFromNode(node.OpenPersonStep openStep) {
  return OpenPersonStep(
    runId: openStep.runId,
    stepName: openStep.stepName,
    question: openStep.question,
    choices: openStep.choices,
    askedAt: openStep.askedAt,
  );
}

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

WorkflowAgent? findRunStepAgent({
  required RunStep step,
  required Workflow? workflow,
}) {
  final WorkflowAgentId? agentId = step.agentId;
  if (agentId == null || workflow == null) {
    return null;
  }
  return workflow.findAgentIfPresent(agentId);
}

RunnerTarget findStepTarget({
  required RunStep step,
  required Task task,
  required Workflow? workflow,
}) {
  final WorkflowAgent? agent = findRunStepAgent(
    step: step,
    workflow: workflow,
  );
  return agent?.runsOn ?? task.runsOn;
}

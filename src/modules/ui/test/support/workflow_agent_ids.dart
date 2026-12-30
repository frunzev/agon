import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

WorkflowAgent replaceAgentId(WorkflowAgent agent, WorkflowAgentId agentId) {
  return WorkflowAgent(
    id: agentId,
    name: agent.name,
    stepKind: agent.stepKind,
    kind: agent.kind,
    task: agent.task,
    runsOn: agent.runsOn,
    skills: agent.skills,
    usesAutomaticSkills: agent.usesAutomaticSkills,
    approvalPolicy: agent.approvalPolicy,
    position: agent.position,
  );
}

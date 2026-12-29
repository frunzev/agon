import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

TaskDraft buildSmallTaskDraft({
  required ProjectId projectId,
  required String title,
}) {
  return TaskDraft(
    title: title,
    details: 'Keep it small.',
    projectId: projectId,
    doer: const OneAgentDoer(AgentKind.claudeCode),
    runsOn: const AnyFreeRunner(),
    agentPlace: AgentPlace.localProcess,
    skills: const <SkillId>[],
    usesAutomaticSkills: false,
    approvalPolicy: ApprovalPolicy.askBeforeRiskyActions,
  );
}

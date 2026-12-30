import 'package:agent_orchestration/shared/bridge/commands/task_commands.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';

TaskArguments mapTaskDraftToNode({
  required TaskDraft draft,
  required WorkspaceId workspaceId,
}) {
  return TaskArguments(
    workspaceId: workspaceId,
    projectId: draft.projectId,
    title: draft.title,
    details: draft.details,
    doer: draft.doer,
    runsOn: draft.runsOn,
    agentPlace: draft.agentPlace,
    skills: draft.skills,
    usesAutomaticSkills: draft.usesAutomaticSkills,
    approvalPolicy: draft.approvalPolicy,
  );
}

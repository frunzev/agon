import 'package:agent_orchestration/shared/data/models/task.dart';

TaskDraft replaceDraftDoer(TaskDraft draft, TaskDoer doer) {
  return TaskDraft(
    title: draft.title,
    details: draft.details,
    projectId: draft.projectId,
    doer: doer,
    runsOn: draft.runsOn,
    agentPlace: draft.agentPlace,
    skills: draft.skills,
    usesAutomaticSkills: draft.usesAutomaticSkills,
    approvalPolicy: draft.approvalPolicy,
  );
}

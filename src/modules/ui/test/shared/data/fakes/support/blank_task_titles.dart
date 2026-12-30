import 'package:agent_orchestration/shared/data/models/task.dart';

TaskDraft replaceDraftTitle(TaskDraft draft, String title) {
  return TaskDraft(
    title: title,
    details: draft.details,
    projectId: draft.projectId,
    doer: draft.doer,
    runsOn: draft.runsOn,
    agentPlace: draft.agentPlace,
    skills: draft.skills,
    usesAutomaticSkills: draft.usesAutomaticSkills,
    approvalPolicy: draft.approvalPolicy,
  );
}

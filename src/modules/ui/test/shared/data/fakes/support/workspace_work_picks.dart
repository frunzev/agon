import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';

import 'workspace_work_rig.dart';

List<ProjectId> listCurrentWorkProjectIds(WorkspaceWorkRig rig) {
  final WorkspaceId current = rig.workspaces.currentWorkspace().id;
  return <ProjectId>[
    for (final Project project in rig.projects)
      if (project.workspaceId == current) project.id,
  ];
}

TaskDraft randomWorkDraftIn(
  Random random,
  WorkspaceWorkRig rig,
  ProjectId projectId,
) {
  final TaskDraft draft = randomWorkDraft(random, rig.projects);
  return TaskDraft(
    title: draft.title,
    details: draft.details,
    projectId: projectId,
    doer: draft.doer,
    runsOn: draft.runsOn,
    agentPlace: draft.agentPlace,
    skills: draft.skills,
    usesAutomaticSkills: draft.usesAutomaticSkills,
    approvalPolicy: draft.approvalPolicy,
  );
}

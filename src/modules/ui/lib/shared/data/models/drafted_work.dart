import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';

final class DraftedWork {
  DraftedWork({
    required this.title,
    required this.details,
    required this.projectId,
    required this.doer,
    required this.runsOn,
    required this.agentPlace,
    required List<SkillId> skills,
    required this.usesAutomaticSkills,
    required this.approvalPolicy,
    required this.schedule,
  }) : skills = List<SkillId>.unmodifiable(skills);

  final String title;
  final String details;
  final ProjectId? projectId;
  final TaskDoer doer;
  final RunnerTarget runsOn;
  final AgentPlace agentPlace;
  final List<SkillId> skills;
  final bool usesAutomaticSkills;
  final ApprovalPolicy? approvalPolicy;
  final Schedule? schedule;

  TaskDraft toTaskDraft() {
    final ProjectId? chosenProjectId = projectId;
    if (chosenProjectId == null) {
      throw PeopleFacingRefusal('The draft of $title has no project');
    }

    return TaskDraft(
      title: title,
      details: details,
      projectId: chosenProjectId,
      doer: doer,
      runsOn: runsOn,
      agentPlace: agentPlace,
      skills: skills,
      usesAutomaticSkills: usesAutomaticSkills,
      approvalPolicy: approvalPolicy,
    );
  }
}

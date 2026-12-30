import 'dart:math';

import 'package:agent_orchestration/features/agents/edit_skills/skill_text.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

import '../../../../support/changed_workflows.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/random_scope_catalogs.dart';
import '../../../../support/random_workflows.dart';
import '../../../../support/sample_records.dart';

const int largestRandomTaskCount = 6;
const int _largestWorkflowCount = 4;
const int _largestTaskNumber = 1 << 30;

typedef SkillUsersScene = ({
  SkillId skillId,
  List<Workflow> workflows,
  List<Task> jobs,
  List<Task> tasks,
});

Task buildTaskWithSkills(Random random, List<SkillId> skills) {
  final TaskDraft draft = randomTaskDraft(random);
  return Task.fromDraft(
    id: TaskId('task-${random.nextInt(_largestTaskNumber)}'),
    draft: TaskDraft(
      title: draft.title,
      details: draft.details,
      projectId: draft.projectId,
      doer: draft.doer,
      runsOn: draft.runsOn,
      agentPlace: draft.agentPlace,
      skills: skills,
      usesAutomaticSkills: draft.usesAutomaticSkills,
      approvalPolicy: draft.approvalPolicy,
    ),
    schedule: null,
    status: pickOne(random, TaskStatus.values),
    createdAt: randomUtcMoment(random),
  );
}

List<Task> randomTasksWithSkills(Random random) {
  final int taskCount = random.nextInt(largestRandomTaskCount);
  return <Task>[
    for (int i = 0; i < taskCount; i += 1)
      buildTaskWithSkills(random, randomTaskDraft(random).skills),
  ];
}

List<Workflow> randomNamedWorkflows(Random random) {
  final int workflowCount = random.nextInt(_largestWorkflowCount);
  return <Workflow>[
    for (int i = 0; i < workflowCount; i += 1)
      randomAcyclicWorkflow(random)
          .withName(randomUniqueHostileName(random, i)),
  ];
}

SkillUsersScene randomSkillUsersScene(Random random) {
  final SkillId skillId = pickOne(random, sampleSkillIds);
  final List<Workflow> workflows = randomNamedWorkflows(random);
  final List<Task> jobs = randomTasksWithSkills(random);
  final List<Task> tasks = randomTasksWithSkills(random);
  return (skillId: skillId, workflows: workflows, jobs: jobs, tasks: tasks);
}

String describeSceneUsers(SkillUsersScene scene) {
  return describeSkillUsers(
    skillId: scene.skillId,
    workflows: scene.workflows,
    jobs: scene.jobs,
    tasks: scene.tasks,
  );
}

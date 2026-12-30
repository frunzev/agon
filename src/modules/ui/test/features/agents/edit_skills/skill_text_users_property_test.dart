import 'dart:math';

import 'package:agent_orchestration/features/agents/edit_skills/skill_text.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/changed_workflows.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_workflows.dart';
import '../../../support/sample_records.dart';
import 'support/skill_users_scenes.dart';

const String _unusedLabel = 'Not used yet';

bool _usesSkill(Workflow workflow, SkillId skillId) {
  for (final WorkflowAgent agent in workflow.agents) {
    if (agent.skills.contains(skillId)) {
      return true;
    }
  }
  return false;
}

int _countUsing(List<Task> tasks, SkillId skillId) {
  int count = 0;
  for (final Task task in tasks) {
    if (task.skills.contains(skillId)) {
      count += 1;
    }
  }
  return count;
}

String _expectedUsers({
  required SkillId skillId,
  required List<Workflow> workflows,
  required List<Task> jobs,
  required List<Task> tasks,
}) {
  final int jobCount = _countUsing(jobs, skillId);
  final int taskCount = _countUsing(tasks, skillId);
  final List<String> parts = <String>[
    for (final Workflow workflow in workflows)
      if (_usesSkill(workflow, skillId)) workflow.name,
    if (jobCount == 1) '1 job',
    if (jobCount > 1) '$jobCount jobs',
    if (taskCount == 1) '1 task',
    if (taskCount > 1) '$taskCount tasks',
  ];
  return parts.isEmpty ? _unusedLabel : parts.join(', ');
}

void main() {
  test('test_count_tasks_using_property_singular_only_for_one', () {
    final Random random = seededRandom(94311);

    for (int count = 0; count < largestRandomTaskCount * 2; count += 1) {
      final SkillId skillId = pickOne(random, sampleSkillIds);
      final List<Task> jobs = <Task>[
        for (int i = 0; i < count; i += 1)
          buildTaskWithSkills(random, <SkillId>[skillId]),
      ];

      final String users = describeSkillUsers(
        skillId: skillId,
        workflows: const <Workflow>[],
        jobs: jobs,
        tasks: const <Task>[],
      );

      expect(users, switch (count) {
        0 => _unusedLabel,
        1 => '1 job',
        _ => '$count jobs',
      });
    }
  });

  test('test_count_tasks_using_property_repeated_skill_counts_once', () {
    final Random random = seededRandom(94312);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SkillId skillId = pickOne(random, sampleSkillIds);
      final int repeats = 1 + random.nextInt(4);
      final Task task = buildTaskWithSkills(random, <SkillId>[
        for (int j = 0; j < repeats; j += 1) skillId,
      ]);

      expect(
        describeSkillUsers(
          skillId: skillId,
          workflows: const <Workflow>[],
          jobs: const <Task>[],
          tasks: <Task>[task],
        ),
        '1 task',
      );
    }
  });

  test('test_count_tasks_using_property_unrelated_work_changes_nothing', () {
    final Random random = seededRandom(94313);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SkillUsersScene scene = randomSkillUsersScene(random);
      final List<SkillId> otherSkills = <SkillId>[
        for (final SkillId candidate in sampleSkillIds)
          if (candidate != scene.skillId) candidate,
      ];
      final Task unrelated = buildTaskWithSkills(random, otherSkills);

      final String before = describeSceneUsers(scene);
      final String after = describeSkillUsers(
        skillId: scene.skillId,
        workflows: scene.workflows,
        jobs: <Task>[...scene.jobs, unrelated],
        tasks: <Task>[unrelated, ...scene.tasks],
      );

      expect(after, before);
    }
  });

  test('test_does_workflow_use_property_listed_once_when_any_agent_uses', () {
    final Random random = seededRandom(94314);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SkillId skillId = pickOne(random, sampleSkillIds);
      final List<Workflow> workflows = randomNamedWorkflows(random);

      final String users = describeSkillUsers(
        skillId: skillId,
        workflows: workflows,
        jobs: const <Task>[],
        tasks: const <Task>[],
      );

      final List<String> listedNames = <String>[
        for (final Workflow workflow in workflows)
          if (_usesSkill(workflow, skillId)) workflow.name,
      ];
      final String expected = listedNames.isEmpty
          ? _unusedLabel
          : listedNames.join(', ');
      expect(users, expected);
    }
  });

  test(
    'test_does_workflow_use_property_workflow_without_agents_is_unused',
    () {
      final Random random = seededRandom(94315);

      for (int i = 0; i < propertyIterations; i += 1) {
        final Workflow workflow = randomAcyclicWorkflow(random).withGraph(
          agents: const <WorkflowAgent>[],
          connections: const <AgentConnection>[],
        );

        expect(
          describeSkillUsers(
            skillId: pickOne(random, sampleSkillIds),
            workflows: <Workflow>[workflow],
            jobs: const <Task>[],
            tasks: const <Task>[],
          ),
          _unusedLabel,
        );
      }
    },
  );

  test('test_does_workflow_use_property_order_follows_given_workflows', () {
    final Random random = seededRandom(94316);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SkillId skillId = pickOne(random, sampleSkillIds);
      final List<Workflow> workflows = randomNamedWorkflows(random);
      final List<Workflow> reversed = workflows.reversed.toList();
      final List<String> usingNames = <String>[
        for (final Workflow workflow in reversed)
          if (_usesSkill(workflow, skillId)) workflow.name,
      ];
      if (usingNames.isEmpty) {
        continue;
      }

      expect(
        describeSkillUsers(
          skillId: skillId,
          workflows: reversed,
          jobs: const <Task>[],
          tasks: const <Task>[],
        ),
        usingNames.join(', '),
      );
    }
  });

  test('test_describe_skill_users_property_matches_reference_model', () {
    final Random random = seededRandom(94317);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SkillUsersScene scene = randomSkillUsersScene(random);

      expect(
        describeSceneUsers(scene),
        _expectedUsers(
          skillId: scene.skillId,
          workflows: scene.workflows,
          jobs: scene.jobs,
          tasks: scene.tasks,
        ),
      );
    }
  });

  test('test_describe_skill_users_property_never_shows_the_skill_id', () {
    final Random random = seededRandom(94318);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SkillId skillId = pickOne(random, sampleSkillIds);
      final List<Task> jobs = randomTasksWithSkills(random);
      final List<Task> tasks = randomTasksWithSkills(random);

      final String users = describeSkillUsers(
        skillId: skillId,
        workflows: randomNamedWorkflows(random),
        jobs: jobs,
        tasks: tasks,
      );

      expect(users, isNot(contains(skillId.value)));
      expect(users.trim(), isNotEmpty);
      for (final Task task in <Task>[...jobs, ...tasks]) {
        expect(users, isNot(contains(task.id.value)));
      }
    }
  });
}

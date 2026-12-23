import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/screens/requirements/requirements_chat.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/sample_records.dart';
import 'support/random_requirements.dart';

const int _iterations = 60;
const int _largestTaskCount = 6;
const int _largestRunCount = 3;

final class _ShiftingClock implements Clock {
  _ShiftingClock(this._random);

  final Random _random;

  @override
  DateTime now() => randomUtcMoment(_random);
}

TaskDraft _randomOneAgentDraft(Random random, {required String title}) {
  final TaskDraft draft = randomTaskDraft(random);
  return TaskDraft(
    title: title,
    details: draft.details,
    projectId: draft.projectId,
    doer: OneAgentDoer(pickOne(random, AgentKind.values)),
    runsOn: draft.runsOn,
    agentPlace: draft.agentPlace,
    skills: draft.skills,
    usesAutomaticSkills: draft.usesAutomaticSkills,
    approvalPolicy: draft.approvalPolicy,
  );
}

TaskRepository _buildEmptyTasks(AppDependencies base, Clock clock) {
  return FakeTaskRepository(
    tasks: const <Task>[],
    runs: const <Run>[],
    clock: clock,
    currentDeviceId: GalleryDeviceIds.airLaptop,
    workflowRepository: base.workflowRepository as FakeWorkflowRepository,
  );
}

void main() {
  test('test_build_messages_property_name_the_scenario_and_its_file', () {
    final Random random = seededRandom(731401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RequirementScenario scenario = randomScenario(random, number: i);
      final List<String> messages = <String>[
        buildAskAgentMessage(scenario),
        buildDeleteRequestMessage(scenario),
      ];

      for (final String message in messages) {
        expect(message, contains('"${scenario.name}"'));
        expect(message, contains('requirements/${scenario.feature}'));
      }
      expect(messages.toSet().length, messages.length);
    }
  });

  test(
    'test_find_latest_requirements_run_property_finds_the_newest',
    () async {
      final Random random = seededRandom(731402);

      for (int i = 0; i < _iterations; i += 1) {
        final TaskRepository tasks = _buildEmptyTasks(
          buildGalleryDependencies(),
          _ShiftingClock(random),
        );
        final ProjectId projectId = pickOne(random, sampleProjectIds);
        final Map<RunId, DateTime> chatStarts = <RunId, DateTime>{};
        for (int j = 0; j < random.nextInt(_largestTaskCount); j += 1) {
          final bool isChat = random.nextBool();
          final Task task = await tasks.createTask(
            _randomOneAgentDraft(
              random,
              title: isChat ? requirementsChatTitle : 'Task $j',
            ),
          );
          for (int k = 0; k < random.nextInt(_largestRunCount); k += 1) {
            final Run run = await tasks.startTask(task.id);
            await tasks.cancelRun(run.id);
            if (isChat && task.projectId == projectId) {
              chatStarts[run.id] = run.startedAt;
            }
          }
        }

        final RunId? latest = findLatestRequirementsRun(
          taskRepository: tasks,
          projectId: projectId,
        );

        expect(latest == null, chatStarts.isEmpty);
        for (final DateTime startedAt in chatStarts.values) {
          expect(startedAt.isAfter(chatStarts[latest]!), isFalse);
        }
      }
    },
  );

  test('test_start_requirements_chat_property_is_found_as_the_chat', () async {
    final Random random = seededRandom(731403);

    for (int i = 0; i < _iterations; i += 1) {
      final AppDependencies base = buildGalleryDependencies();
      final TaskRepository tasks = _buildEmptyTasks(base, base.clock);
      final Project project = base.projectRepository.findProject(
        pickOne(random, sampleProjectIds),
      );

      final RunId runId = await startRequirementsChat(
        taskRepository: tasks,
        project: project,
      );

      expect(
        findLatestRequirementsRun(
          taskRepository: tasks,
          projectId: project.id,
        ),
        runId,
      );
      final Task task = tasks.findTask(tasks.findRun(runId).taskId);
      expect(task.projectId, project.id);
      expect(task.details, contains(project.name));
      expect(task.details, contains('Never approve a scenario'));
    }
  });
}

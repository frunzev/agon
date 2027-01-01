import 'dart:math';

import 'package:agent_orchestration/features/main_window/notices/runner_takeover.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/live_task_world.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_runners.dart';

const DeviceId _lostRunnerId = GalleryDeviceIds.officeServer;
const int _mostTasks = 4;

RunnerTarget _randomTarget(Random random) {
  final Runner runner = randomRunner(random);
  return pickOne(random, <RunnerTarget>[
    const AnyFreeRunner(),
    SpecificRunner(runner.deviceId),
    RunnerWithLabels(runner.labels),
  ]);
}

List<ListedTask> _randomTasksOnLostRunner(Random random, ProjectId projectId) {
  final List<ListedTask> tasks = <ListedTask>[];
  for (int i = 0; i < random.nextInt(_mostTasks + 1); i += 1) {
    final Task task = buildLiveTask(
      title: 'Task $i',
      status: TaskStatus.running,
      projectId: projectId,
      runsOn: pickOne(random, const <RunnerTarget>[
        AnyFreeRunner(),
        SpecificRunner(_lostRunnerId),
      ]),
    );
    tasks.add(
      describeListedTask(
        task: task,
        latestRun: buildLiveRun(task, StepStatus.running),
        approvals: const <ApprovalRequest>[],
        openSteps: const <OpenPersonStep>[],
      ),
    );
  }
  return tasks;
}

void main() {
  test('test_find_runner_takeover_property_every_task_moves_or_waits', () {
    final Random random = seededRandom(88911);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<ListedTask> tasks = _randomTasksOnLostRunner(
        random,
        GalleryProjectIds.acmeApp,
      );
      final List<Runner> runners = randomRunners(random);

      final RunnerTakeover takeover = findRunnerTakeover(
        lostRunnerId: _lostRunnerId,
        tasks: tasks,
        runners: runners,
        workflows: const <Workflow>[],
        projects: const <Project>[],
      );

      final Set<DeviceId> onlineIds = <DeviceId>{
        for (final Runner runner in runners)
          if (runner.online) runner.deviceId,
      };
      final bool canAnyMove = runners.any(
        (Runner runner) =>
            runner.deviceId != _lostRunnerId &&
            canTakeStep(
              runner: runner,
              target: const AnyFreeRunner(),
              place: AgentPlace.localProcess,
            ),
      );
      expect(takeover.movingTaskCount, canAnyMove ? tasks.length : 0);
      expect(
        takeover.movingTaskCount + takeover.waitingTaskCount,
        tasks.length,
      );
      expect(takeover.takerIds, isNot(contains(_lostRunnerId)));
      expect(onlineIds.containsAll(takeover.takerIds), isTrue);
      expect(takeover.takerIds.isEmpty, takeover.movingTaskCount == 0);
    }
  });

  test('test_find_runner_takeover_property_folder_tasks_stay_with_it', () {
    final Random random = seededRandom(88913);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DeviceId holderId = randomRunner(random).deviceId;
      final Project project = pickOne(random, galleryProjects)
          .withRepositories(<Repository>[
            Repository(
              address: '$localAddressPrefix${holderId.value}:/work',
              defaultBranch: 'main',
              agentAccess: AgentAccess.readOnly,
            ),
          ]);
      final List<ListedTask> tasks = _randomTasksOnLostRunner(
        random,
        project.id,
      );

      final RunnerTakeover takeover = findRunnerTakeover(
        lostRunnerId: _lostRunnerId,
        tasks: tasks,
        runners: <Runner>[
          ...randomRunners(random),
          buildOnlineRunnerOn(holderId),
        ],
        workflows: const <Workflow>[],
        projects: <Project>[project],
      );

      final bool canMove = holderId != _lostRunnerId && tasks.isNotEmpty;
      expect(takeover.takerIds, <DeviceId>{if (canMove) holderId});
    }
  });

  test('test_can_take_step_property_only_ready_runners_that_fit', () {
    final Random random = seededRandom(88912);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Runner runner = randomRunner(random);
      final RunnerTarget target = _randomTarget(random);
      final AgentPlace place = pickOne(random, AgentPlace.values);
      final bool isReady =
          runner.online &&
          runner.acceptingNewRuns &&
          (runner.offers.contains(place) ||
              runner.offers.contains(AgentPlace.container));

      final bool takesAny = canTakeStep(
        runner: runner,
        target: const AnyFreeRunner(),
        place: place,
      );
      final bool takesOwn = canTakeStep(
        runner: runner,
        target: SpecificRunner(runner.deviceId),
        place: place,
      );
      final bool takesOther = canTakeStep(
        runner: runner,
        target: const SpecificRunner(DeviceId('another-runner')),
        place: place,
      );
      final bool takesTarget = canTakeStep(
        runner: runner,
        target: target,
        place: place,
      );

      expect(takesAny, isReady);
      expect(takesOwn, isReady);
      expect(takesOther, isFalse);
      expect(takesTarget && !takesAny, isFalse);
    }
  });
}

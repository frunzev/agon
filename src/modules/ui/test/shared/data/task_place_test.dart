import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/place_offers.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/fakes.dart';
import '../../support/gallery/gallery_identifiers.dart';
import '../../support/gallery/gallery_runs.dart';
import '../../support/gallery/gallery_tasks.dart';
import '../../support/random_inputs.dart';
import '../../support/runner_memberships.dart';
import '../../support/sample_runners.dart';

const DeviceId _thisDeviceId = GalleryDeviceIds.airLaptop;

Run _withSteps(Run base, RunStatus status, List<RunStep> steps) {
  return Run(
    id: base.id,
    taskId: base.taskId,
    number: base.number,
    status: status,
    steps: steps,
    log: base.log,
    chat: base.chat,
    failure: null,
    link: base.link,
    linkLostAt: base.linkLostAt,
    agentSession: base.agentSession,
    worktreeBranch: base.worktreeBranch,
    startedBy: base.startedBy,
    startedAt: base.startedAt,
    finishedAt: null,
    notes: const <RunNote>[],
  );
}

Run _waitingRun(Run base) {
  return _withSteps(base, RunStatus.queued, <RunStep>[
    for (final RunStep step in base.steps)
      RunStep(
        name: step.name,
        agentId: step.agentId,
        runner: null,
        status: StepStatus.waiting,
        startedAt: null,
        finishedAt: null,
        result: null,
        outcome: null,
        loopSource: null,
        earlierRounds: const <EarlierRound>[],
      ),
  ]);
}

Run _randomRun(Random random) {
  final Run base = pickOne(random, galleryRuns);
  if (random.nextBool()) {
    return _waitingRun(base);
  }
  return base;
}

Runner _randomOfferingRunner(Random random) {
  final Runner base = randomRunner(random);
  return Runner(
    deviceId: base.deviceId,
    labels: base.labels,
    slotsTotal: base.slotsTotal,
    slotsBusy: base.slotsBusy,
    link: base.link,
    online: base.online,
    acceptingNewRuns: base.acceptingNewRuns,
    offers: <AgentPlace>[
      for (final AgentPlace place in AgentPlace.values)
        if (random.nextBool()) place,
    ],
    allowedHosts: base.allowedHosts,
  );
}

bool _expectsPlace(AgentPlace place, List<Runner> runners) {
  return runners.any(
    (Runner runner) =>
        runner.online &&
        (runner.offers.contains(place) ||
            runner.offers.contains(AgentPlace.container)),
  );
}

bool _expectsWaitingForPlace(Run run, AgentPlace place, List<Runner> runners) {
  final bool hasUnclaimedStep = run.steps.any(
    (RunStep step) => step.status == StepStatus.waiting && step.runner == null,
  );
  final bool hasWorkingStep = run.steps.any(
    (RunStep step) =>
        step.status == StepStatus.running ||
        step.status == StepStatus.waitingForApproval,
  );
  final bool isOffered = _expectsPlace(place, runners);
  return isRunActive(run) && hasUnclaimedStep && !hasWorkingStep && !isOffered;
}

Task _placedTask(Task task, AgentPlace place) {
  final TaskDraft draft = task.toDraft();
  return Task.fromDraft(
    id: task.id,
    draft: TaskDraft(
      title: draft.title,
      details: draft.details,
      projectId: draft.projectId,
      doer: draft.doer,
      runsOn: draft.runsOn,
      agentPlace: place,
      skills: draft.skills,
      usesAutomaticSkills: draft.usesAutomaticSkills,
      approvalPolicy: draft.approvalPolicy,
    ),
    schedule: task.schedule,
    status: task.status,
    createdAt: task.createdAt,
  );
}

Future<void> _openRun(
  WidgetTester tester, {
  required Run run,
  required AgentPlace place,
  required List<Runner> runners,
}) async {
  final AppDependencies dependencies = buildGalleryDependencies();
  final List<Task> tasks = <Task>[
    for (final Task task in <Task>[...galleryTasks, ...galleryJobs])
      if (task.id == run.taskId) _placedTask(task, place) else task,
  ];
  final List<Run> runs = <Run>[
    for (final Run galleryRun in galleryRuns)
      if (galleryRun.id == run.id) run else galleryRun,
  ];
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: TaskRunRoute(run.id),
    dependencies: replaceRepositories(
      dependencies,
      taskRepository: FakeTaskRepository(
        tasks: tasks,
        runs: runs,
        clock: dependencies.clock,
        currentDeviceId: _thisDeviceId,
        workflowRepository:
            dependencies.workflowRepository as FakeWorkflowRepository,
      ),
      runnerRepository: buildMemberRunnerRepository(
        runners: runners,
        offers: null,
        problem: null,
      ),
    ),
  );
}

List<Runner> _randomOfferingRunners(Random random) {
  return <Runner>[
    for (int index = 0; index < random.nextInt(4); index += 1)
      _randomOfferingRunner(random),
  ];
}

void main() {
  test(
    'test_is_waiting_for_place_property_only_unclaimed_runs_nobody_offers',
    () {
      final Random random = seededRandom(20301);
      for (int i = 0; i < propertyIterations; i += 1) {
        final Run run = _randomRun(random);
        final AgentPlace place = pickOne(random, AgentPlace.values);
        final List<Runner> runners = _randomOfferingRunners(random);

        final bool isWaiting = isWaitingForPlace(
          run: run,
          place: place,
          runners: runners,
        );

        expect(isWaiting, _expectsWaitingForPlace(run, place, runners));
      }
    },
  );

  test(
    'test_is_place_offered_property_needs_an_online_runner_offering_it',
    () {
      final Random random = seededRandom(20302);
      for (int i = 0; i < propertyIterations; i += 1) {
        final AgentPlace place = pickOne(random, AgentPlace.values);
        final List<Runner> runners = _randomOfferingRunners(random);

        final bool isOffered = isPlaceOffered(place: place, runners: runners);

        expect(isOffered, _expectsPlace(place, runners));
      }
    },
  );

  testWidgets('test_task_run_screen_property_says_when_nobody_offers_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(20305);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Run run = _randomRun(random);
      final AgentPlace place = pickOne(random, AgentPlace.values);
      final List<Runner> runners = <Runner>[
        for (int index = 0; index < random.nextInt(3); index += 1)
          _randomOfferingRunner(random),
      ];

      await _openRun(tester, run: run, place: place, runners: runners);

      final bool isWaiting = _expectsWaitingForPlace(run, place, runners);
      final Matcher shown = isWaiting ? findsOneWidget : findsNothing;
      expect(find.text(describeMissingPlaceTitle(place)), shown);
      expect(find.text(describeMissingPlaceDetail(place)), shown);
    }
  });
}

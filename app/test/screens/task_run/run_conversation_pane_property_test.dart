import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/gallery/gallery_runners.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/kept_branches.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/screens/task_run/no_place_state.dart';
import 'package:agent_orchestration/screens/task_run/not_pushed_banner.dart';
import 'package:agent_orchestration/screens/task_run/run_conversation_pane.dart';
import 'package:agent_orchestration/screens/task_run/run_conversation_view.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../requirements/live_task_world.dart';
import '../../support/app_harness.dart';
import '../../support/fresh_app_pumps.dart';
import '../../support/random_inputs.dart';
import '../../support/stopping_runner_repository.dart';
import 'support/no_place_checks.dart';
import 'support/run_page_retry_harness.dart';

const AppRoute _tasksRoute = SectionRoute(AppSection.tasks);
const AppRoute _devicesRoute = SectionRoute(AppSection.devices);
const int _largestBranchCount = 3;

typedef _PaneScene = ({
  Task task,
  Run run,
  List<Runner> runners,
  List<KeptBranch> keptBranches,
});

Run _queueRun(Task task) {
  return createRun(
    runId: identifyLiveRun(task.title),
    task: task,
    workflow: null,
    number: 1,
    startedBy: GalleryDeviceIds.airLaptop,
    at: galleryNow,
  );
}

_PaneScene _randomScene(Random random, List<Runner> runners) {
  final Task task = buildLiveTask(
    title: 'Task ${randomText(random)}',
    status: TaskStatus.running,
  );
  final int branchCount = random.nextInt(_largestBranchCount);
  return (
    task: task,
    run: random.nextInt(4) == 0
        ? buildLiveRun(task, StepStatus.running)
        : _queueRun(task),
    runners: runners,
    keptBranches: <KeptBranch>[
      for (int index = 0; index < branchCount; index += 1)
        KeptBranch(
          repositoryAddress: 'github.com/acme/app-$index',
          branch: 'branch-$index',
          runner: GalleryDeviceIds.officeServer,
        ),
    ],
  );
}

List<Runner> _pickRunners(Random random) {
  return <Runner>[
    for (final Runner runner in galleryRunners)
      if (random.nextBool()) runner,
  ];
}

Future<void> _pumpPane(
  WidgetTester tester,
  Random random, {
  required _PaneScene scene,
  required AppNavigation navigation,
  required List<String> openedPaths,
}) async {
  final LiveTasks tasks = LiveTasks(buildGalleryDependencies());
  final AppDependencies dependencies = replaceRepositories(
    tasks.install(tasks: <Task>[scene.task], runs: <Run>[scene.run]),
    runnerRepository: StoppingRunnerRepository(scene.runners),
  );
  await pumpInFreshAppAtRandomWidth(
    tester,
    random: random,
    child: RunConversationPane(
      run: scene.run,
      listed: ListedTask(
        task: scene.task,
        latestRun: scene.run,
        approval: null,
        question: null,
        keptBranches: scene.keptBranches,
      ),
      shownStep: scene.run.steps.single,
      dependencies: dependencies,
      navigation: navigation,
      onFileOpened: openedPaths.add,
    ),
  );
  await pumpFrames(tester);
}

void main() {
  testWidgets('test_run_conversation_pane_property_closes_with_what_is_due', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88441);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final _PaneScene scene = _randomScene(random, _pickRunners(random));
      final List<String> openedPaths = <String>[];
      await _pumpPane(
        tester,
        random,
        scene: scene,
        navigation: AppNavigation(initialRoute: _tasksRoute),
        openedPaths: openedPaths,
      );

      expectNoPlaceShownWhenDue(
        tester,
        run: scene.run,
        task: scene.task,
        runners: scene.runners,
      );
      expect(
        find.byType(NotPushedBanner),
        scene.keptBranches.isEmpty ? findsNothing : findsOneWidget,
      );
      final String path = randomText(random);
      tester
          .widget<RunConversationView>(find.byType(RunConversationView))
          .onFileOpened(path);
      expect(openedPaths, <String>[path]);
    }
  });

  testWidgets('test_run_conversation_pane_property_offers_devices_if_open', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88442);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Task task = buildLiveTask(
        title: 'Task ${randomText(random)}',
        status: TaskStatus.running,
      );
      final _PaneScene scene = (
        task: task,
        run: _queueRun(task),
        runners: const <Runner>[],
        keptBranches: const <KeptBranch>[],
      );
      final AppNavigation everyPage = AppNavigation(initialRoute: _tasksRoute);
      final AppNavigation runPages = AppNavigation.limitedToRunPages(
        runId: scene.run.id,
      );
      final bool isInRunWindow = random.nextBool();
      await _pumpPane(
        tester,
        random,
        scene: scene,
        navigation: isInRunWindow ? runPages : everyPage,
        openedPaths: <String>[],
      );

      expect(find.byType(NoPlaceState), findsOneWidget);
      if (isInRunWindow) {
        expect(find.text(openDevicesLabel), findsNothing);
        continue;
      }
      await tapAppButton(tester, openDevicesLabel);
      expect(everyPage.currentRoute, _devicesRoute);
    }
  });
}

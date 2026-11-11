import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/gallery/gallery_runners.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/kept_branches.dart';
import 'package:agent_orchestration/data/rules/place_offers.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/task_run/no_place_banner.dart';
import 'package:agent_orchestration/screens/task_run/not_pushed_banner.dart';
import 'package:agent_orchestration/screens/task_run/run_banners.dart';
import 'package:agent_orchestration/screens/task_run/run_failure_banner.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';

import '../../bridge/support/hostile_texts.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'support/random_shown_runs.dart';
import 'support/task_run_screen_scenes.dart';

const int _mostPushDecisions = 3;
const int _queuedRunChoices = 3;

typedef _BannerScene = ({
  Run run,
  Task task,
  List<Runner> runners,
  List<ApprovalRequest> approvals,
  AppNavigation navigation,
});

final DeviceNames _deviceNames = DeviceNames(galleryDevices);

RunStep _requeueStep(RunStep step) {
  return RunStep(
    name: step.name,
    agentId: step.agentId,
    runner: null,
    status: StepStatus.waiting,
    startedAt: null,
    finishedAt: null,
    result: step.result,
    outcome: step.outcome,
    loopSource: step.loopSource,
    earlierRounds: step.earlierRounds,
  );
}

Run _randomBannerRun(Random random, Task task) {
  final Run run = randomRunOfTask(random, task: task);
  final Run progressed = random.nextInt(_queuedRunChoices) == 0
      ? run.withProgress(
          nextStatus: RunStatus.queued,
          nextSteps: <RunStep>[
            for (final RunStep step in run.steps) _requeueStep(step),
          ],
          nextFinishedAt: null,
        )
      : run;
  final RunFailure? failure = random.nextBool()
      ? null
      : RunFailure(
          stepName: pickOne(random, run.steps).name,
          runner: pickOne(random, <DeviceId?>[null, ...shownRunners]),
          reason: randomHostileText(random),
          retryRunsOnSameRunner: random.nextBool(),
        );
  return progressed.withFailure(failure);
}

ApprovalRequest _decidePush(Random random, Run run, int index) {
  return ApprovalRequest(
    id: ApprovalId('push-$index'),
    runId: run.id,
    action: PushCommitsAction(
      repository: 'github.com/acme/repo-${random.nextInt(2)}',
      branch: 'task/kept-$index',
      commits: <String>['commit $index'],
    ),
    requestedBy: pickOne(random, shownRunners),
    requestedAt: galleryNow,
    decision: SignedDecision(
      decision: pickOne(random, ApprovalDecision.values),
      decidedBy: GalleryDeviceIds.airLaptop,
      decidedAt: galleryNow,
      signature: const <int>[0],
    ),
  );
}

_BannerScene _randomBannerScene(Random random) {
  final Task task = pickOne(random, listGalleryWork());
  final Run run = _randomBannerRun(random, task);
  final int decisionCount = random.nextInt(_mostPushDecisions + 1);
  return (
    run: run,
    task: task,
    runners: <Runner>[
      for (final Runner runner in galleryRunners)
        if (random.nextBool()) runner,
    ],
    approvals: <ApprovalRequest>[
      for (int index = 0; index < decisionCount; index += 1)
        _decidePush(random, run, index),
    ],
    navigation: random.nextBool()
        ? AppNavigation(initialRoute: const SectionRoute(AppSection.tasks))
        : AppNavigation.limitedToRunPages(runId: run.id),
  );
}

List<Widget> _buildBanners(_BannerScene scene) {
  final AppDependencies gallery = buildGalleryDependencies();
  final RunBanners banners = RunBanners(
    approvalRepository: FakeApprovalRepository(
      approvals: scene.approvals,
      clock: gallery.clock,
      currentDeviceId: GalleryDeviceIds.airLaptop,
    ),
    runnerRepository: FakeRunnerRepository(
      runners: scene.runners,
      deviceRepository: gallery.deviceRepository,
      workspaceRepository: gallery.workspaceRepository,
      thisDeviceOffers: null,
      thisRunnerProblem: null,
    ),
    deviceRepository: gallery.deviceRepository,
    navigation: scene.navigation,
  );
  return banners.buildBanners(
    run: scene.run,
    task: scene.task,
    deviceNames: _deviceNames,
  );
}

int _countOf<Kind>(List<Widget> banners) => banners.whereType<Kind>().length;

int _positionOf<Kind>(List<Widget> banners) {
  return banners.indexWhere((Widget banner) => banner is Kind);
}

void main() {
  test('test_build_banners_property_each_banner_shows_exactly_when_due', () {
    final Random random = seededRandom(1141001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _BannerScene scene = _randomBannerScene(random);

      final List<Widget> banners = _buildBanners(scene);

      final bool isWaiting = isWaitingForPlace(
        run: scene.run,
        place: scene.task.agentPlace,
        runners: scene.runners,
      );
      final bool hasFailure = scene.run.failure != null;
      final bool hasKeptWork = findKeptBranches(
        run: scene.run,
        approvals: scene.approvals,
      ).isNotEmpty;
      expect(_countOf<NoPlaceBanner>(banners), isWaiting ? 1 : 0);
      expect(_countOf<RunFailureBanner>(banners), hasFailure ? 1 : 0);
      expect(_countOf<NotPushedBanner>(banners), hasKeptWork ? 1 : 0);
      expect(
        banners.length,
        <bool>[
          isWaiting,
          hasFailure,
          hasKeptWork,
        ].where((bool due) => due).length,
      );
    }
  });

  test('test_build_banners_property_order_is_place_failure_then_kept', () {
    final Random random = seededRandom(1141002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _BannerScene scene = _randomBannerScene(random);

      final List<Widget> banners = _buildBanners(scene);

      final List<int> positions = <int>[
        for (final int position in <int>[
          _positionOf<NoPlaceBanner>(banners),
          _positionOf<RunFailureBanner>(banners),
          _positionOf<NotPushedBanner>(banners),
        ])
          if (position >= 0) position,
      ];
      for (int index = 1; index < positions.length; index += 1) {
        expect(positions[index], greaterThan(positions[index - 1]));
      }
    }
  });

  test('test_build_banners_property_browsing_only_where_runs_can_be_left', () {
    final Random random = seededRandom(1141003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _BannerScene scene = _randomBannerScene(random);

      final List<Widget> banners = _buildBanners(scene);

      final bool canLeave = scene.navigation.canOpen(
        const SectionRoute(AppSection.tasks),
      );
      for (final NotPushedBanner banner
          in banners.whereType<NotPushedBanner>()) {
        expect(banner.onBrowse != null, canLeave);
        expect(
          banner.keptBranches.length,
          findKeptBranches(run: scene.run, approvals: scene.approvals).length,
        );
      }
    }
  });

  testWidgets('test_build_banners_property_never_overflow_at_any_width', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141004);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final _BannerScene scene = _randomBannerScene(random);
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );

      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: _buildBanners(scene),
        ),
      );

      expect(tester.takeException(), isNull, reason: 'width $width');
    }
  });
}

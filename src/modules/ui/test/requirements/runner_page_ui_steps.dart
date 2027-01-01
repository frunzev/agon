import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/gallery/gallery_runners.dart';
import '../support/runner_pages.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'runners_ui_world.dart';

const List<StepDefinition<RunnersUiWorld>> runnerPageSteps =
    <StepDefinition<RunnersUiWorld>>[
      StepDefinition<RunnersUiWorld>(
        pattern: 'the runner {string} takes new runs',
        handler: _checkTakesRuns,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the runner {string} is paused',
        handler: _pauseRunner,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the runner {string} takes no new runs',
        handler: _checkTakesNoRuns,
      ),
    ];

Future<void> _checkTakesRuns(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPageRunner(world, captures.texts.single).acceptingNewRuns, true);
}

Future<void> _pauseRunner(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.app.dependencies.runnerRepository.pauseRunner(
    findPageRunner(world, captures.texts.single).deviceId,
  );
}

Future<void> _checkTakesNoRuns(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPageRunner(world, captures.texts.single).acceptingNewRuns, false);
}

Runner findPageRunner(RunnersUiWorld world, String name) {
  return world.app.dependencies.runnerRepository.findRunner(
    findNamedDevice(world.app.dependencies, name).id,
  );
}

void offerPlaces(
  PageUiWorld world,
  List<AgentPlace> places, {
  String? problem,
  bool isListed = true,
}) {
  final Runner sample = galleryRunners.first;
  final Runner thisRunner = Runner(
    deviceId: thisRunnerDeviceId,
    labels: sample.labels,
    slotsTotal: sample.slotsTotal,
    slotsBusy: sample.slotsBusy,
    link: sample.link,
    online: true,
    acceptingNewRuns: true,
    offers: places,
    allowedHosts: sample.allowedHosts,
  );
  world.app.replaceDependencies(
    replaceRepositories(
      world.app.dependencies,
      deviceRepository: buildRunnerDevices(peerAddressProblem: null),
      runnerRepository: buildOfferingRunners(
        runners: <Runner>[if (isListed) thisRunner, ...galleryRunners],
        offers: <PlaceOffer>[
          for (final AgentPlace place in places)
            PlaceOffer(place: place, problem: problem),
        ],
        problem: problem,
      ),
    ),
  );
}

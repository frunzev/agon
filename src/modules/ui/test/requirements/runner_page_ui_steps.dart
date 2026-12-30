import 'package:agent_orchestration/features/agents/choose_agent/check_choice_list_field.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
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

const String _dockerProblem = 'Docker is not running';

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
      StepDefinition<RunnersUiWorld>(
        pattern: 'this computer runs agents only {string}',
        handler: _offerOnePlace,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'Docker is not running on this computer',
        handler: _stopDocker,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'the user clicks the choice {string}',
        handler: _clickPlace,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'this computer offers {string} and {string}',
        handler: _checkOffers,
      ),
      StepDefinition<RunnersUiWorld>(
        pattern: 'this computer offers only {string}',
        handler: _checkOffers,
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

Future<void> _offerOnePlace(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  offerPlaces(world, <AgentPlace>[
    for (final AgentPlace place in AgentPlace.values)
      if (describeAgentPlaceTitle(place) == captures.texts.single) place,
  ]);
}

Future<void> _stopDocker(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppDependencies base = world.app.dependencies;
  world.app.replaceDependencies(
    replaceRepositories(
      base,
      runnerRepository: buildOfferingRunners(
        runners: base.runnerRepository.listRunners(),
        offers: const <PlaceOffer>[
          PlaceOffer(place: AgentPlace.container, problem: _dockerProblem),
        ],
        problem: _dockerProblem,
      ),
    ),
  );
}

Future<void> _clickPlace(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) => clickPlace(world, captures.texts.single);

Future<void> _checkOffers(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(listOfferedPlaces(world), captures.texts);
}

Runner findPageRunner(RunnersUiWorld world, String name) {
  return world.app.dependencies.runnerRepository.findRunner(
    findNamedDevice(world.app.dependencies, name).id,
  );
}

void offerPlaces(PageUiWorld world, List<AgentPlace> places) {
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
        runners: <Runner>[thisRunner, ...galleryRunners],
        offers: <PlaceOffer>[
          for (final AgentPlace place in places)
            PlaceOffer(place: place, problem: null),
        ],
        problem: null,
      ),
    ),
  );
}

Future<void> clickPlace(RunnersUiWorld world, String placeTitle) {
  return pressOn(
    world.tester,
    find.descendant(
      of: find.byType(CheckChoiceListField<AgentPlace>),
      matching: find.text(placeTitle),
    ),
  );
}

List<String> listOfferedPlaces(RunnersUiWorld world) {
  final List<PlaceOffer> offers = world.app.dependencies.runnerRepository
      .findThisDeviceOffers()!;
  return <String>[
    for (final AgentPlace place in AgentPlace.values)
      if (offers.any((PlaceOffer offer) => offer.place == place))
        describeAgentPlaceTitle(place),
  ];
}

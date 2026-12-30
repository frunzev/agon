import 'package:agent_orchestration/features/agents/run_agent/runner_problem_banner.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/gallery/gallery_runners.dart';
import '../support/runner_pages.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const String _missingImageProblem =
    'Docker is missing the image agents run in. Ask Agon to build it, or let '
    'agents run without Docker.';
const AppRoute _thisRunnerPage = RunnerDetailRoute(thisRunnerDeviceId);

Future<void> _missImage(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.replaceDependencies(
    replaceRepositories(
      buildGalleryDependencies(),
      deviceRepository: buildRunnerDevices(peerAddressProblem: null),
      runnerRepository: buildOfferingRunners(
        runners: galleryRunners,
        offers: const <PlaceOffer>[
          PlaceOffer(
            place: AgentPlace.container,
            problem: _missingImageProblem,
          ),
        ],
        problem: _missingImageProblem,
      ),
    ),
  );
}

Future<void> _openThisRunner(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(_thisRunnerPage);
}

Future<void> _checkSaysAskAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.descendant(
      of: find.byType(RunnerProblemBanner),
      matching: find.textContaining('Ask Agon to build it'),
    ),
    findsOneWidget,
  );
}

Future<void> _askForImage(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.answerWithActions(<JsonObject>[
    <String, Object?>{'command': 'build_runner_image'},
  ]);
  await world.openApp(_thisRunnerPage);
  await world.openAgon();
  await world.writeToAgon('build the image');
  await world.letAgonFinish();
}

Future<void> _checkNoProblem(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.dependencies.runnerRepository.findThisRunnerProblem(), isNull);
  expect(find.byType(RunnerProblemBanner), findsNothing);
}

List<MainAgentUiStep> listMainAgentImageSteps() {
  return const <MainAgentUiStep>[
    MainAgentUiStep(
      pattern: 'Docker on this computer is missing the image agents run in',
      handler: _missImage,
    ),
    MainAgentUiStep(
      pattern: 'the user opens the runner of this computer',
      handler: _openThisRunner,
    ),
    MainAgentUiStep(
      pattern: 'the page says to ask Agon to build it',
      handler: _checkSaysAskAgon,
    ),
    MainAgentUiStep(
      pattern: 'the user asks Agon to build the image',
      handler: _askForImage,
    ),
    MainAgentUiStep(
      pattern: 'the runner of this computer has no problem any more',
      handler: _checkNoProblem,
    ),
  ];
}

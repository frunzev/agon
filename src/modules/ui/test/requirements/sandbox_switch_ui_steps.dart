import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/runner_pages.dart';
import '../support/sandbox_choices.dart';
import 'agent_choice_ui_dependencies.dart';
import 'agent_settings_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_sandbox_steps.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'runner_page_ui_steps.dart';

const MainAgentUiStep sandboxOnStep = MainAgentUiStep(
  pattern: 'agents on this computer work only in the sandbox',
  handler: _startInSandbox,
);
const MainAgentUiStep sandboxOffStep = MainAgentUiStep(
  pattern: 'the sandbox is off on this computer',
  handler: _startWithoutSandbox,
);
const MainAgentUiStep sandboxStaysOnStep = MainAgentUiStep(
  pattern: 'agents on this computer still work only in the sandbox',
  handler: _checkOnlyInSandbox,
);

const List<MainAgentUiStep> sandboxSwitchSteps = <MainAgentUiStep>[
  sandboxOnStep,
  sandboxStaysOnStep,
  missingSandboxStep,
  sandboxOffStep,
  MainAgentUiStep(
    pattern: 'the sandbox was never set up on this computer',
    handler: _startBeforeSetUp,
  ),
  MainAgentUiStep(
    pattern: 'the user opens the devices',
    handler: _openDevices,
  ),
  MainAgentUiStep(
    pattern: 'the user can set up the sandbox there',
    handler: _checkOffersSetUp,
  ),
  MainAgentUiStep(
    pattern: 'the switch {string} is on',
    handler: _checkSwitchOn,
  ),
  MainAgentUiStep(
    pattern: 'the user turns the switch {string} off',
    handler: _pressSwitch,
  ),
  MainAgentUiStep(
    pattern: 'the user turns the switch {string} on',
    handler: _pressSwitch,
  ),
  MainAgentUiStep(
    pattern: 'the user presses the question mark beside {string}',
    handler: _pressQuestionMark,
  ),
  MainAgentUiStep(pattern: 'the app says {string}', handler: _checkSays),
  MainAgentUiStep(
    pattern:
        'the app says that agents can then read, change and send everything '
        'on this computer',
    handler: _checkSaysTheDanger,
  ),
  MainAgentUiStep(
    pattern: 'the user keeps the sandbox on',
    handler: _keepSandboxOn,
  ),
  MainAgentUiStep(
    pattern: 'the user confirms the danger',
    handler: _confirmDanger,
  ),
  MainAgentUiStep(
    pattern: 'agents may work on this computer without the sandbox',
    handler: _checkSandboxOff,
  ),
  MainAgentUiStep(
    pattern: 'the page warns that the sandbox is off',
    handler: _checkWarning,
  ),
  MainAgentUiStep(
    pattern: 'the sandbox is ready on this computer',
    handler: _checkReady,
  ),
  MainAgentUiStep(
    pattern: 'the user starts to add {string} on this computer',
    handler: _startToAdd,
  ),
  MainAgentUiStep(
    pattern: 'the page says that the login stays in the sandbox',
    handler: _checkLoginStays,
  ),
];

Set<AgentPlace> _readPlaces(MainAgentUiWorld world) {
  return findOfferedPlaces(
    world.dependencies.runnerRepository.findThisDeviceOffers()!,
  );
}

Future<void> _startInSandbox(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  offerPlaces(world, sandboxOnlyPlaces);
}

Future<void> _startWithoutSandbox(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  offerPlaces(world, everyPlace);
}

Future<void> _startBeforeSetUp(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  offerPlaces(
    world,
    sandboxOnlyPlaces,
    problem: missingSandboxProblem,
    isListed: false,
  );
}

Future<void> _openDevices(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openApp(const SectionRoute(AppSection.devices));

Future<void> _checkOffersSetUp(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(runnerProblemTitle), findsOneWidget);
  expect(findPressable(setUpSandboxLabel), findsOneWidget);
}

Future<void> _checkOnlyInSandbox(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_readPlaces(world), findSwitchedPlaces(isOn: true));
}

Future<void> _checkSwitchOn(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(captures.texts.single, sandboxTitle);
  expect(findSandboxSwitch(world.tester), isTrue);
}

Future<void> _pressSwitch(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  expect(captures.texts.single, sandboxTitle);
  return tapSandboxSwitch(world.tester);
}

Future<void> _pressQuestionMark(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  expect(captures.texts.single, sandboxTitle);
  return pressOn(
    world.tester,
    find.bySemanticsLabel(sandboxQuestionLabel).first,
  );
}

Future<void> _checkSays(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(captures.texts.single), findsWidgets);
}

Future<void> _checkSaysTheDanger(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.textContaining('read, change and send everything on this computer'),
    findsWidgets,
  );
}

Future<void> _keepSandboxOn(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressOn(world.tester, findPressable(keepSandboxOnLabel));

Future<void> _confirmDanger(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressOn(world.tester, findPressable(turnSandboxOffLabel));

Future<void> _checkSandboxOff(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_readPlaces(world), findSwitchedPlaces(isOn: false));
}

Future<void> _checkWarning(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(sandboxOffTitle), findsOneWidget);
  expect(find.text(sandboxDangerTitle), findsOneWidget);
}

Future<void> _checkReady(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<PlaceOffer> offers = world.dependencies.runnerRepository
      .findThisDeviceOffers()!;
  expect(findSandboxProblem(offers), isNull);
  expect(findPressable(setUpSandboxLabel), findsNothing);
}

Future<void> _startToAdd(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await openSettingsWithoutLogins(world, place: AgentPlace.container);
  await openAddAgentDialog(
    world,
    findSubscriptionNamed(captures.texts.single),
  );
}

Future<void> _checkLoginStays(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(loginStaysInSandboxText), findsOneWidget);
}

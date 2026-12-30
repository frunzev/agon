import 'package:agent_orchestration/features/main_window/startup/hosting_problem.dart';
import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/startup/support/failing_startup_gate.dart';
import '../features/main_window/startup/support/pending_app_starts.dart';
import '../support/app_harness.dart';
import '../support/gallery/gallery_workspaces.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_roles_ui_world.dart';

const String _damagedAccountProblem = 'the saved account record is damaged';
const String _cannotBeUndone = 'cannot be undone';

const List<StepDefinition<MachineRolesUiWorld>> machineRolesSetUpAgainSteps =
    <StepDefinition<MachineRolesUiWorld>>[
      StepDefinition<MachineRolesUiWorld>(
        pattern: '{string} cannot start because its saved account is damaged',
        handler: _failToStart,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the user chooses {string}',
        handler: _choose,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the user chooses {string} and then {string}',
        handler: _choose,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the app asks {string} and says that it cannot be undone',
        handler: _checkQuestion,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'nothing of {string} is deleted',
        handler: _checkNothingDeleted,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the app still offers {string} and {string}',
        handler: _checkOffers,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the app opens as soon as {string} can start',
        handler: _checkAppOpens,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the data of {string} is deleted once',
        handler: _checkDeletedOnce,
      ),
    ];

Future<void> _failToStart(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  debugDefaultTargetPlatformOverride = computerPlatform;
  return pumpGateFailingWith(
    world.tester,
    size: desktopSize,
    starts: world.appStarts,
    problem: HostingProblem(
      _damagedAccountProblem,
      kind: node.HostingProblemKind.recordDamaged,
    ),
  );
}

Future<void> _choose(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String label in captures.texts) {
    await tapStartupChoice(world.tester, label);
  }
}

Future<void> _checkQuestion(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder dialog = find.byType(SetUpAgainDialog);
  final Finder question = find.descendant(
    of: dialog,
    matching: find.text(captures.texts.single),
  );
  final Finder warning = find.descendant(
    of: dialog,
    matching: find.textContaining(_cannotBeUndone),
  );
  expect(question, findsOneWidget);
  expect(warning, findsOneWidget);
}

Future<void> _checkNothingDeleted(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.appStarts.newDeviceStarts, isEmpty);
}

Future<void> _checkOffers(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String label in captures.texts) {
    expect(find.text(label), findsOneWidget);
  }
}

Future<void> _checkAppOpens(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.appStarts.appStarts, hasLength(2));

  await finishLatestStart(world.tester, world.appStarts);

  expect(find.text(galleryWorkspaces.first.name), findsWidgets);
}

Future<void> _checkDeletedOnce(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.appStarts.newDeviceStarts.single.complete(
    buildGalleryStartedApp(const SetupRoleRoute()),
  );
  await world.tester.pumpAndSettle();
}

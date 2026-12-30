import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/startup/support/failing_startup_gate.dart';
import '../support/app_harness.dart';
import '../support/random_app_server_refusals.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_roles_ui_world.dart';

const List<StepDefinition<MachineRolesUiWorld>> machineRolesSecondStartSteps =
    <StepDefinition<MachineRolesUiWorld>>[
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the app is already open on {string}',
        handler: _openOnComputer,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the user opens the app on {string} a second time',
        handler: _openSecondTime,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the app says that it is already open',
        handler: _checkAlreadyOpenSaid,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the app offers {string} but not {string}',
        handler: _checkOffersOnlyFirst,
      ),
    ];

Future<void> _openOnComputer(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  debugDefaultTargetPlatformOverride = computerPlatform;
}

Future<void> _openSecondTime(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  return pumpGateFailingWith(
    world.tester,
    size: desktopSize,
    starts: world.appStarts,
    problem: translateNodeFailure(
      const NodeCommandFailure(alreadyOpenProblem),
    ),
  );
}

Future<void> _checkAlreadyOpenSaid(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String reason = describeRefusalAsShown(alreadyOpenProblem);
  expect(find.text(reason), findsOneWidget);
}

Future<void> _checkOffersOnlyFirst(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String offered, String notOffered] = captures.texts;
  expect(find.text(offered), findsOneWidget);
  expect(find.text(notOffered), findsNothing);
}

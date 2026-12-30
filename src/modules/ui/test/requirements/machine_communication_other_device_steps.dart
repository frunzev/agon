import 'package:agent_orchestration/features/main_window/startup/other_device_data_page.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/startup/support/failing_startup_gate.dart';
import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_communication_ui_world.dart';

const String _otherDeviceMessage =
    'this data belongs to another device: this device has no key that opens '
    'it';
const String _nothingDeletedText = 'Nothing is deleted';

const List<StepDefinition<MachineCommunicationUiWorld>>
machineCommunicationOtherDeviceSteps =
    <StepDefinition<MachineCommunicationUiWorld>>[
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the data folder on {string} comes from another device',
        handler: _bringDataOfAnotherDevice,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the app says that this data belongs to another device',
        handler: _checkMessage,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'it says that pairing {string} deletes nothing',
        handler: _checkNothingDeletedMessage,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the user presses {string}',
        handler: _pressChoice,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the app sets the data aside once',
        handler: _checkSetAsideOnce,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'it deletes nothing',
        handler: _checkNothingDeleted,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the app starts again without setting the data aside',
        handler: _checkStartedAgain,
      ),
    ];

Future<void> _bringDataOfAnotherDevice(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.startProblem = translateNodeFailure(
    const NodeCommandFailure(
      _otherDeviceMessage,
      kind: otherDeviceFailureKind,
    ),
  );
}

Future<void> _checkMessage(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  if (world.startProblem == null) {
    await _bringDataOfAnotherDevice(world, captures, table);
    await pumpGateFailingWith(
      world.tester,
      size: desktopSize,
      starts: world.appStarts,
      problem: world.startProblem!,
    );
  }
  expect(find.text(otherDeviceDataTitle), findsOneWidget);
}

Future<void> _checkNothingDeletedMessage(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.textContaining(_nothingDeletedText), findsOneWidget);
}

Future<void> _pressChoice(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapStartupChoice(world.tester, captures.texts.single);
}

Future<void> _checkSetAsideOnce(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.appStarts.settingDataAsideStarts, hasLength(1));
}

Future<void> _checkNothingDeleted(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.appStarts.newDeviceStarts, isEmpty);
}

Future<void> _checkStartedAgain(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.appStarts.appStarts, hasLength(2));
  expect(world.appStarts.settingDataAsideStarts, isEmpty);
}

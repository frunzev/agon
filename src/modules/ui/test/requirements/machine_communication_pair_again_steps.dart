import 'package:agent_orchestration/features/main_window/startup/pair_again_page.dart';
import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/startup/support/failing_startup_gate.dart';
import '../features/main_window/startup/support/pending_app_starts.dart';
import '../support/app_harness.dart';
import '../support/gallery/gallery_workspaces.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_communication_ui_world.dart';

const String _notLetInMessage =
    'this device cannot prove who let it in, so pair it with the account '
    'again';

const List<StepDefinition<MachineCommunicationUiWorld>>
machineCommunicationPairAgainSteps =
    <StepDefinition<MachineCommunicationUiWorld>>[
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: '{string} was paired before devices proved who let them in',
        handler: _failToProve,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: '{string} was revoked, so the app server is closed to it',
        handler: _revoke,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the user opens the app on {string}',
        handler: _openApp,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the app says to pair {string} again',
        handler: _checkMessage,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'it offers to enter a pairing code',
        handler: _checkOffer,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'a trusted device lets {string} in',
        handler: _pairAgain,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern:
            '{string} can prove who let it in and the user presses {string}',
        handler: _pressWithProof,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the app asks for no pairing any more',
        handler: _checkMessageGone,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the workspaces of {string} are shown',
        handler: _checkWorkspaces,
      ),
    ];

Future<void> _failToProve(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.startProblem = translateNodeFailure(
    const NodeCommandFailure(_notLetInMessage, kind: pairAgainFailureKind),
  );
}

Future<void> _revoke(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.startProblem = AppServerUnreachable(silentServerTitle);
}

Future<void> _openApp(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await pumpGateFailingWith(
    world.tester,
    size: desktopSize,
    starts: world.appStarts,
    problem: world.startProblem!,
  );
}

Future<void> _checkMessage(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  if (world.startProblem == null) {
    await _failToProve(world, captures, table);
    await _openApp(world, captures, table);
  }
  expect(find.text(pairAgainTitle), findsOneWidget);
}

Future<void> _checkOffer(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(enterPairingCodeLabel), findsOneWidget);
}

Future<void> _pairAgain(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapStartupChoice(world.tester, enterPairingCodeLabel);
  await world.tester.tap(find.text(deleteDeviceDataLabel));
  await world.tester.pump();
  world.appStarts.newDeviceStarts.single.complete(
    buildGalleryStartedApp(const SectionRoute(AppSection.tasks)),
  );
  await world.tester.pumpAndSettle();
}

Future<void> _pressWithProof(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapStartupChoice(world.tester, captures.texts.last);
  await finishLatestStart(world.tester, world.appStarts);
}

Future<void> _checkMessageGone(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(pairAgainTitle), findsNothing);
}

Future<void> _checkWorkspaces(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(galleryWorkspaces.first.name), findsWidgets);
}

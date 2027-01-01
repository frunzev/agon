import 'dart:async';

import 'package:agent_orchestration/features/devices/pair_device/pairing_invitation.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/devices/pair_device/pairing_approval_steps.dart';
import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/gallery/gallery_workspaces.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'machine_roles_ui_world.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'pages_ui_steps.dart';
import 'pairing_link_ui_steps.dart';
import 'pairing_ui_world.dart';

const String _otherQrCode = 'https://example.com/menu';

final List<PairingUiStep> pairingSteps = <PairingUiStep>[
  ...listPressSteps<PairingUiWorld>(),
  ...pairingLinkSteps,
  const PairingUiStep(
    pattern: 'the device {string} waits for an approval',
    handler: openPairingApproval,
  ),
  const PairingUiStep(
    pattern: 'the user chooses only the workspace {string} for the device',
    handler: _chooseWorkspace,
  ),
  const PairingUiStep(
    pattern: 'the user chooses no workspace for the device',
    handler: _chooseNoWorkspace,
  ),
  const PairingUiStep(
    pattern: '{string} is not paired',
    handler: _checkNotPaired,
  ),
  const PairingUiStep(
    pattern: '{string} is paired only for the workspace {string}',
    handler: _checkPaired,
  ),
  const PairingUiStep(
    pattern: 'a new computer asks for a pairing code',
    handler: _setUpComputer,
  ),
  const PairingUiStep(
    pattern: 'a new phone asks for a pairing code',
    handler: _setUpPhone,
  ),
  const PairingUiStep(
    pattern: 'a new phone was closed while its pairing waited',
    handler: _closeWhilePairingWaits,
  ),
  const PairingUiStep(
    pattern: 'the user opens the app again',
    handler: _openAgain,
  ),
  const PairingUiStep(
    pattern: 'the user approves the phone on the other device',
    handler: _approveOnOtherDevice,
  ),
  const PairingUiStep(
    pattern: 'the user scans the QR code of the pairing code {string}',
    handler: _scanPairingCode,
  ),
  const PairingUiStep(
    pattern: 'the user scans a QR code of something else',
    handler: _scanOtherCode,
  ),
  const PairingUiStep(
    pattern: 'the pairing code on the page is {string}',
    handler: _checkFilledCode,
  ),
  const PairingUiStep(
    pattern: 'no pairing code is filled in',
    handler: _checkNoFilledCode,
  ),
  const PairingUiStep(
    pattern: 'the page {string} opens',
    handler: _checkOpenPage,
  ),
];

Future<void> openPairingApproval(
  PageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final PairingRequest? request = world.app.dependencies.pairingRepository
      .findPendingRequest();
  expect(request?.deviceName, captures.texts.single);
  await world.app.openApp(const PairingApprovalRoute());
}

Future<void> _chooseWorkspace(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _removeWorkspaces(world);
  await addFieldTag(
    world.tester,
    label: workspacesLabel,
    tag: captures.texts.single,
  );
}

Future<void> _chooseNoWorkspace(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) => _removeWorkspaces(world);

Future<void> _removeWorkspaces(PairingUiWorld world) async {
  for (final String workspaceName in readShownTags(world.tester)) {
    await removeWorkspaceTag(world.tester, workspaceName);
  }
}

Future<void> _checkNotPaired(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<Device> devices = world.app.dependencies.deviceRepository
      .listDevices();
  for (final Device device in devices) {
    expect(device.name, isNot(captures.texts.single));
  }
}

Future<void> _checkPaired(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String deviceName, String workspaceName] = captures.texts;
  final List<Workspace> workspaces = world.app.dependencies.workspaceRepository
      .listWorkspaces();
  expect(
    findNamedDevice(world.app.dependencies, deviceName).workspaces,
    <Object>[findWorkspaceId(workspaces, workspaceName)],
  );
}

Future<void> _setUpComputer(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) => setUpComputer(world);

Future<void> setUpComputer(PairingUiWorld world) {
  debugDefaultTargetPlatformOverride = computerPlatform;
  return world.askForPairingCode();
}

Future<void> _setUpPhone(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) => setUpPhone(world);

Future<void> setUpPhone(PairingUiWorld world) {
  world.app.windowSize = phoneSize;
  return world.askForPairingCode();
}

Future<void> _closeWhilePairingWaits(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.joining.interruptedJoin = Completer<PairingOutcome?>();
}

Future<void> _openAgain(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openAgainWhileItWaits();

Future<void> _approveOnOtherDevice(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.joining.interruptedJoin!.complete(
    PairingOutcome(
      deviceName: 'phone',
      role: DeviceRole.client,
      workspaceNames: const <String>['personal'],
      runnerLabels: const <String>[],
      approverName: 'laptop',
    ),
  );
  await pumpFrames(world.tester);
}

Future<void> _scanPairingCode(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) => scanPairingCode(world, captures.texts.single);

Future<void> scanPairingCode(PairingUiWorld world, String code) {
  final PairingInvitation invitation = PairingInvitation(
    code: code,
    serverAddress: galleryAppServerStatus.address,
  );
  return world.scan(encodePairingInvitation(invitation));
}

Future<void> _scanOtherCode(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.scan(_otherQrCode);

Future<void> _checkFilledCode(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.readFilledCode(), captures.texts.single);
}

Future<void> _checkNoFilledCode(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.readFilledCode(), isEmpty);
}

Future<void> _checkOpenPage(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPage(captures.texts.single), findsOneWidget);
}

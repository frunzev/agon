import 'package:agent_orchestration/features/devices/pair_device/pairing_invitation.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/devices/pair_device/pairing_code_entry_probe.dart';
import '../support/form_finders.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'machine_roles_ui_world.dart';
import 'page_ui_steps.dart';
import 'pairing_ui_world.dart';

const String _currentServerAddress = 'https://moved.acme.dev';
const String _linkWithoutAddress =
    'agent-orchestration:pair?v=1&code=4F7K2-Q9XMD';
const String _noServerProblem =
    'No app server found on this network, so paste the pairing link';
const Duration _ageOfExpiredCode = Duration(minutes: 5);

final List<PairingUiStep> pairingLinkSteps = <PairingUiStep>[
  const PairingUiStep(
    pattern: 'this device shows the pairing code {string}',
    handler: _showPairingCode,
  ),
  const PairingUiStep(
    pattern: 'the pairing code {string} of this device expired',
    handler: _showExpiredCode,
  ),
  const PairingUiStep(
    pattern: 'the page shows a pairing code other than {string}',
    handler: _checkNewCode,
  ),
  const PairingUiStep(
    pattern: 'the copied link holds the pairing code {string}',
    handler: _checkCopiedCode,
  ),
  const PairingUiStep(
    pattern: 'the copied link holds the address where the app server is now',
    handler: _checkCopiedAddress,
  ),
  const PairingUiStep(
    pattern: 'the user pastes the link of the pairing code {string}',
    handler: _pasteLink,
  ),
  const PairingUiStep(
    pattern: 'the user pastes a pairing link without an address',
    handler: _pasteLinkWithoutAddress,
  ),
  const PairingUiStep(
    pattern: 'the computer pairs with the app server named in the link',
    handler: _checkServerOfPairing,
  ),
  const PairingUiStep(
    pattern: 'no app server is on its network',
    handler: _removeServers,
  ),
  const PairingUiStep(
    pattern:
        'the user enters the pairing code {string} and pairs the computer',
    handler: _enterCodeAndPair,
  ),
];

PairingInvitation _inviteWith(String code) {
  return PairingInvitation(code: code, serverAddress: _currentServerAddress);
}

Future<void> _showPairingCode(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.showPairingCode(
  _inviteWith(captures.texts.single),
  age: Duration.zero,
);

Future<void> _showExpiredCode(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.showPairingCode(
  _inviteWith(captures.texts.single),
  age: _ageOfExpiredCode,
);

Future<void> _checkNewCode(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final PairingSession? session = world.app.dependencies.pairingRepository
      .findActiveSession();
  final String newCode = session!.code;
  expect(newCode, isNot(captures.texts.single));
  expect(find.text(newCode), findsOneWidget);
}

Future<void> _checkCopiedCode(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.readCopiedInvitation().code, captures.texts.single);
}

Future<void> _checkCopiedAddress(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.readCopiedInvitation().serverAddress, _currentServerAddress);
}

Future<void> _pasteLink(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final PairingInvitation invitation = _inviteWith(captures.texts.single);
  return pastePairingLink(world, encodePairingInvitation(invitation));
}

Future<void> _pasteLinkWithoutAddress(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pastePairingLink(world, _linkWithoutAddress);

Future<void> pastePairingLink(PairingUiWorld world, String link) {
  return enterFieldText(world.tester, label: pairingCodeLabel, text: link);
}

Future<void> _checkServerOfPairing(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(await pairThisComputer(world), _currentServerAddress);
}

Future<void> _removeServers(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.joining.joinProblem = _noServerProblem;
}

Future<void> _enterCodeAndPair(
  PairingUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await pastePairingLink(world, captures.texts.single);
  expect(await pairThisComputer(world), isNull);
}

Future<String?> pairThisComputer(PairingUiWorld world) async {
  final String deviceKind = describeThisDeviceKind(computerPlatform);
  await pressOn(world.tester, findPressable('Pair this $deviceKind'));
  return world.joining.joinServerAddresses.single;
}

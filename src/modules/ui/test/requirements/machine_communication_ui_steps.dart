import 'package:agent_orchestration/features/devices/pair_device/fingerprint_words.dart';
import 'package:agent_orchestration/features/devices/pair_device/pairing_code_entry_screen.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/devices/pair_device/pairing_code_entry_probe.dart'
    as setup_probe;
import '../features/devices/pair_device/pairing_flow_harness.dart';
import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/gallery/gallery_pairing.dart';
import '../support/gallery/gallery_workspaces.dart';
import '../support/gallery_startup.dart';
import '../support/widget_harness.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_communication_networks_steps.dart';
import 'machine_communication_other_device_steps.dart';
import 'machine_communication_pair_again_steps.dart';
import 'machine_communication_reach_steps.dart';
import 'machine_communication_terminal_steps.dart';
import 'machine_communication_ui_world.dart';
import 'machine_communication_words_steps.dart';
import 'ui_scenarios.dart';

typedef MachineCommunicationUiStep =
    StepDefinition<MachineCommunicationUiWorld>;

const DeviceRole _joiningRole = DeviceRole.runner;
const String _joiningDeviceKind = 'computer';
const int _fingerprintWordCount = 4;
final RegExp _longPairingCode = RegExp(
  r'^[0-9A-HJKMNP-TV-Z]{5}-[0-9A-HJKMNP-TV-Z]{5}$',
);

Scenario findMachineCommunicationUiScenario(String scenarioName) {
  final List<Scenario> scenarios = selectUiScenarios(
    machineCommunicationFeatureFile,
  );
  for (final Scenario scenario in scenarios) {
    if (scenario.name == scenarioName) {
      return scenario;
    }
  }
  throw StateError('no $uiTag scenario is named "$scenarioName"');
}

List<MachineCommunicationUiStep> listMachineCommunicationUiSteps() {
  return const <MachineCommunicationUiStep>[
    ...machineCommunicationNetworksSteps,
    ...machineCommunicationOtherDeviceSteps,
    ...machineCommunicationPairAgainSteps,
    ...machineCommunicationReachSteps,
    ...machineCommunicationTerminalSteps,
    ...machineCommunicationWordsSteps,
    MachineCommunicationUiStep(
      pattern: 'the client {string} is paired',
      handler: _pairClient,
    ),
    MachineCommunicationUiStep(
      pattern: 'the machine {string} asks to join with a pairing code',
      handler: _askToJoin,
    ),
    MachineCommunicationUiStep(
      pattern: '{string} and {string} show the same four fingerprint words',
      handler: _checkSameWordsShown,
    ),
    MachineCommunicationUiStep(
      pattern: 'the user starts to pair a machine on {string}',
      handler: _startPairing,
    ),
    MachineCommunicationUiStep(
      pattern: '{string} shows a code of ten characters in two groups of five',
      handler: _checkLongCode,
    ),
  ];
}

Future<void> _pairClient(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.clientName = captures.texts.single;
}

Future<void> _askToJoin(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.joiningMachineName = captures.texts.single;
}

Future<void> _startPairing(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await pumpApp(
    world.tester,
    size: desktopSize,
    route: const PairingCodeRoute(),
    dependencies: buildGalleryDependencies(),
  );
  await pumpFrames(world.tester);
}

Future<void> _checkLongCode(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.textContaining(_longPairingCode), findsOneWidget);
}

List<String> _readShownWords(WidgetTester tester) {
  final Finder wordTexts = find.descendant(
    of: find.byType(FingerprintWords),
    matching: find.byType(Text),
  );
  final List<String> shownWords = <String>[];
  for (final Text wordText in tester.widgetList<Text>(wordTexts)) {
    shownWords.add(wordText.data ?? '');
  }
  return shownWords;
}

Future<List<String>> _readApproverWords(
  MachineCommunicationUiWorld world,
) async {
  final PairingRequest request = PairingRequest(
    deviceName: world.joiningMachineName,
    role: _joiningRole,
    keyKind: HardwareKeyKind.secureEnclave,
    codeUsed: galleryPairingSession.code,
    fingerprintWords: world.transcriptWords,
    link: null,
    replacedDeviceName: null,
  );
  await openApprovalPage(
    world.tester,
    size: desktopSize,
    request: request,
    workspaces: galleryWorkspaces,
  );
  return _readShownWords(world.tester);
}

Future<List<String>> _readJoinerWords(
  MachineCommunicationUiWorld world,
) async {
  final setup_probe.ScriptedPairingRepository pairing =
      setup_probe.ScriptedPairingRepository();
  final WaitingJoin waitingJoin = WaitingJoin(
    code: galleryPairingSession.code,
    fingerprintWords: world.transcriptWords,
    wordsAnswer: null,
  );
  pairing.showWaitingJoin(waitingJoin);

  final PairingCodeEntryScreen screen = PairingCodeEntryScreen(
    role: _joiningRole,
    deviceKind: _joiningDeviceKind,
    deviceName: world.joiningMachineName,
    scanner: null,
    hostAppServer: null,
    pairingRepository: pairing,
    networkReachRepository: openGalleryNetworkReach(),
    navigation: AppNavigation(
      initialRoute: const PairingCodeEntryRoute(_joiningRole),
    ),
  );
  await world.tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    world.tester,
    width: desktopWidth,
    child: screen,
  );
  return _readShownWords(world.tester);
}

Future<void> _checkSameWordsShown(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(captures.texts.first, world.clientName);
  expect(captures.texts.last, world.joiningMachineName);

  final List<String> approverWords = await _readApproverWords(world);
  final List<String> joinerWords = await _readJoinerWords(world);

  expect(approverWords, hasLength(_fingerprintWordCount));
  expect(joinerWords, approverWords);
}

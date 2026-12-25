import 'package:agent_orchestration/data/gallery/gallery_pairing.dart';
import 'package:agent_orchestration/data/gallery/gallery_workspaces.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/pairing.dart';
import 'package:agent_orchestration/screens/pairing/fingerprint_words.dart';
import 'package:agent_orchestration/screens/setup/pairing_code_entry_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../screens/pairing/pairing_flow_harness.dart';
import '../screens/setup/pairing_code_entry_probe.dart' as setup_probe;
import '../support/app_harness.dart';
import '../support/widget_harness.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'gherkin/tag_selection.dart';
import 'machine_communication_ui_world.dart';

typedef MachineCommunicationUiStep =
    StepDefinition<MachineCommunicationUiWorld>;

const DeviceRole _joiningRole = DeviceRole.runner;
const String _joiningDeviceKind = 'computer';
const int _fingerprintWordCount = 4;

Scenario findMachineCommunicationUiScenario(String scenarioName) {
  final Feature feature = loadRequirementFeature(
    machineCommunicationFeatureFile,
  );
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    if (scenario.name == scenarioName) {
      return scenario;
    }
  }
  throw StateError('no $uiTag scenario is named "$scenarioName"');
}

List<MachineCommunicationUiStep> listMachineCommunicationUiSteps() {
  return const <MachineCommunicationUiStep>[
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
  );
  pairing.showWaitingJoin(waitingJoin);

  final PairingCodeEntryScreen screen = PairingCodeEntryScreen(
    role: _joiningRole,
    deviceKind: _joiningDeviceKind,
    deviceName: world.joiningMachineName,
    scanner: null,
    hostAppServer: null,
    pairingRepository: pairing,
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

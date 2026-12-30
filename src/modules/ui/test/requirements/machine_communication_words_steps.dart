import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/fingerprint_words.dart';
import 'package:agent_orchestration/features/devices/pair_device/join_words_panel.dart';
import 'package:agent_orchestration/features/devices/pair_device/pairing_code_entry_screen.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../shared/data/node_backed/support/join_words_node.dart';
import '../shared/data/node_backed/support/simulated_pairing_node.dart';
import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/gallery_startup.dart';
import '../support/widget_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_communication_ui_world.dart';

const DeviceRole _joiningRole = DeviceRole.runner;
const String _joiningDeviceKind = 'computer';
const int _accountSeed = 160301;

const List<StepDefinition<MachineCommunicationUiWorld>>
machineCommunicationWordsSteps = <StepDefinition<MachineCommunicationUiWorld>>[
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: '{string} approved the machine {string}',
    handler: _approveOnClient,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: '{string} shows the four fingerprint words',
    handler: _showWords,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: '{string} asks the user whether {string} shows the same words',
    handler: _checkQuestion,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: '{string} has not joined yet',
    handler: _checkNotJoined,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: '{string} asks whether the words match',
    handler: _askAboutWords,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: 'the user answers that they differ',
    handler: _answerDifferent,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: '{string} does not join',
    handler: _checkNotJoined,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: '{string} keeps nothing of that account',
    handler: _checkNothingKept,
  ),
];

Future<void> _approveOnClient(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.clientName = captures.texts.first;
  world.joiningMachineName = captures.texts.last;
}

Future<void> _showWords(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WidgetTester tester = world.tester;
  final JoinWordsNode node = buildJoinWordsNode(
    Random(_accountSeed),
    words: world.transcriptWords,
  );
  final NodeBackedPairingRepository pairing = buildJoinWordsRepository(node);
  addTearDown(pairing.dispose);
  world.openJoin = pairing;
  world.joinWordsNode = node;
  world.joinNavigation = AppNavigation(
    initialRoute: const PairingCodeEntryRoute(_joiningRole),
  );

  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    tester,
    width: desktopWidth,
    child: PairingCodeEntryScreen(
      role: _joiningRole,
      deviceKind: _joiningDeviceKind,
      deviceName: world.joiningMachineName,
      scanner: null,
      hostAppServer: null,
      pairingRepository: pairing,
      networkReachRepository: openGalleryNetworkReach(),
      navigation: world.joinNavigation,
    ),
  );
  await enterFieldText(
    tester,
    label: 'Pairing code',
    text: simulatedDisplayCode,
  );
  await tapVisible(tester, find.text('Pair this $_joiningDeviceKind'));
  await pumpFrames(tester);
}

Future<void> stopOpenJoin(MachineCommunicationUiWorld world) async {
  final NodeBackedPairingRepository? openJoin = world.openJoin;
  if (openJoin?.findWaitingJoin() == null) {
    return;
  }
  openJoin!.answerJoinWords(JoinWordsAnswer.differ);
  await pumpFrames(world.tester);
}

Future<void> _askAboutWords(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.joiningMachineName = captures.texts.single;
  await _showWords(world, captures, table);
}

Future<void> _checkQuestion(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final FingerprintWords shown = world.tester.widget<FingerprintWords>(
    find.byType(FingerprintWords),
  );
  expect(shown.words, world.transcriptWords);
  expect(find.text(wordsQuestionTitle), findsOneWidget);
  expect(find.text(wordsMatchLabel), findsOneWidget);
  expect(find.text(wordsDifferLabel), findsOneWidget);
}

Future<void> _checkNotJoined(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.joinWordsNode.hasAccount, isFalse);
  expect(world.joinNavigation.currentRoute, isA<PairingCodeEntryRoute>());
}

Future<void> _answerDifferent(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapVisible(world.tester, find.text(wordsDifferLabel));
  await pumpFrames(world.tester);
}

Future<void> _checkNothingKept(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.joinWordsNode.commandNames.last, refuseJoinWordsCommand);
  expect(world.joinWordsNode.hasPendingJoin, isFalse);
}

import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'machine_communication_ui_steps.dart';
import 'machine_communication_ui_world.dart';
import 'machine_communication_words_steps.dart';
import 'random_runner_literals.dart';
import 'two_runner_scenarios.dart';

const String _fingerprintScenario =
    'Both machines show the same fingerprint words when pairing';
const String _terminalScenario =
    'A terminal opens on a runner on another network';
const int _fingerprintWordCount = 4;

Future<void> _runMachineCommunicationUiScenario(
  WidgetTester tester,
  Scenario scenario, {
  required List<String> transcriptWords,
}) async {
  final MachineCommunicationUiWorld world = MachineCommunicationUiWorld(
    tester: tester,
    transcriptWords: transcriptWords,
  );
  await runScenario<MachineCommunicationUiWorld>(
    scenario: scenario,
    steps: listMachineCommunicationUiSteps(),
    world: world,
  );
  await stopOpenJoin(world);
}

void main() {
  final Feature feature = loadRequirementFeature(
    machineCommunicationFeatureFile,
  );
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await _runMachineCommunicationUiScenario(
        tester,
        scenario,
        transcriptWords: exampleTranscriptWords,
      );
    });
  }

  testWidgets('test_fingerprint_words_property_both_machines_show_them', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(160101);
    final Scenario scenario = findMachineCommunicationUiScenario(
      _fingerprintScenario,
    );
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Scenario variedScenario = varyLaptopAndOtherRunner(
        random,
        scenario,
        otherRunnerLiteral: 'home-pc',
      );
      final List<String> transcriptWords = randomDistinctTexts(
        random,
        count: _fingerprintWordCount,
        generateText: randomRunnerName,
      );
      await _runMachineCommunicationUiScenario(
        tester,
        variedScenario,
        transcriptWords: transcriptWords,
      );
    }
  });

  testWidgets('test_open_terminal_property_any_runner_takes_commands', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(160102);
    final Scenario scenario = findMachineCommunicationUiScenario(
      _terminalScenario,
    );
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Scenario variedScenario = varyLaptopAndOtherRunner(
        random,
        scenario,
        otherRunnerLiteral: 'office-pc',
      );
      await _runMachineCommunicationUiScenario(
        tester,
        variedScenario,
        transcriptWords: exampleTranscriptWords,
      );
    }
  });
}

import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/literal_variation.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'machine_communication_ui_steps.dart';
import 'machine_communication_ui_world.dart';
import 'random_runner_literals.dart';

const String _fingerprintScenario =
    'Both machines show the same fingerprint words when pairing';
const String _terminalScenario =
    'A terminal opens on a runner on another network';
const int _fingerprintWordCount = 4;

Future<void> _runMachineCommunicationUiScenario(
  WidgetTester tester,
  Scenario scenario, {
  required List<String> transcriptWords,
}) {
  return runScenario<MachineCommunicationUiWorld>(
    scenario: scenario,
    steps: listMachineCommunicationUiSteps(),
    world: MachineCommunicationUiWorld(
      tester: tester,
      transcriptWords: transcriptWords,
    ),
  );
}

void main() {
  final Feature feature = loadRequirementFeature(
    machineCommunicationFeatureFile,
  );
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    final bool waitsForTerminalFeature = scenario.name == _terminalScenario;
    testWidgets(scenario.name, skip: waitsForTerminalFeature, (
      WidgetTester tester,
    ) async {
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
      final List<String> names = randomDistinctTexts(
        random,
        count: 2,
        generateText: randomRunnerName,
      );
      final Scenario variedScenario = varyScenarioLiterals(
        scenario,
        <String, String>{'laptop': names.first, 'home-pc': names.last},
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
}

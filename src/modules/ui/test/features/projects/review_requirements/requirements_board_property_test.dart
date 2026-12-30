import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_filters.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_messages.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_row.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/random_requirements.dart';
import 'support/requirement_board_steps.dart';
import 'support/requirements_board_rig.dart';

const String _allFeaturesLabel = 'All features';
const String _noMatchText = 'No scenario matches these filters.';

List<String> _namesOf(Iterable<RequirementSample> samples) {
  return <String>[
    for (final RequirementSample sample in samples) sample.scenario.name,
  ];
}

Future<List<RequirementSample>> _openSingleRepositoryBoard(
  WidgetTester tester,
  Random random,
) async {
  final RequirementsBoardRig rig = await openRandomBoard(
    tester,
    random,
    repositoryCount: 1,
  );
  return rig.samplesByAddress.values.single;
}

void main() {
  testWidgets('test_build_property_shows_each_written_scenario_in_order', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<RequirementSample> samples = await _openSingleRepositoryBoard(
        tester,
        random,
      );

      expect(tester.takeException(), isNull);
      expect(find.text(loadingText), findsNothing);
      expect(readRowNames(tester), _namesOf(samples));
      for (final RequirementSample sample in samples) {
        final RequirementRow row = readRow(tester, sample.scenario);
        expect(row.scenario.rule, sample.scenario.rule);
        expect(row.scenario.steps, sample.scenario.steps);
        expect(row.findings.checks, sample.findings.checks);
        expect(row.findings.tests, sample.findings.tests);
      }
    }
  });

  testWidgets('test_build_property_all_features_undoes_a_feature_filter', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<RequirementSample> samples = await _openSingleRepositoryBoard(
        tester,
        random,
      );
      final String feature = pickOne(random, samples).scenario.feature;

      await chooseOption<String?>(tester, fieldIndex: 0, label: feature);
      expect(
        readRowNames(tester),
        _namesOf(
          samples.where(
            (RequirementSample sample) => sample.scenario.feature == feature,
          ),
        ),
      );

      await chooseOption<String?>(
        tester,
        fieldIndex: 0,
        label: _allFeaturesLabel,
      );
      expect(readRowNames(tester), _namesOf(samples));
    }
  });

  testWidgets('test_build_property_every_filter_narrows_the_list', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730603);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<RequirementSample> samples = await _openSingleRepositoryBoard(
        tester,
        random,
      );
      final RequirementFilters wanted = RequirementFilters(
        approval: pickOne(random, ApprovalFilter.values),
        importance: pickOne(random, ImportanceFilter.values),
        check: pickOne(random, CheckFilter.values),
        search: pickOne(random, <String>['', 'case 0', 'AGENT']),
      );

      await chooseOption<ApprovalFilter>(
        tester,
        fieldIndex: 0,
        label: wanted.approval.label,
      );
      await chooseOption<ImportanceFilter>(
        tester,
        fieldIndex: 0,
        label: wanted.importance.label,
      );
      await chooseOption<CheckFilter>(
        tester,
        fieldIndex: 0,
        label: wanted.check.label,
      );
      await tester.enterText(find.byType(TextFormField), wanted.search);
      await settleBoard(tester);

      final List<String> expected = _namesOf(
        samples.where(
          (RequirementSample sample) => wanted.matches(
            scenario: sample.scenario,
            review: null,
            findings: sample.findings,
          ),
        ),
      );
      expect(readRowNames(tester), expected);
      expect(
        find.text(_noMatchText),
        expected.isEmpty ? findsOneWidget : findsNothing,
      );
    }
  });

  testWidgets('test_toggle_property_shows_the_steps_only_while_open', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730604);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await openRandomBoard(tester, random, repositoryCount: 1);

      final RequirementScenario scenario = await openRandomRow(tester, random);
      final CodeBlock steps = tester.widget(find.byType(CodeBlock));
      expect(
        <String>[for (final CodeBlockLine line in steps.lines) line.text]
            .join('\n'),
        scenario.steps,
      );

      await toggleRow(tester, scenario);
      expect(find.byType(CodeBlock), findsNothing);
    }
  });

  testWidgets('test_ask_agon_property_names_the_scenario', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(730605);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RequirementsBoardRig rig = await openRandomBoard(
        tester,
        random,
        repositoryCount: 1,
      );
      final RequirementScenario scenario = await openRandomRow(tester, random);

      await tapRowButton(tester, scenario, 'Ask Agon');
      await tapRowButton(tester, scenario, 'Delete');

      expect(rig.askedMessages, <String>[
        buildAskAgonMessage(scenario),
        buildDeleteRequestMessage(scenario),
      ]);
      expect(rig.reviews.saveHold.saveCount, 0);
    }
  });
}

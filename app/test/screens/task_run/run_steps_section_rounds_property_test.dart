import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/run.dart';

import '../../support/random_inputs.dart';
import 'support/pumped_run_steps_sections.dart';
import 'support/run_steps_section_scenes.dart';

const int _mostTapsInASequence = 8;

String _describeToggle(int count, {required String verb}) {
  final String unit = count == 1 ? 'earlier round' : 'earlier rounds';
  return '$verb $count $unit';
}

typedef _FirstToggleTap = ({String tapped, Map<String, bool> before});

Future<_FirstToggleTap> _pumpAndTapChosenToggle(
  WidgetTester tester,
  Random random,
) async {
  final SectionWithChosenRoundsStep scene =
      await pumpSectionWithChosenRoundsStep(tester, random);
  final String tapped = scene.step.name;
  final Map<String, bool> before = readShownRoundStates(tester);

  await tapEarlierRoundsToggle(tester, tapped);

  return (tapped: tapped, before: before);
}

void main() {
  testWidgets(
    'test_run_steps_section_build_step_main_property_toggle_only_with_rounds',
    (WidgetTester tester) async {
      final Random random = seededRandom(115204);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final SectionInputs inputs = await pumpRandomSection(tester, random);

        for (final RunStep step in inputs.run.steps) {
          final int blocks = step.earlierRounds.isEmpty ? 0 : 1;
          expect(findEarlierRoundsBlock(step.name), findsNWidgets(blocks));
        }
      }
    },
  );

  testWidgets(
    'test_run_steps_section_build_step_main_property_toggle_counts_the_rounds',
    (WidgetTester tester) async {
      final Random random = seededRandom(115205);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final SectionInputs inputs = await pumpRandomSectionWithRounds(
          tester,
          random,
        );

        for (final RunStep step in listStepsWithRounds(inputs.run)) {
          final String label = _describeToggle(
            step.earlierRounds.length,
            verb: 'Show',
          );
          expect(
            find.descendant(
              of: findEarlierRoundsBlock(step.name),
              matching: find.text(label),
            ),
            findsOneWidget,
          );
        }
      }
    },
  );

  testWidgets(
    'test_run_steps_section_build_step_main_property_rounds_in_order',
    (WidgetTester tester) async {
      final Random random = seededRandom(115206);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final SectionWithChosenRoundsStep scene =
            await pumpSectionWithChosenRoundsStep(tester, random);
        final RunStep step = scene.step;

        await tapEarlierRoundsToggle(tester, step.name);

        double previousTop = double.negativeInfinity;
        for (int round = 1; round <= step.earlierRounds.length; round += 1) {
          final Finder line = find.descendant(
            of: findEarlierRoundsBlock(step.name),
            matching: find.textContaining(RegExp('^Round $round · ')),
          );
          expect(line, findsOneWidget, reason: 'round $round');
          final double top = tester.getTopLeft(line).dy;
          expect(top, greaterThan(previousTop));
          previousTop = top;
        }
        final String hide = _describeToggle(
          step.earlierRounds.length,
          verb: 'Hide',
        );
        expect(find.text(hide), findsWidgets);
      }
    },
  );

  testWidgets(
    'test_run_steps_section_toggle_earlier_rounds_property_two_taps_restore',
    (WidgetTester tester) async {
      final Random random = seededRandom(115207);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _FirstToggleTap firstTap = await _pumpAndTapChosenToggle(
          tester,
          random,
        );

        await tapEarlierRoundsToggle(tester, firstTap.tapped);

        expect(readShownRoundStates(tester), firstTap.before);
      }
    },
  );

  testWidgets(
    'test_run_steps_section_toggle_earlier_rounds_property_only_that_step',
    (WidgetTester tester) async {
      final Random random = seededRandom(115208);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _FirstToggleTap firstTap = await _pumpAndTapChosenToggle(
          tester,
          random,
        );
        final String tapped = firstTap.tapped;
        final Map<String, bool> before = firstTap.before;

        final Map<String, bool> expected = <String, bool>{
          ...before,
          tapped: !before[tapped]!,
        };
        expect(readShownRoundStates(tester), expected);
      }
    },
  );

  testWidgets(
    'test_run_steps_section_toggle_earlier_rounds_property_matches_set_model',
    (WidgetTester tester) async {
      final Random random = seededRandom(115209);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final SectionInputs inputs = await pumpRandomSectionWithRounds(
          tester,
          random,
        );
        final Set<String> shownModel = <String>{};

        final int taps = random.nextInt(_mostTapsInASequence + 1);
        for (int tap = 0; tap < taps; tap += 1) {
          final String tapped = pickOne(
            random,
            listStepsWithRounds(inputs.run),
          ).name;
          await tapEarlierRoundsToggle(tester, tapped);
          if (!shownModel.remove(tapped)) {
            shownModel.add(tapped);
          }

          final Map<String, bool> states = readShownRoundStates(tester);
          for (final String stepName in states.keys) {
            expect(states[stepName], shownModel.contains(stepName));
          }
        }
      }
    },
  );
}

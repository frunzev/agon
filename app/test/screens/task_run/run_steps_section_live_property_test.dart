import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'support/pumped_run_steps_sections.dart';
import 'support/random_shown_runs.dart';
import 'support/run_steps_section_scenes.dart';

Set<String> _namesWithRounds(Run run) {
  return <String>{
    for (final RunStep step in listStepsWithRounds(run)) step.name,
  };
}

SectionInputs _receiveLiveUpdate(Random random, SectionInputs shown) {
  final Workflow workflow = shown.workflow!;
  final Run updated = buildShownRun(
    random,
    runId: shown.run.id,
    taskId: shown.task.id,
    steps: randomStepsOfWorkflow(random, workflow: workflow, now: galleryNow),
    now: galleryNow,
  );
  return (
    run: updated,
    task: shown.task,
    workflow: workflow,
    shownStep: pickOne(random, updated.steps),
  );
}

typedef _KeptSection = ({Key sectionKey, double width, SectionInputs first});

Future<_KeptSection> _pumpKeptSection(
  WidgetTester tester,
  Random random,
) async {
  final Key sectionKey = UniqueKey();
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  final SectionInputs first = randomSectionInputs(random);
  await pumpScrollableAtWidth(
    tester,
    width: width,
    child: buildSection(first, key: sectionKey),
  );
  return (sectionKey: sectionKey, width: width, first: first);
}

Future<SectionInputs> _pumpLiveUpdate(
  WidgetTester tester,
  Random random,
  _KeptSection kept,
) async {
  final SectionInputs updated = _receiveLiveUpdate(random, kept.first);
  await pumpScrollableAtWidth(
    tester,
    width: kept.width,
    child: buildSection(updated, key: kept.sectionKey),
  );
  return updated;
}

void main() {
  testWidgets(
    'test_run_steps_section_is_showing_earlier_rounds_property_hidden_first',
    (WidgetTester tester) async {
      final Random random = seededRandom(115301);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final SectionInputs inputs = await pumpRandomSection(tester, random);

        for (final String stepName in _namesWithRounds(inputs.run)) {
          expect(isShowingEarlierRounds(tester, stepName), isFalse);
        }
        expect(find.textContaining(RegExp(r'^Round \d+ · ')), findsNothing);
      }
    },
  );

  testWidgets(
    'test_run_steps_section_is_showing_earlier_rounds_property_kept_live',
    (WidgetTester tester) async {
      final Random random = seededRandom(115302);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _KeptSection kept = await _pumpKeptSection(tester, random);
        final SectionInputs first = kept.first;
        final Set<String> toggled = <String>{
          for (final String stepName in _namesWithRounds(first.run))
            if (random.nextBool()) stepName,
        };
        for (final String stepName in toggled) {
          await tapEarlierRoundsToggle(tester, stepName);
        }

        final SectionInputs updated = await _pumpLiveUpdate(
          tester,
          random,
          kept,
        );

        for (final String stepName in _namesWithRounds(updated.run)) {
          expect(
            isShowingEarlierRounds(tester, stepName),
            toggled.contains(stepName),
          );
        }
      }
    },
  );

  testWidgets(
    'test_run_steps_section_is_showing_earlier_rounds_property_new_hidden',
    (WidgetTester tester) async {
      final Random random = seededRandom(115303);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _KeptSection kept = await _pumpKeptSection(tester, random);
        final SectionInputs first = kept.first;
        for (final String stepName in _namesWithRounds(first.run)) {
          await tapEarlierRoundsToggle(tester, stepName);
        }

        final SectionInputs updated = await _pumpLiveUpdate(
          tester,
          random,
          kept,
        );

        final Set<String> gainedRounds = _namesWithRounds(updated.run)
            .difference(_namesWithRounds(first.run));
        for (final String stepName in gainedRounds) {
          expect(isShowingEarlierRounds(tester, stepName), isFalse);
        }
        expect(tester.takeException(), isNull);
      }
    },
  );
}

import 'dart:async';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/library.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/random_nowhere_scopes.dart';
import '../support/held_form_saves.dart';
import '../support/planned_refusal.dart';
import 'skill_form_probe.dart';

const int _largestNameNumber = 100000;

SkillDraft _randomValidSkill(Random random) {
  return SkillDraft(
    name: 'skill-${random.nextInt(_largestNameNumber)}',
    summary: 'Summary ${randomText(random)}'.trim(),
    instructions: 'Steps ${randomText(random)}',
    scope: randomScopeOrNowhere(random),
    usage: pickOne(random, SkillUsage.values),
    improvement: pickOne(random, SkillImprovement.values),
  );
}

Future<SkillFormProbe> _pumpValidForm(
  WidgetTester tester,
  Random random,
) async {
  final SkillFormProbe probe = SkillFormProbe(
    initialSkill: _randomValidSkill(random),
    otherSkills: const <Skill>[],
  );
  await pumpSkillFormProbe(tester, random, probe);
  await tester.pump(settleTime);
  return probe;
}

typedef _HeldSkillSave = ({SkillFormProbe probe, Completer<void> pending});

Future<_HeldSkillSave> _pumpValidFormHoldingSave(
  WidgetTester tester,
  Random random,
) async {
  final SkillFormProbe probe = await _pumpValidForm(tester, random);
  final Completer<void> pending = Completer<void>();
  probe.pendingSave = pending;
  return (probe: probe, pending: pending);
}

List<Object?> _describeSkill(SkillDraft skill) {
  return <Object?>[
    skill.name,
    skill.summary,
    skill.instructions,
    skill.usage,
    skill.improvement,
  ];
}

void main() {
  testWidgets('test_skill_form_submit_property_a_double_tap_saves_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(110301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _HeldSkillSave held = await _pumpValidFormHoldingSave(
        tester,
        random,
      );

      await doubleTapSaveWhileHeld(
        tester,
        saveButton: findSkillFormButton(saveSkillLabel),
        heldSave: held.pending,
      );

      expect(tester.takeException(), isNull);
      expect(held.probe.submitted, hasLength(1));
    }
  });

  testWidgets('test_skill_form_submit_property_buttons_wait_while_saving', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(110302);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _HeldSkillSave held = await _pumpValidFormHoldingSave(
        tester,
        random,
      );

      await tapSaveSkill(tester);

      await expectButtonsWaitForHeldSave(tester, held.pending);
      expect(held.probe.submitted, hasLength(1));
    }
  });

  testWidgets('test_skill_form_submit_property_a_save_after_a_refusal_'
      'sends_the_same_skill', (WidgetTester tester) async {
    final Random random = seededRandom(110303);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final SkillFormProbe probe = await _pumpValidForm(tester, random);
      final ExplainedRefusal planned = randomExplainedRefusal(random);
      probe.refusal.problem = planned.problem;
      await tapSaveSkill(tester);
      expect(find.text(planned.explanation), findsOneWidget);
      probe.refusal.problem = null;

      await tapSaveSkill(tester);

      expect(tester.takeException(), isNull);
      expect(probe.submitted, hasLength(2));
      expect(
        _describeSkill(probe.submitted.last),
        _describeSkill(probe.submitted.first),
      );
      expect(
        _describeSkill(probe.submitted.first),
        _describeSkill(probe.initialSkill),
      );
    }
  });
}

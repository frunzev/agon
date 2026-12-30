import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/desktop/desktop_gate.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/desktop/desktop_refusal.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/desktop_rig.dart';
import 'support/done_once.dart';
import 'support/pretend_computer.dart';
import 'support/random_desktop_steps.dart';
import 'support/refusal_matching.dart';
import 'support/time_passing.dart';

const Duration _long = Duration(hours: 5);
const Duration _tooLong = Duration(minutes: 1);
const int _longestReturnMilliseconds = 1500;
final Duration _waitingLimit = returnCheckPause * mostReturnChecks;
final List<StepPurpose> _askingPurposes = <StepPurpose>[
  for (final StepPurpose purpose in StepPurpose.values)
    if (purpose != StepPurpose.ordinary) purpose,
];

Future<DesktopRig> _openSensitiveScreen(Random random) async {
  final DesktopRig rig = await DesktopRig.openAllowed();
  _showElements(rig.computer, () => randomSensitiveElement(random));
  rig.computer.timeUntilReturn = Duration(
    milliseconds: random.nextInt(_longestReturnMilliseconds),
  );
  return rig;
}

void _showElements(
  PretendComputer computer,
  ScreenElement Function() buildShownElement,
) {
  computer.focusedElement = buildShownElement();
  for (final ScreenPoint place in listPlaces()) {
    computer.elements[place] = buildShownElement();
  }
}

DesktopStep _randomAskingStep(Random random) {
  if (random.nextInt(3) == 0) {
    return randomDoubtfulStep(random);
  }
  return randomStep(random, pickOne(random, _askingPurposes));
}

DesktopStep _randomAskingStepInAnApp(Random random) {
  DesktopStep step = _randomAskingStep(random);
  while (step is OpenApplication) {
    step = _randomAskingStep(random);
  }
  return step;
}

StepAtPlace _randomAskingStepAtPlace(Random random) {
  DesktopStep step = _randomAskingStep(random);
  while (step is! StepAtPlace) {
    step = _randomAskingStep(random);
  }
  return step;
}

Set<String> _listApplicationsOf(DesktopStep step, PretendComputer computer) {
  return switch (step) {
    OpenApplication() => const <String>{},
    StepAtPlace() => <String>{computer.elements[step.point]!.application},
    TypeText() ||
    PressKeys() => <String>{computer.focusedElement!.application},
  };
}

void main() {
  testWidgets('test_carry_out_property_an_approved_step_happens_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7501);
    for (int i = 0; i < propertyIterations * 2; i += 1) {
      final DesktopRig rig = await _openSensitiveScreen(random);
      final DesktopStep step = _randomAskingStep(random);
      final Set<String> applications = _listApplicationsOf(step, rig.computer);
      final Future<void> work = rig.gate.carryOut(step);
      await tester.pump(_long);

      expect(rig.computer.elementInFront, agonPopup);
      expect(rig.computer.isUntouched, isTrue);
      rig.control.approve(rig.control.openQuestion!);
      await pumpUntilOver(tester, work);

      expectDoneOnce(step, rig.computer);
      expect(rig.computer.touchedApplications, applications);
      expect(rig.control.openQuestion, isNull);
    }
  });

  testWidgets('test_carry_out_property_a_denied_step_never_happens', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7502);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openSensitiveScreen(random);
      final Future<void> refusal = expectLater(
        rig.gate.carryOut(_randomAskingStep(random)),
        refusesWith(deniedProblem),
      );
      await tester.pump(_long);

      rig.control.deny(rig.control.openQuestion!);
      await refusal;
      await tester.pump(_long);
      expect(rig.computer.isUntouched, isTrue);
    }
  });

  testWidgets('test_carry_out_property_an_app_that_stays_away_gets_no_step', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7503);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openSensitiveScreen(random);
      rig.computer.timeUntilReturn = random.nextBool() ? null : _tooLong;
      final Future<void> refusal = expectLater(
        rig.gate.carryOut(_randomAskingStepInAnApp(random)),
        refusesWith(applicationNotBackProblem),
      );
      await tester.pump(_long);

      rig.control.approve(rig.control.openQuestion!);
      await tester.pump(_waitingLimit);
      await refusal;
      await tester.pump(_long);
      expect(rig.computer.isUntouched, isTrue);
    }
  });

  testWidgets('test_carry_out_property_a_changed_target_is_asked_again', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7504);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openSensitiveScreen(random);
      final DesktopStep step = _randomAskingStepInAnApp(random);
      final Future<void> work = rig.gate.carryOut(step);
      await tester.pump(_long);

      final DesktopQuestion question = rig.control.openQuestion!;
      final ScreenElement other = buildElement(
        application: 'Mail',
        label: pickOne(random, sensitiveLabels),
      );
      _showElements(rig.computer, () => other);
      rig.control.approve(question);
      await tester.pump(_waitingLimit);
      expect(rig.computer.isUntouched, isTrue);

      final DesktopQuestion nextQuestion = rig.control.openQuestion!;
      expect(nextQuestion, isNot(question));
      rig.control.approve(nextQuestion);
      await pumpUntilOver(tester, work);
      expectDoneOnce(step, rig.computer);
      expect(rig.computer.touchedApplications, <String>{other.application});
    }
  });

  testWidgets('test_carry_out_property_an_own_window_beside_it_is_no_bar', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7505);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openSensitiveScreen(random);
      rig.computer.focusedElement = randomOwnElement(random);
      final StepAtPlace step = _randomAskingStepAtPlace(random);
      final Set<String> applications = _listApplicationsOf(step, rig.computer);
      final Future<void> work = rig.gate.carryOut(step);
      await tester.pump(_long);

      rig.control.approve(rig.control.openQuestion!);
      await pumpUntilOver(tester, work);
      expectDoneOnce(step, rig.computer);
      expect(rig.computer.touchedApplications, applications);
    }
  });

  testWidgets('test_carry_out_property_an_unknown_problem_is_not_hidden', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7507);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openSensitiveScreen(random);
      final ArgumentError problem = ArgumentError(randomText(random));
      final Future<void> failure = expectLater(
        rig.gate.carryOut(_randomAskingStepInAnApp(random)),
        throwsA(same(problem)),
      );
      await tester.pump(_long);

      rig.computer.letTimePass = () async => throw problem;
      rig.control.approve(rig.control.openQuestion!);
      await tester.pump();
      await failure;
      await tester.pump(_long);
      expect(rig.computer.isUntouched, isTrue);
    }
  });

  testWidgets('test_carry_out_property_private_ends_the_way_back', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7506);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openSensitiveScreen(random);
      rig.computer.timeUntilReturn = null;
      final bool isForbidden = random.nextBool();
      final Future<void> refusal = expectLater(
        rig.gate.carryOut(_randomAskingStepInAnApp(random)),
        refusesWith(isForbidden ? controlOffProblem : privateProblem),
      );
      await tester.pump(_long);

      rig.control.approve(rig.control.openQuestion!);
      await tester.pump(returnCheckPause * random.nextInt(mostReturnChecks));
      if (isForbidden) {
        unawaited(rig.control.forbid());
      } else {
        rig.control.turnPrivateOn();
      }
      await tester.pump(returnCheckPause);
      await refusal;
      expect(rig.computer.isUntouched, isTrue);
    }
  });
}

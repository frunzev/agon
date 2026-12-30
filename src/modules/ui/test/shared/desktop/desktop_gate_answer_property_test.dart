import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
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
import 'support/random_desktop_steps.dart';
import 'support/refusal_matching.dart';

const ScreenPoint _place = ScreenPoint(horizontal: 5, vertical: 9);
const Click _clickToSend = Click(point: _place, purpose: StepPurpose.send);
const Duration _long = Duration(hours: 5);

void main() {
  testWidgets('test_carry_out_property_a_question_waits_for_the_user', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7301);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await DesktopRig.openAllowed();
      rig.computer.elements[_place] = randomSensitiveElement(random);
      final Future<void> step = rig.gate.carryOut(_clickToSend);
      final Future<void> completion = expectLater(step, completes);

      await tester.pump(_long);
      final DesktopQuestion question = rig.control.openQuestion!;
      expect(rig.computer.isUntouched, isTrue);

      rig.control.approve(question);
      await completion;
      expect(rig.computer.clickedPlaces, <ScreenPoint>[_place]);
      expect(rig.control.openQuestion, isNull);
    }
  });

  testWidgets('test_carry_out_property_a_denied_step_does_not_happen', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7302);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await DesktopRig.openAllowed();
      rig.computer.elements[_place] = randomSensitiveElement(random);
      final Future<void> refusal = expectLater(
        rig.gate.carryOut(_clickToSend),
        refusesWith(deniedProblem),
      );
      await tester.pump();

      rig.control.deny(rig.control.openQuestion!);
      await refusal;
      expect(rig.computer.isUntouched, isTrue);
      expect(rig.control.openQuestion, isNull);
    }
  });

  testWidgets('test_carry_out_property_an_approval_is_for_one_element', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7303);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await DesktopRig.openAllowed();
      final ScreenElement second = buildElement(
        application: random.nextBool() ? 'Chrome' : 'Notes',
        label: 'Send\nChat with ${pickOne(random, applicationNames)}',
      );
      rig.computer.elements[_place] = buildElement(
        application: 'Chrome',
        label: 'Send\nChat with Anna',
      );
      final Future<void> step = rig.gate.carryOut(_clickToSend);
      await tester.pump();

      final DesktopQuestion question = rig.control.openQuestion!;
      rig.computer.elements[_place] = second;
      rig.control.approve(question);
      await tester.pump();
      expect(rig.computer.isUntouched, isTrue);

      final DesktopQuestion nextQuestion = rig.control.openQuestion!;
      expect(nextQuestion, isNot(question));
      rig.control.approve(nextQuestion);
      await step;
      expect(rig.computer.clickedPlaces, <ScreenPoint>[_place]);
    }
  });

  testWidgets('test_carry_out_property_typing_is_asked_about_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7304);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await DesktopRig.openAllowed();
      final ScreenElement field = randomOrdinaryElement(random);
      rig.computer.focusedElement = field;
      final String text = randomTypedText(random);
      final Future<void> step = rig.gate.carryOut(
        TypeText(text: text, purpose: StepPurpose.send),
      );
      await tester.pump();
      rig.control.approve(rig.control.openQuestion!);
      await step;

      expect(rig.computer.readTypedText(field.application), text);
    }
  });

  testWidgets('test_carry_out_property_a_closed_question_does_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7305);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await DesktopRig.openAllowed();
      final DesktopControl control = rig.control;
      rig.computer.elements[_place] = randomSensitiveElement(random);
      final String problem = pickOne(random, <String>[
        controlOffProblem,
        privateProblem,
        withdrawnProblem,
      ]);
      final Future<void> refusal = expectLater(
        rig.gate.carryOut(_clickToSend),
        refusesWith(problem),
      );
      await tester.pump();

      switch (problem) {
        case controlOffProblem:
          unawaited(control.forbid());
        case privateProblem:
          control.turnPrivateOn();
        default:
          control.withdrawQuestion();
      }
      final DesktopQuestion? questionLeftOpen = control.openQuestion;
      control.withdrawQuestion();
      await refusal;
      expect(questionLeftOpen, isNull);
      expect(rig.computer.isUntouched, isTrue);
    }
  });

  testWidgets('test_take_picture_property_private_ends_with_the_secret', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7306);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await DesktopRig.openAllowed();
      rig.computer.focusedElement = randomSecretElement(random);

      await expectLater(rig.gate.takePicture(), refusesWith(privateProblem));
      expect(rig.control.isPrivate, isTrue);
      rig.control.turnPrivateOff();
      rig.computer.isFocusReadable = random.nextBool();
      await tester.pump(secretFieldCheckPause * 3);
      expect(rig.control.isPrivate, isTrue);

      rig.computer.isFocusReadable = true;
      rig.computer.focusedElement = random.nextBool()
          ? randomOrdinaryElement(random)
          : null;
      await tester.pump(secretFieldCheckPause);
      expect(rig.control.isPrivate, isFalse);
      expect(await rig.gate.takePicture(), isNotEmpty);
    }
  });
}

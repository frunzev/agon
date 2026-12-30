import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/desktop/desktop_refusal.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:agent_orchestration/shared/desktop/typing_parts.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_app_server_refusals.dart';
import '../../support/random_inputs.dart';
import 'support/desktop_rig.dart';
import 'support/done_once.dart';
import 'support/pretend_computer.dart';
import 'support/random_desktop_steps.dart';
import 'support/refusal_matching.dart';

const String _otherApplication = 'Another app';

Future<DesktopRig> _openOrdinaryScreen(Random random) async {
  final DesktopRig rig = await DesktopRig.openAllowed();
  for (final ScreenPoint place in listPlaces()) {
    rig.computer.elements[place] = randomOrdinaryElement(random);
  }
  rig.computer.focusedElement = randomOrdinaryElement(random);
  return rig;
}

void _interruptTyping(DesktopRig rig, String problem) {
  switch (problem) {
    case controlOffProblem:
      unawaited(rig.control.forbid());
    case privateProblem:
      rig.control.turnPrivateOn();
    default:
      rig.computer.focusedElement = buildElement(
        application: _otherApplication,
        label: 'Flights',
      );
  }
}

void main() {
  test('test_carry_out_property_an_ordinary_step_is_done_once', () async {
    final Random random = seededRandom(7401);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openOrdinaryScreen(random);
      final DesktopStep step = randomStep(random, StepPurpose.ordinary);

      await rig.gate.carryOut(step);

      expectDoneOnce(step, rig.computer);
      expect(rig.control.openQuestion, isNull);
    }
  });

  test('test_take_picture_property_an_open_screen_gives_one', () async {
    final Random random = seededRandom(7402);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openOrdinaryScreen(random);
      if (random.nextBool()) {
        rig.computer.focusedElement = randomOwnElement(random);
      }

      expect(await rig.gate.takePicture(), isNotEmpty);
      expect(rig.computer.pictureCount, 1);
    }
  });

  test('test_carry_out_property_nothing_focused_is_not_private', () async {
    final Random random = seededRandom(7403);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openOrdinaryScreen(random);
      rig.computer.focusedElement = null;
      final DesktopStep step = randomStep(random, StepPurpose.ordinary);

      if (step is TypeText || step is PressKeys) {
        await expectLater(
          rig.gate.carryOut(step),
          refusesWith(noFocusProblem),
        );
        expect(rig.computer.isUntouched, isTrue);
      } else {
        await rig.gate.carryOut(step);
        expectDoneOnce(step, rig.computer);
      }
      expect(await rig.gate.takePicture(), isNotEmpty);
      expect(rig.control.isPrivate, isFalse);
    }
  });

  test('test_carry_out_property_an_unreadable_focus_stops_all', () async {
    final Random random = seededRandom(7404);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openOrdinaryScreen(random);
      rig.computer.isFocusReadable = false;

      final String reason = describeRefusalAsShown(unreadableScreenProblem);
      final Matcher refuses = refusesWith('$unreadableFocusProblem. $reason');
      await expectLater(rig.gate.takePicture(), refuses);
      await expectLater(
        rig.gate.carryOut(randomStep(random, StepPurpose.ordinary)),
        refuses,
      );
      expect(rig.computer.isUntouched, isTrue);
    }
  });

  test('test_carry_out_property_own_windows_are_never_touched', () async {
    final Random random = seededRandom(7405);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openOrdinaryScreen(random);
      final ScreenElement own = randomOwnElement(random);
      for (final ScreenPoint place in listPlaces()) {
        rig.computer.elements[place] = own;
      }
      rig.computer.focusedElement = own;
      final DesktopStep step = randomStep(
        random,
        pickOne(random, StepPurpose.values),
      );
      if (step is OpenApplication) {
        continue;
      }

      await expectLater(
        rig.gate.carryOut(step),
        refusesWith(ownWindowProblem),
      );
      expect(rig.computer.isUntouched, isTrue);
    }
  });

  test('test_carry_out_property_typing_stops_in_the_middle', () async {
    final Random random = seededRandom(7406);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DesktopRig rig = await _openOrdinaryScreen(random);
      final String application = rig.computer.focusedElement!.application;
      final List<String> parts = splitIntoTypingParts(
        randomTypedText(random) * 10,
      );
      final int typedPartCount = 1 + random.nextInt(parts.length - 1);
      final String typedText = parts.take(typedPartCount).join();
      final String problem = pickOne(random, <String>[
        controlOffProblem,
        privateProblem,
        otherApplicationProblem,
      ]);
      rig.computer.letTimePass = () async {
        if (rig.computer.readTypedText(application) == typedText) {
          _interruptTyping(rig, problem);
        }
      };

      await expectLater(
        rig.gate.carryOut(
          TypeText(text: parts.join(), purpose: StepPurpose.ordinary),
        ),
        refusesWith(problem),
      );
      expect(rig.computer.readTypedText(application), typedText);
      expect(rig.computer.readTypedText(_otherApplication), isEmpty);
    }
  });
}

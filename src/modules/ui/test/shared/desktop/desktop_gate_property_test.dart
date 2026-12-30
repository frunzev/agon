import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/desktop_rig.dart';
import 'support/gate_watcher.dart';
import 'support/random_desktop_steps.dart';
import 'support/time_passing.dart';

const int _runCount = 150;
const int _stepsPerRun = 20;
const int _mostHops = 6;
const Duration _betweenSteps = Duration(seconds: 1);

final class RandomUser {
  RandomUser({
    required this.random,
    required this.rig,
    required this.watcher,
  }) {
    rig.control.addListener(_startAnswering);
  }

  final Random random;
  final DesktopRig rig;
  final GateWatcher watcher;
  DesktopQuestion? _seenQuestion;

  DesktopControl get _control => rig.control;

  Future<void> interfere() async {
    if (random.nextInt(4) > 0) {
      return;
    }
    if (random.nextBool()) {
      act();
      return;
    }
    unawaited(_actLater());
  }

  Future<void> _actLater() async {
    await _hop();
    act();
  }

  Future<void> _hop() async {
    final int hopCount = random.nextInt(_mostHops);
    for (int i = 0; i < hopCount; i += 1) {
      await Future<void>.value();
    }
  }

  void act() {
    watcher.seeUserAct();
    switch (random.nextInt(12)) {
      case 0:
        unawaited(_control.forbid());
      case 1 || 2 || 3:
        unawaited(_control.allow());
      case 4:
        _control.turnPrivateOn();
      case 5 || 6 || 7:
        _control.turnPrivateOff();
      case 8:
        rig.computer.isFocusReadable = random.nextInt(4) > 0;
      case 9 || 10:
        rig.computer.focusedElement = randomElement(random);
      default:
        rearrangeScreen();
    }
  }

  void rearrangeScreen() {
    for (final ScreenPoint place in listPlaces()) {
      final ScreenElement? element = randomElement(random);
      if (element == null) {
        rig.computer.elements.remove(place);
      } else {
        rig.computer.elements[place] = element;
      }
    }
  }

  void _startAnswering() {
    final DesktopQuestion? question = _control.openQuestion;
    if (question != null && !identical(question, _seenQuestion)) {
      watcher.seeQuestion();
      _seenQuestion = question;
      unawaited(_answer(question));
    }
  }

  Future<void> _answer(DesktopQuestion question) async {
    await _hop();
    await interfere();
    if (!identical(_control.openQuestion, question)) {
      return;
    }
    if (random.nextInt(4) == 0) {
      watcher.seeDenial();
      _control.deny(question);
      return;
    }
    watcher.seeApproval(question);
    _control.approve(question);
  }
}

DesktopStep _pickStep(Random random) {
  return switch (random.nextInt(6)) {
    0 => randomStep(random, pickOne(random, StepPurpose.values)),
    1 => randomDoubtfulStep(random),
    _ => randomStep(random, StepPurpose.ordinary),
  };
}

Future<void> _tryStep(
  Random random,
  DesktopRig rig,
  GateWatcher watcher,
) async {
  try {
    if (random.nextInt(5) == 0) {
      watcher.startPicture();
      await rig.gate.takePicture();
      watcher.seeDeliveredPicture();
      return;
    }
    final DesktopStep step = _pickStep(random);
    watcher.startStep(step);
    await rig.gate.carryOut(step);
  } on Object catch (problem) {
    if (problem is! PeopleFacingRefusal) {
      rethrow;
    }
  }
}

void main() {
  testWidgets('test_carry_out_property_no_forbidden_step_gets_through', (
    WidgetTester tester,
  ) async {
    int touchCount = 0;
    int approvedTouchCount = 0;

    for (int run = 0; run < _runCount; run += 1) {
      final Random random = seededRandom(run);
      final DesktopRig rig = await DesktopRig.openAllowed();
      final GateWatcher watcher = GateWatcher(rig.control);
      final RandomUser user = RandomUser(
        random: random,
        rig: rig,
        watcher: watcher,
      );
      user.rearrangeScreen();
      rig.computer.focusedElement = randomOrdinaryElement(random);
      rig.computer.watcher = watcher;
      rig.computer.letTimePass = user.interfere;

      for (int i = 0; i < _stepsPerRun; i += 1) {
        await pumpUntilOver(tester, _tryStep(random, rig, watcher));
        expect(watcher.violations, isEmpty, reason: 'run $run step $i');
        rig.computer.closePopup();
        user.act();
        await tester.pump(_betweenSteps);
      }

      touchCount += watcher.touchCount;
      approvedTouchCount += watcher.approvedTouchCount;
      await rig.control.forbid();
      await tester.pump(_betweenSteps);
    }

    expect(touchCount, greaterThan(_runCount));
    expect(approvedTouchCount, greaterThan(_runCount ~/ 4));
  });
}

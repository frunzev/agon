import 'dart:async';
import 'dart:typed_data';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/desktop/computer.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question_writing.dart';
import 'package:agent_orchestration/shared/desktop/desktop_refusal.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/label_judging.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/typing_parts.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';

const Duration secretFieldCheckPause = Duration(seconds: 1);
const Duration returnCheckPause = Duration(milliseconds: 50);
const int mostReturnChecks = 40;

typedef _ComputerTouch = Future<void> Function();

final class _Clearance {
  const _Clearance({required this.target, required this.approved});

  final ScreenElement? target;
  final DesktopQuestion? approved;
}

final class DesktopGate {
  const DesktopGate({required Computer computer, required this.control})
    : _computer = computer;

  final Computer _computer;
  final DesktopControl control;

  Future<Uint8List> takePicture() async {
    await _readFocus();
    _requireOpenScreen();
    final Uint8List picture = await _computer.takePicture();
    await _readFocus();
    _requireOpenScreen();
    return picture;
  }

  Future<void> carryOut(
    DesktopStep step, {
    void Function(String activity)? onActivity,
  }) async {
    _Clearance? clearance;
    for (final _ComputerTouch touch in _listTouches(step)) {
      clearance = await _clearTheWay(step, clearance);
      onActivity?.call(describeDesktopActivity(step, clearance.target));
      _requireOpenScreen();
      await touch();
    }
  }

  List<_ComputerTouch> _listTouches(DesktopStep step) {
    return switch (step) {
      OpenApplication(:final String name) => <_ComputerTouch>[
        () => _computer.openApplication(name),
      ],
      MovePointer() => <_ComputerTouch>[
        () => _computer.movePointer(step.point),
      ],
      Click() => <_ComputerTouch>[() => _computer.click(step.point)],
      Scroll(:final int lines) => <_ComputerTouch>[
        () => _computer.scroll(step.point, lines: lines),
      ],
      TypeText(:final String text) => <_ComputerTouch>[
        for (final String part in splitIntoTypingParts(text))
          () => _computer.typeText(part),
      ],
      PressKeys(:final List<String> keys) => <_ComputerTouch>[
        () => _computer.pressKeys(keys),
      ],
    };
  }

  Future<_Clearance> _clearTheWay(
    DesktopStep step,
    _Clearance? earlier,
  ) async {
    DesktopQuestion? approved = earlier?.approved;
    while (true) {
      final ScreenElement? focused = await _readFocus();
      final ScreenElement? target = await _findTarget(step, focused);
      if (earlier != null &&
          earlier.target?.application != target?.application) {
        throw DesktopRefusal(otherApplicationProblem);
      }

      final DesktopQuestion? question = writeDesktopQuestion(step, target);
      if (question == null || question == approved) {
        return _Clearance(target: target, approved: approved);
      }
      _requireOpenScreen();
      await _askUser(question);
      if (target != null) {
        await _bringApplicationBack(step, formerFocus: focused);
      }
      approved = question;
    }
  }

  Future<void> _bringApplicationBack(
    DesktopStep step, {
    required ScreenElement? formerFocus,
  }) async {
    await _computer.bringFormerApplicationToFront();
    for (int check = 0; check < mostReturnChecks; check += 1) {
      _requireOpenScreen();
      if (await _isApplicationBack(step, formerFocus)) {
        return;
      }
      await Future<void>.delayed(returnCheckPause);
    }
    throw DesktopRefusal(applicationNotBackProblem);
  }

  Future<bool> _isApplicationBack(
    DesktopStep step,
    ScreenElement? formerFocus,
  ) async {
    final ScreenElement? focused;
    final ScreenElement? pointed;
    try {
      focused = await _computer.readFocusedElement();
      pointed = step is StepAtPlace
          ? await _computer.findElementAt(step.point)
          : null;
    } on Object catch (problem) {
      if (problem is! PeopleFacingRefusal) {
        rethrow;
      }
      return false;
    }

    final bool isFrontFree =
        _isPartOfThisApp(formerFocus) || !_isPartOfThisApp(focused);
    return isFrontFree && !_isPartOfThisApp(pointed);
  }

  bool _isPartOfThisApp(ScreenElement? element) {
    return element?.isPartOfThisApp ?? false;
  }

  Future<ScreenElement?> _findTarget(
    DesktopStep step,
    ScreenElement? focused,
  ) async {
    final ScreenElement target;
    switch (step) {
      case OpenApplication():
        return null;
      case StepAtPlace():
        target =
            await _computer.findElementAt(step.point) ??
            (throw DesktopRefusal(unreadablePlaceProblem));
      case TypeText() || PressKeys():
        target = focused ?? (throw DesktopRefusal(noFocusProblem));
    }
    if (target.isPartOfThisApp) {
      throw DesktopRefusal(ownWindowProblem);
    }
    return target;
  }

  Future<ScreenElement?> _readFocus() async {
    _requireOpenScreen();
    final ScreenElement? focused = await _readFocusedElement();
    _requireOpenScreen();
    if (focused != null && isSecretField(focused)) {
      control.enterSecretField();
      unawaited(_watchSecretField());
      throw DesktopRefusal(privateProblem);
    }
    return focused;
  }

  Future<ScreenElement?> _readFocusedElement() async {
    try {
      return await _computer.readFocusedElement();
    } on Object catch (problem) {
      final String explanation = describeProblemForPeople(problem) ?? '';
      throw DesktopRefusal('$unreadableFocusProblem. $explanation'.trim());
    }
  }

  void _requireOpenScreen() {
    if (!control.isAllowed) {
      throw DesktopRefusal(controlOffProblem);
    }
    if (control.isPrivate) {
      throw DesktopRefusal(privateProblem);
    }
  }

  Future<void> _askUser(DesktopQuestion question) async {
    switch (await control.ask(question)) {
      case DesktopAnswer.approved:
        return;
      case DesktopAnswer.denied:
        throw DesktopRefusal(deniedProblem);
      case DesktopAnswer.withdrawn:
        _requireOpenScreen();
        throw DesktopRefusal(withdrawnProblem);
    }
  }

  Future<void> _watchSecretField() async {
    while (control.isAtSecretField) {
      await Future<void>.delayed(secretFieldCheckPause);
      if (control.isAtSecretField && !await _isAtSecretField()) {
        control.leaveSecretField();
      }
    }
  }

  Future<bool> _isAtSecretField() async {
    try {
      final ScreenElement? focused = await _computer.readFocusedElement();
      return focused != null && isSecretField(focused);
    } on Object {
      return true;
    }
  }
}

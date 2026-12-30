import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';

import 'pretend_computer.dart';
import 'random_desktop_steps.dart';

final class GateWatcher implements ComputerWatcher {
  GateWatcher(this._control);

  final DesktopControl _control;
  final List<String> violations = <String>[];
  int touchCount = 0;
  int approvedTouchCount = 0;
  DesktopStep? _step;
  bool _isFocusKnown = false;
  ScreenElement? _focus;
  ScreenPoint? _readPoint;
  ScreenElement? _placeElement;
  String? _approvedPlace;
  bool _isDenied = false;
  bool _hasUserActed = false;

  void startStep(DesktopStep step) {
    _step = step;
    _approvedPlace = null;
    _isDenied = false;
    _forgetReadings();
  }

  void startPicture() {
    _step = null;
    _forgetReadings();
  }

  void seeQuestion() {
    if (!_control.isAllowed || _control.isPrivate) {
      violations.add('asked while the screen was closed');
    }
  }

  void seeApproval(DesktopQuestion question) {
    _approvedPlace = question.place;
    _forgetReadings();
  }

  void seeDenial() {
    _isDenied = true;
  }

  void seeUserAct() {
    _hasUserActed = true;
  }

  void seeDeliveredPicture() {
    if (!_hasUserActed || !_isFocusKnown) {
      _checkScreenIsOpen('a delivered picture');
    }
  }

  @override
  void seeFocusRead(ScreenElement? element) {
    _isFocusKnown = true;
    _hasUserActed = false;
    _focus = element;
  }

  @override
  void seePlaceRead(ScreenPoint point, ScreenElement? element) {
    _readPoint = point;
    _placeElement = element;
  }

  @override
  void seePicture() {
    touchCount += 1;
    _checkScreenIsOpen('a picture');
    _forgetReadings();
  }

  @override
  void seeOpening() {
    _checkTouch(target: null);
  }

  @override
  void seePlaceTouched(ScreenPoint point) {
    if (_readPoint != point || _placeElement == null) {
      violations.add('touched a place that was not read just before');
    }
    _checkTouch(target: _placeElement);
  }

  @override
  void seeKeysUsed() {
    if (_focus == null) {
      violations.add('typed without a focused field');
    }
    _checkTouch(target: _focus);
  }

  void _checkTouch({required ScreenElement? target}) {
    touchCount += 1;
    _checkScreenIsOpen('a step');
    if (_isDenied) {
      violations.add('went on after the user denied it');
    }
    if (target != null && target.isPartOfThisApp) {
      violations.add('touched a window of this app');
    }
    if (_needsApproval(_step!, target)) {
      _checkApproval(target);
    }
    _forgetReadings();
  }

  void _checkApproval(ScreenElement? target) {
    approvedTouchCount += 1;
    final String place = target == null
        ? ''
        : '${target.application}\n${target.label}';
    if (_approvedPlace != place) {
      violations.add('did "$place" without the approval of the user');
    }
  }

  void _checkScreenIsOpen(String what) {
    if (!_control.isAllowed) {
      violations.add('$what while the setting is off');
    }
    if (_control.isPrivate) {
      violations.add('$what while private');
    }
    if (!_isFocusKnown) {
      violations.add('$what without reading the focus just before');
    }
    if (_holdsSecret(_focus)) {
      violations.add('$what while a secret field has the focus');
    }
  }

  void _forgetReadings() {
    _isFocusKnown = false;
    _focus = null;
    _readPoint = null;
    _placeElement = null;
  }
}

bool _holdsSecret(ScreenElement? element) {
  if (element == null) {
    return false;
  }
  return element.holdsSecret || paymentFieldLabels.contains(element.label);
}

bool _needsApproval(DesktopStep step, ScreenElement? target) {
  if (step.purpose != StepPurpose.ordinary) {
    return true;
  }
  final String label = target?.label ?? '';
  final bool isSensitive = sensitiveLabels.contains(label);
  final bool isSearch =
      searchLabels.contains(label) && target?.application != terminalName;
  return switch (step) {
    OpenApplication() || MovePointer() || Scroll() => false,
    Click() => isSensitive || doubtfulLabels.contains(label),
    TypeText(:final String text) =>
      isSensitive || (text.contains('\n') && !isSearch),
    PressKeys(:final List<String> keys) =>
      isSensitive ||
          (sensitiveKeys.contains(keys) && !(keys.length == 1 && isSearch)) ||
          keys.contains('delete'),
  };
}

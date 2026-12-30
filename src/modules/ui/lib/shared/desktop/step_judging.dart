import 'package:agent_orchestration/shared/desktop/desktop_keys.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/label_judging.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:agent_orchestration/shared/desktop/typing_parts.dart';

const Set<String> _harmlessShortcutKeys = <String>{
  'a',
  'c',
  'f',
  'l',
  'n',
  't',
  'z',
};

StepPurpose judgeStep(DesktopStep step, ScreenElement? target) {
  final StepPurpose judged = target == null
      ? StepPurpose.ordinary
      : _judgeStepOnTarget(step, target);
  final bool isDoubtful =
      judged == StepPurpose.ordinary || judged == StepPurpose.unclear;
  if (isDoubtful && step.purpose != StepPurpose.ordinary) {
    return step.purpose;
  }
  return judged;
}

StepPurpose _judgeStepOnTarget(DesktopStep step, ScreenElement target) {
  return switch (step) {
    OpenApplication() || MovePointer() || Scroll() => StepPurpose.ordinary,
    Click() => judgePressedElement(target),
    TypeText(:final String text) => _judgeTyping(text, target),
    PressKeys(:final List<String> keys) => _judgeKeys(keys.toSet(), target),
  };
}

StepPurpose _judgeTyping(String text, ScreenElement target) {
  final StepPurpose judged = judgeElement(target);
  if (judged == StepPurpose.ordinary && focusMovingCharacter.hasMatch(text)) {
    return _judgeEnter(target);
  }
  return judged;
}

StepPurpose _judgeKeys(Set<String> keys, ScreenElement target) {
  final StepPurpose judged = judgeElement(target);
  if (judged != StepPurpose.ordinary) {
    return judged;
  }
  if (keys.any(erasingKeys.contains)) {
    return StepPurpose.delete;
  }

  final Set<String> heldKeys = keys.intersection(modifierKeys);
  final Set<String> pressedKeys = keys.difference(modifierKeys);
  if (heldKeys.difference(<String>{shiftKey}).isEmpty) {
    return _judgePlainKeys(pressedKeys, target);
  }
  final bool isHarmlessShortcut =
      heldKeys.length == 1 &&
      <String>{commandKey, controlKey}.containsAll(heldKeys) &&
      _harmlessShortcutKeys.containsAll(pressedKeys);
  return isHarmlessShortcut ? StepPurpose.ordinary : StepPurpose.unclear;
}

StepPurpose _judgePlainKeys(Set<String> keys, ScreenElement target) {
  if (keys.contains(enterKey)) {
    return _judgeEnter(target);
  }
  if (keys.contains(spaceKey)) {
    return judgePressedElement(target);
  }
  return StepPurpose.ordinary;
}

StepPurpose _judgeEnter(ScreenElement target) {
  return isSearchField(target) ? StepPurpose.ordinary : StepPurpose.unclear;
}

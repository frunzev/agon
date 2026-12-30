import 'package:agent_orchestration/shared/desktop/desktop_question.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/label_judging.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/step_judging.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';

DesktopQuestion? writeDesktopQuestion(
  DesktopStep step,
  ScreenElement? target,
) {
  final StepPurpose purpose = judgeStep(step, target);
  if (purpose == StepPurpose.ordinary) {
    return null;
  }
  if (target == null) {
    return DesktopQuestion(
      title: purpose.questionTitle,
      detail: describeDesktopStep(step),
      place: '',
    );
  }

  return DesktopQuestion(
    title: purpose.questionTitle,
    detail: '${describeDesktopStep(step)} ${_nameTarget(step, target)}',
    place: '${target.application}\n${target.label}',
  );
}

String describeDesktopStep(DesktopStep step) {
  return switch (step) {
    OpenApplication(:final String name) => 'Open $name',
    MovePointer() => 'Move',
    Click() => 'Click',
    Scroll() => 'Scroll',
    TypeText(:final String text) => 'Type “$text”',
    PressKeys(:final List<String> keys) => 'Press ${keys.join(' + ')}',
  };
}

String describeDesktopActivity(DesktopStep step, ScreenElement? target) {
  final String activity = switch (step) {
    OpenApplication(:final String name) => 'Opening $name',
    MovePointer() => 'Moving',
    Click() => 'Clicking',
    Scroll() => 'Scrolling',
    TypeText() => 'Typing',
    PressKeys(:final List<String> keys) => 'Pressing ${keys.join(' + ')}',
  };
  if (target == null) {
    return activity;
  }
  return '$activity ${_nameTarget(step, target)}';
}

String _nameTarget(DesktopStep step, ScreenElement target) {
  final String ownLabel = readOwnLabel(target);
  final String targetName = ownLabel.isEmpty
      ? 'something without a name'
      : '“$ownLabel”';
  return '${_nameLink(step)}$targetName in ${target.application}';
}

String _nameLink(DesktopStep step) {
  return switch (step) {
    OpenApplication() || Click() || Scroll() => '',
    MovePointer() => 'to ',
    TypeText() => 'into ',
    PressKeys() => 'in ',
  };
}

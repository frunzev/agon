import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:flutter_test/flutter_test.dart';

import 'pretend_computer.dart';

void expectDoneOnce(DesktopStep step, PretendComputer computer) {
  final String application = computer.focusedElement?.application ?? '';
  switch (step) {
    case OpenApplication(:final String name):
      expect(computer.openedApplications, <String>[name]);
    case MovePointer():
      expect(computer.pointedPlaces, <ScreenPoint>[step.point]);
    case Click():
      expect(computer.clickedPlaces, <ScreenPoint>[step.point]);
    case Scroll(:final int lines):
      expect(computer.scrolledLines, <int>[lines]);
    case TypeText(:final String text):
      expect(computer.readTypedText(application), text);
    case PressKeys(:final List<String> keys):
      expect(computer.pressedKeys, <List<String>>[keys]);
  }
  expect(computer.stepCount, 1);
}

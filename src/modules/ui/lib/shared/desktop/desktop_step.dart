import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';

sealed class DesktopStep {
  const DesktopStep({required this.purpose});

  final StepPurpose purpose;
}

final class OpenApplication extends DesktopStep {
  const OpenApplication({required this.name, required super.purpose});

  final String name;
}

sealed class StepAtPlace extends DesktopStep {
  const StepAtPlace({required this.point, required super.purpose});

  final ScreenPoint point;
}

final class MovePointer extends StepAtPlace {
  const MovePointer({required super.point, required super.purpose});
}

final class Click extends StepAtPlace {
  const Click({required super.point, required super.purpose});
}

final class Scroll extends StepAtPlace {
  const Scroll({
    required this.lines,
    required super.point,
    required super.purpose,
  });

  final int lines;
}

final class TypeText extends DesktopStep {
  const TypeText({required this.text, required super.purpose});

  final String text;
}

final class PressKeys extends DesktopStep {
  PressKeys({required List<String> keys, required super.purpose})
    : keys = List<String>.unmodifiable(keys);

  final List<String> keys;
}

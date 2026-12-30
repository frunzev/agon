import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';

JsonObject writeStepAsAgon(DesktopStep step) {
  return <String, Object?>{
    'purpose': step.purpose.wireName,
    if (step is StepAtPlace) ...<String, Object?>{
      'x': step.point.horizontal,
      'y': step.point.vertical,
    },
    ...switch (step) {
      OpenApplication(:final String name) => <String, Object?>{
        'command': 'open_application',
        'name': name,
      },
      MovePointer() => <String, Object?>{'command': 'move_pointer'},
      Click() => <String, Object?>{'command': 'click'},
      Scroll(:final int lines) => <String, Object?>{
        'command': 'scroll',
        'lines': lines,
      },
      TypeText(:final String text) => <String, Object?>{
        'command': 'type_text',
        'text': text,
      },
      PressKeys(:final List<String> keys) => <String, Object?>{
        'command': 'press_keys',
        'keys': keys,
      },
    },
  };
}

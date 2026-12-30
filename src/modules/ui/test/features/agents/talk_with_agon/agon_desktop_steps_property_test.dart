import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command_list.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/desktop/support/random_desktop_steps.dart';
import '../../../support/desktop_step_arguments.dart';
import '../../../support/random_inputs.dart';

const String _purposeField = 'purpose';

DesktopStep _readStep(JsonObject action) {
  final AgonCommand? command = agonCommands[action['command']];
  return (command! as UseComputerCommand).readStep(action);
}

void _expectSameStep(DesktopStep read, DesktopStep written) {
  expect(read.runtimeType, written.runtimeType);
  expect(read.purpose, written.purpose);
  expect(writeStepAsAgon(read), writeStepAsAgon(written));
}

void main() {
  test('test_read_step_property_reads_what_agon_wrote', () {
    final Random random = seededRandom(7601);
    for (int i = 0; i < propertyIterations * 4; i += 1) {
      final DesktopStep step = randomStep(
        random,
        pickOne(random, StepPurpose.values),
      );

      _expectSameStep(_readStep(writeStepAsAgon(step)), step);
    }
  });

  test('test_read_step_property_every_step_must_name_its_purpose', () {
    final Random random = seededRandom(7602);
    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject action = writeStepAsAgon(
        randomStep(random, StepPurpose.ordinary),
      );
      final JsonObject withoutPurpose = JsonObject.of(action)
        ..remove(_purposeField);
      final JsonObject withOtherPurpose = <String, Object?>{
        ...action,
        _purposeField: randomText(random),
      };

      expect(() => _readStep(withoutPurpose), throwsFormatException);
      expect(() => _readStep(withOtherPurpose), throwsFormatException);
    }
  });

  test('test_read_open_application_property_takes_no_path_or_option', () {
    final Random random = seededRandom(7603);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String application = pickOne(random, applicationNames);
      final String notAName = pickOne(random, <String>[
        '/Applications/$application.app',
        '../$application',
        '-a $application',
        '--$application',
        '$application\n',
        '$application; $application',
        r'$application',
        ' $application',
        '',
      ]);

      expect(
        () => _readStep(<String, Object?>{
          'command': 'open_application',
          'name': notAName,
          _purposeField: 'ordinary',
        }),
        throwsFormatException,
        reason: notAName,
      );
    }
  });

  test('test_read_type_text_property_takes_only_what_can_be_typed', () {
    final Random random = seededRandom(7604);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String text = randomTypedText(random);
      final String control = String.fromCharCode(
        pickOne(random, <int>[0, 3, 4, 8, 9, 13, 27, 127]),
      );
      final String wrongText = pickOne(random, <String>[
        '$text$control',
        '$control$text',
        '',
      ]);

      expect(
        () => _readStep(<String, Object?>{
          'command': 'type_text',
          'text': wrongText,
          _purposeField: 'ordinary',
        }),
        throwsFormatException,
      );
    }
  });

  test('test_read_press_keys_property_takes_one_known_key', () {
    final Random random = seededRandom(7605);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> keys = pickOne(random, ordinaryKeys);
      final List<String> wrongKeys = pickOne(random, <List<String>>[
        <String>[],
        <String>['shift'],
        <String>['command', 'option'],
        <String>[...keys, 'enter'],
        <String>[...keys, 'power'],
        <String>['Enter'],
        <String>[randomWordPhrase(random)],
      ]);

      expect(
        () => _readStep(<String, Object?>{
          'command': 'press_keys',
          'keys': wrongKeys,
          _purposeField: 'ordinary',
        }),
        throwsFormatException,
        reason: '$wrongKeys',
      );
    }
  });

  test('test_read_click_property_takes_only_places_on_the_screen', () {
    final Random random = seededRandom(7606);
    for (int i = 0; i < propertyIterations; i += 1) {
      final ScreenPoint point = randomPlace(random);
      final Object? wrongNumber = pickOne(random, <Object?>[
        -1 - random.nextInt(propertyIterations),
        1.5,
        '3',
        null,
      ]);

      expect(
        () => _readStep(<String, Object?>{
          'command': pickOne(random, <String>[
            'click',
            'scroll',
            'move_pointer',
          ]),
          'x': wrongNumber,
          'y': point.vertical,
          'lines': 1,
          _purposeField: 'ordinary',
        }),
        throwsFormatException,
      );
    }
  });
}

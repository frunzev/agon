import 'dart:math';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/desktop/native/channel_computer.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/scripted_native_side.dart';

typedef _ComputerUse = Future<void> Function();

const MethodChannel _channel = MethodChannel('test/computer');
const ChannelComputer _computer = ChannelComputer(channel: _channel);
const int _screenSide = 4000;
const List<String> _keyNames = <String>['command', 'shift', 'enter', 'a'];

ScreenPoint _randomPoint(Random random) {
  return ScreenPoint(
    horizontal: random.nextInt(_screenSide),
    vertical: random.nextInt(_screenSide),
  );
}

Map<String, Object> _writePoint(ScreenPoint point) {
  return <String, Object>{'x': point.horizontal, 'y': point.vertical};
}

Map<String, Object> _writeRandomElement(Random random) {
  return <String, Object>{
    'application': randomWordPhrase(random),
    'label': randomText(random),
    'isPartOfThisApp': random.nextBool(),
    'holdsSecret': random.nextBool(),
  };
}

Map<String, Object> _readBack(ScreenElement element) {
  return <String, Object>{
    'application': element.application,
    'label': element.label,
    'isPartOfThisApp': element.isPartOfThisApp,
    'holdsSecret': element.holdsSecret,
  };
}

ScriptedNativeSide _listen() => ScriptedNativeSide(_channel)..listen();

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test(
    'test_channel_computer_property_every_step_arrives_with_its_values',
    () async {
      final Random random = seededRandom(6101);
      final ScriptedNativeSide nativeSide = _listen();

      for (int i = 0; i < propertyIterations; i += 1) {
        final ScreenPoint point = _randomPoint(random);
        final String text = randomText(random);
        final int lines = random.nextInt(40) - 20;
        final List<String> keys = <String>[
          pickOne(random, _keyNames),
          pickOne(random, _keyNames),
        ];
        final Map<MethodCall, _ComputerUse> uses = <MethodCall, _ComputerUse>{
          const MethodCall('bringFormerApplicationToFront'):
              _computer.bringFormerApplicationToFront,
          MethodCall('openApplication', <String, Object>{'name': text}): () =>
              _computer.openApplication(text),
          MethodCall('movePointer', _writePoint(point)): () =>
              _computer.movePointer(point),
          MethodCall('click', _writePoint(point)): () =>
              _computer.click(point),
          MethodCall('typeText', <String, Object>{'text': text}): () =>
              _computer.typeText(text),
          MethodCall('pressKeys', <String, Object>{'keys': keys}): () =>
              _computer.pressKeys(keys),
          MethodCall('scroll', <String, Object>{
            ..._writePoint(point),
            'lines': lines,
          }): () =>
              _computer.scroll(point, lines: lines),
        };

        for (final MapEntry<MethodCall, _ComputerUse> use in uses.entries) {
          nativeSide.calls.clear();
          await use.value();
          final MethodCall sent = nativeSide.calls.single;
          expect(sent.method, use.key.method);
          expect(sent.arguments, use.key.arguments);
        }
      }
    },
  );

  test('test_take_picture_property_gives_the_bytes_unchanged', () async {
    final Random random = seededRandom(6102);
    final ScriptedNativeSide nativeSide = _listen();

    for (int i = 0; i < propertyIterations; i += 1) {
      final Uint8List picture = Uint8List.fromList(
        randomText(random).codeUnits,
      );
      nativeSide.reply = picture;

      expect(await _computer.takePicture(), picture);
    }
  });

  test('test_read_element_property_keeps_every_fact', () async {
    final Random random = seededRandom(6103);
    final ScriptedNativeSide nativeSide = _listen();

    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, Object> written = _writeRandomElement(random);
      nativeSide.reply = random.nextInt(4) == 0 ? null : written;
      final Object? expected = nativeSide.reply;

      final ScreenElement? focused = await _computer.readFocusedElement();
      final ScreenElement? pointed = await _computer.findElementAt(
        _randomPoint(random),
      );

      expect(focused == null ? null : _readBack(focused), expected);
      expect(pointed == null ? null : _readBack(pointed), expected);
    }
  });

  test(
    'test_channel_computer_property_a_native_failure_is_said_to_people',
    () async {
      final Random random = seededRandom(6104);
      final ScriptedNativeSide nativeSide = _listen();
      final List<_ComputerUse> uses = <_ComputerUse>[
        _computer.takePicture,
        _computer.readFocusedElement,
        () => _computer.findElementAt(_randomPoint(random)),
        () => _computer.click(_randomPoint(random)),
        () => _computer.typeText(randomText(random)),
      ];

      for (int i = 0; i < propertyIterations; i += 1) {
        final String problem = 'Allow Agon ${randomText(random)}';
        nativeSide.failure = PlatformException(
          code: 'computer',
          message: problem,
        );

        await expectLater(
          pickOne(random, uses)(),
          throwsA(
            isA<PeopleFacingRefusal>().having(
              (PeopleFacingRefusal refusal) => refusal.message,
              'message',
              problem,
            ),
          ),
        );
      }
    },
  );
}

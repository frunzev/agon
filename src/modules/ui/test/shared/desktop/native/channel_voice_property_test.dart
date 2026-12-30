import 'dart:math';

import 'package:agent_orchestration/shared/desktop/native/channel_voice.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/scripted_native_side.dart';

const MethodChannel _channel = MethodChannel('test/voice');

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test(
    'test_start_listening_property_hears_every_text_until_it_is_stopped',
    () async {
      final Random random = seededRandom(6201);
      final ScriptedNativeSide nativeSide = ScriptedNativeSide(_channel)
        ..listen();
      const ChannelVoice voice = ChannelVoice(channel: _channel);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<String> spoken = <String>[
          for (int word = 0; word <= random.nextInt(5); word += 1)
            randomText(random),
        ];
        final List<String> heard = <String>[];
        final List<String> problems = <String>[];

        await voice.startListening(onHeard: heard.add, onFailed: problems.add);
        for (final String text in spoken) {
          await nativeSide.callApp('heard', text);
        }
        await nativeSide.callApp('failed', 'no microphone');
        await nativeSide.callApp('other', randomText(random));
        await voice.stopListening();
        await nativeSide.callApp('heard', 'too late');

        expect(heard, spoken);
        expect(problems, <String>['no microphone']);
      }
    },
  );

  test('test_channel_voice_property_no_recording_reaches_the_app', () async {
    final Random random = seededRandom(6202);
    final ScriptedNativeSide nativeSide = ScriptedNativeSide(_channel)
      ..listen();
    const ChannelVoice voice = ChannelVoice(channel: _channel);

    for (int i = 0; i < propertyIterations; i += 1) {
      await voice.startListening(onHeard: (_) {}, onFailed: (_) {});
      await nativeSide.callApp('heard', randomText(random));
      await voice.stopListening();
    }

    for (final MethodCall call in nativeSide.calls) {
      expect(call.arguments, isNull);
    }
  });
}

import 'dart:math';

import 'package:agent_orchestration/shared/desktop/agon_pictures.dart';
import 'package:agent_orchestration/shared/desktop/native/channel_desktop_surface.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/scripted_native_side.dart';

const MethodChannel _channel = MethodChannel('test/desktop_surface');

Uint8List _randomPicture(Random random) {
  return Uint8List.fromList(randomText(random).codeUnits);
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test('test_show_round_button_property_sends_both_pictures', () async {
    final Random random = seededRandom(6301);
    final ScriptedNativeSide nativeSide = ScriptedNativeSide(_channel)
      ..listen();
    const ChannelDesktopSurface surface = ChannelDesktopSurface(
      channel: _channel,
    );

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonPictures pictures = AgonPictures(
        roundButton: _randomPicture(random),
        cursor: _randomPicture(random),
      );
      nativeSide.calls.clear();

      await surface.showRoundButton(pictures);
      await surface.hideRoundButton();
      await surface.askForAccess();

      expect(nativeSide.calls.map((MethodCall call) => call.method), <String>[
        'showRoundButton',
        'hideRoundButton',
        'askForAccess',
      ]);
      expect(nativeSide.calls.first.arguments, <String, Object>{
        'button': pictures.roundButton,
        'cursor': pictures.cursor,
      });
    }
  });

  test('test_listen_to_round_button_property_hears_only_presses', () async {
    final Random random = seededRandom(6302);
    final ScriptedNativeSide nativeSide = ScriptedNativeSide(_channel)
      ..listen();
    const ChannelDesktopSurface surface = ChannelDesktopSurface(
      channel: _channel,
    );
    int pressCount = 0;
    surface.listenToRoundButton(() => pressCount += 1);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int earlierCount = pressCount;
      final int presses = random.nextInt(4);
      for (int press = 0; press < presses; press += 1) {
        await nativeSide.callApp('roundButtonPressed');
      }
      await nativeSide.callApp('other ${randomText(random)}');
      expect(pressCount, earlierCount + presses);
    }
  });
}

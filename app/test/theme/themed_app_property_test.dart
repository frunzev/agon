import 'dart:math';

import 'package:agent_orchestration/data/appearance_setting.dart';
import 'package:agent_orchestration/data/fakes/fake_appearance_store.dart';
import 'package:agent_orchestration/data/models/appearance.dart';
import 'package:agent_orchestration/theme/themed_app.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';

const Key _homeKey = Key('home');
const Widget _home = SizedBox(key: _homeKey);

Brightness _readShownBrightness(WidgetTester tester) {
  return Theme.of(tester.element(find.byKey(_homeKey))).brightness;
}

Brightness _expectedBrightness(Appearance appearance, Brightness ofDevice) {
  return switch (appearance) {
    Appearance.dark => Brightness.dark,
    Appearance.light => Brightness.light,
    Appearance.sameAsDevice => ofDevice,
  };
}

Brightness _useRandomDeviceBrightness(WidgetTester tester, Random random) {
  final Brightness ofDevice = pickOne(random, Brightness.values);
  tester.platformDispatcher.platformBrightnessTestValue = ofDevice;
  addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
  return ofDevice;
}

void main() {
  testWidgets('test_themed_app_property_follows_every_choice', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88341);
    final AppearanceSetting setting = AppearanceSetting(FakeAppearanceStore());
    await tester.pumpWidget(
      ThemedApp(home: _home, appearanceSetting: setting),
    );

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final Brightness ofDevice = _useRandomDeviceBrightness(tester, random);
      final Appearance chosen = pickOne(random, Appearance.values);

      await setting.choose(chosen);
      await tester.pump();

      expect(
        _readShownBrightness(tester),
        _expectedBrightness(chosen, ofDevice),
      );
    }
  });

  testWidgets('test_themed_app_property_without_a_setting_is_the_default', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88342);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Brightness ofDevice = _useRandomDeviceBrightness(tester, random);
      final GlobalKey<ScaffoldMessengerState> messengerKey =
          GlobalKey<ScaffoldMessengerState>();

      await tester.pumpWidget(
        ThemedApp(home: _home, messengerKey: messengerKey),
      );
      await tester.pump();

      expect(
        _readShownBrightness(tester),
        _expectedBrightness(defaultAppearance, ofDevice),
      );
      expect(messengerKey.currentState, isNotNull);
    }
  });
}

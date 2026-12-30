import 'dart:math';

import 'package:agent_orchestration/features/main_window/windows/title_bar_appearance.dart';
import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes/fake_appearance_store.dart';
import '../../../support/random_inputs.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test('test_start_property_shows_the_first_and_every_next_choice', () async {
    final Random random = seededRandom(88331);
    final TestDefaultBinaryMessenger messenger =
        TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
    final List<Object?> shownNames = <Object?>[];
    messenger.setMockMethodCallHandler(windowChannel, (MethodCall call) async {
      expect(call.method, showAppearanceMethod);
      shownNames.add(call.arguments);
      return null;
    });
    addTearDown(() => messenger.setMockMethodCallHandler(windowChannel, null));
    final Appearance first = pickOne(random, Appearance.values);
    final AppearanceSetting setting = AppearanceSetting(
      FakeAppearanceStore(),
      first,
    );

    TitleBarAppearance(setting).start();
    final List<String> chosenNames = <String>[first.wireName];
    for (int i = 0; i < propertyIterations; i += 1) {
      final Appearance chosen = pickOne(random, Appearance.values);
      chosenNames.add(chosen.wireName);
      await setting.choose(chosen);
    }
    await pumpEventQueue();

    expect(shownNames, chosenNames);
  });
}

import 'dart:math';

import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../../support/random_inputs.dart';

const String _storedKey = 'appearance';

void main() {
  tearDown(() => SharedPreferences.setMockInitialValues(<String, Object>{}));

  test('test_save_appearance_property_round_trips', () async {
    final Random random = seededRandom(88241);
    SharedPreferences.setMockInitialValues(<String, Object>{});
    const SharedPreferencesAppearanceStore Function() openStore =
        SharedPreferencesAppearanceStore.new;
    expect(await openStore().readAppearance(), isNull);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Appearance appearance = pickOne(random, Appearance.values);

      await openStore().saveAppearance(appearance);

      expect(await openStore().readAppearance(), appearance);
    }
  });

  test('test_read_appearance_property_refuses_an_unknown_name', () async {
    final Random random = seededRandom(88242);

    for (int i = 0; i < propertyIterations; i += 1) {
      SharedPreferences.setMockInitialValues(<String, Object>{
        _storedKey: 'unknown ${randomText(random)}',
      });
      const SharedPreferencesAppearanceStore store =
          SharedPreferencesAppearanceStore();

      await expectLater(store.readAppearance(), throwsFormatException);
    }
  });
}

import 'dart:math';

import 'package:agent_orchestration/data/appearance_setting.dart';
import 'package:agent_orchestration/data/fakes/fake_appearance_store.dart';
import 'package:agent_orchestration/data/models/appearance.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';

void main() {
  test('test_load_property_starts_with_the_saved_appearance', () async {
    final Random random = seededRandom(88231);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeAppearanceStore store = FakeAppearanceStore();
      final AppearanceSetting first = await AppearanceSetting.load(store);
      expect(first.appearance, defaultAppearance);

      final Appearance saved = pickOne(random, Appearance.values);
      await store.saveAppearance(saved);
      final AppearanceSetting second = await AppearanceSetting.load(store);

      expect(second.appearance, saved);
    }
  });

  test('test_choose_property_is_told_at_once_and_kept', () async {
    final Random random = seededRandom(88232);
    final FakeAppearanceStore store = FakeAppearanceStore();
    final AppearanceSetting setting = AppearanceSetting(store);
    final List<Appearance> told = <Appearance>[];
    setting.addListener(() => told.add(setting.appearance));

    for (int i = 0; i < propertyIterations; i += 1) {
      final Appearance chosen = pickOne(random, Appearance.values);

      final Future<void> saving = setting.choose(chosen);
      expect(told, hasLength(i + 1));
      expect(told.last, chosen);

      await saving;
      final AppearanceSetting reopened = await AppearanceSetting.load(store);
      expect(reopened.appearance, chosen);
    }
  });
}

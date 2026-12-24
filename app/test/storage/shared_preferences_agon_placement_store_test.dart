import 'dart:math';

import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../support/random_inputs.dart';

void main() {
  test('test_save_placement_property_round_trips', () async {
    final Random random = seededRandom(10061);
    SharedPreferences.setMockInitialValues(<String, Object>{});
    const SharedPreferencesAgonPlacementStore Function() openStore =
        SharedPreferencesAgonPlacementStore.new;
    final SharedPreferencesAgonPlacementStore store = openStore();
    expect(await store.readPlacement(), isNull);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonPlacement placement = pickOne(random, AgonPlacement.values);

      await store.savePlacement(placement);

      expect(await openStore().readPlacement(), placement);
    }
  });

  test('test_decode_property_the_former_both_becomes_a_popup', () async {
    SharedPreferences.setMockInitialValues(<String, Object>{
      'agon_placement': 'both',
    });
    const SharedPreferencesAgonPlacementStore store =
        SharedPreferencesAgonPlacementStore();

    expect(await store.readPlacement(), AgonPlacement.popup);
    for (final AgonPlacement placement in AgonPlacement.values) {
      expect(AgonPlacement.decode(placement.wireName), placement);
    }
  });
}

import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agon_placement.dart';
import 'package:agent_orchestration/shared/storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../../support/random_inputs.dart';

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

  test('test_decode_property_former_places_become_a_popup', () async {
    const SharedPreferencesAgonPlacementStore store =
        SharedPreferencesAgonPlacementStore();

    for (final String formerName in const <String>['both', 'bottom']) {
      SharedPreferences.setMockInitialValues(<String, Object>{
        'agon_placement': formerName,
      });
      expect(await store.readPlacement(), AgonPlacement.popup);
    }
    for (final AgonPlacement placement in AgonPlacement.values) {
      expect(AgonPlacement.decode(placement.wireName), placement);
    }
  });
}

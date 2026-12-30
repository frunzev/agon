import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../../support/random_inputs.dart';
import '../bridge/support/random_agent_choice_json.dart';

void main() {
  test('test_save_choice_property_round_trips', () async {
    final Random random = seededRandom(10071);
    SharedPreferences.setMockInitialValues(<String, Object>{});
    const SharedPreferencesAgentChoiceStore Function() openStore =
        SharedPreferencesAgentChoiceStore.new;
    final SharedPreferencesAgentChoiceStore store = openStore();
    expect(await store.readChoice(), isNull);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentChoice choice = randomAgentChoice(random);

      await store.saveChoice(choice);

      expect(await openStore().readChoice(), choice);
    }
  });
}

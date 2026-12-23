import 'dart:math';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../support/random_inputs.dart';

const String _deviceRoleKey = 'device_role';

void main() {
  test('test_read_remembered_role_property_nothing_before_a_role', () async {
    SharedPreferences.setMockInitialValues(<String, Object>{});
    const SharedPreferencesDeviceRoleStore store =
        SharedPreferencesDeviceRoleStore();

    expect(await store.readRememberedRole(), isNull);
  });

  test('test_remember_role_property_round_trips', () async {
    final Random random = seededRandom(10055);
    SharedPreferences.setMockInitialValues(<String, Object>{});
    const SharedPreferencesDeviceRoleStore Function() openStore =
        SharedPreferencesDeviceRoleStore.new;
    final SharedPreferencesDeviceRoleStore store = openStore();

    for (int i = 0; i < propertyIterations; i += 1) {
      final DeviceRole role = pickOne(random, DeviceRole.values);

      await store.rememberRole(role);

      expect(await openStore().readRememberedRole(), role);
    }
  });

  test('test_forget_role_property_leaves_nothing_remembered', () async {
    final Random random = seededRandom(10056);
    SharedPreferences.setMockInitialValues(<String, Object>{});
    const SharedPreferencesDeviceRoleStore store =
        SharedPreferencesDeviceRoleStore();

    for (int i = 0; i < propertyIterations; i += 1) {
      await store.rememberRole(pickOne(random, DeviceRole.values));

      await store.forgetRole();

      expect(await store.readRememberedRole(), isNull);
    }
  });

  test('test_read_remembered_role_property_rejects_unknown_text', () async {
    final Random random = seededRandom(10057);
    final Set<String> wireNames = <String>{
      for (final DeviceRole role in DeviceRole.values) role.wireName,
    };
    const SharedPreferencesDeviceRoleStore store =
        SharedPreferencesDeviceRoleStore();

    for (int i = 0; i < propertyIterations; i += 1) {
      final String storedText = randomText(random);
      if (wireNames.contains(storedText)) {
        continue;
      }
      SharedPreferences.setMockInitialValues(<String, Object>{
        _deviceRoleKey: storedText,
      });

      await expectLater(store.readRememberedRole(), throwsFormatException);
    }
  });
}

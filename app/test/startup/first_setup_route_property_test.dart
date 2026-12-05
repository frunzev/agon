import 'dart:math';

import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/screens/setup/server_hosting.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/startup/first_setup_route.dart';

import '../support/random_inputs.dart';

void main() {
  test('a computer asks for the role and a phone is set up as a client', () {
    expect(
      chooseFirstSetupRoute(TargetPlatform.macOS),
      const SetupRoleRoute(),
    );
    expect(
      chooseFirstSetupRoute(TargetPlatform.iOS),
      const PairingCodeEntryRoute(DeviceRole.client),
    );
  });

  test('test_choose_first_setup_route_property_asks_only_with_a_choice', () {
    final Random random = seededRandom(150201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TargetPlatform platform = pickOne(random, TargetPlatform.values);
      final List<DeviceRole> roles = listSetupRoles(platform);

      final AppRoute firstRoute = chooseFirstSetupRoute(platform);

      if (roles.length == 1) {
        expect(firstRoute, PairingCodeEntryRoute(roles.single));
      } else {
        expect(firstRoute, const SetupRoleRoute(), reason: platform.name);
      }
    }
  });
}

import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/server_hosting.dart';
import 'package:agent_orchestration/features/main_window/startup/first_setup_route.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

void main() {
  test('test_choose_first_setup_route_property_asks_only_with_a_choice', () {
    final Random random = seededRandom(150201);
    const AppRoute Function() buildRoleRoute = SetupRoleRoute.new;

    for (int i = 0; i < propertyIterations; i += 1) {
      final TargetPlatform platform = pickOne(random, TargetPlatform.values);
      final List<DeviceRole> roles = listSetupRoles(platform);

      final AppRoute firstRoute = chooseFirstSetupRoute(platform);

      if (roles.length == 1) {
        expect(firstRoute, PairingCodeEntryRoute(roles.single));
      } else {
        expect(firstRoute, buildRoleRoute(), reason: platform.name);
      }
    }
  });

  test('test_choose_first_setup_route_property_a_saved_join_goes_on', () {
    final Random random = seededRandom(150202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TargetPlatform platform = pickOne(random, TargetPlatform.values);
      final DeviceRole? role = random.nextBool()
          ? pickOne(random, DeviceRole.values)
          : null;

      final AppRoute firstRoute = chooseFirstSetupRoute(
        platform,
        savedJoin: PendingJoin(
          joinId: 'join-$i',
          displayCode: '4F7K2-Q9XMD',
          role: role,
        ),
      );

      expect(
        firstRoute,
        PairingCodeEntryRoute(
          role ?? listSetupRoles(platform).first,
          continuesSavedJoin: true,
        ),
      );
    }
  });
}

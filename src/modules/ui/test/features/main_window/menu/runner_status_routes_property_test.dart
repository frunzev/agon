import 'dart:math';

import 'package:agent_orchestration/features/main_window/menu/runner_status_routes.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _mostPushedRoutes = 3;

AppRoute _randomRoute(Random random) {
  final List<AppRoute> routes = <AppRoute>[
    SectionRoute(pickOne(random, AppSection.values)),
    TaskRunRoute(RunId('run-${random.nextInt(100)}')),
    RunnerDetailRoute(DeviceId('device-${random.nextInt(100)}')),
    const PairingCodeRoute(),
  ];
  return pickOne(random, routes);
}

List<AppRoute> _randomRouteStack(Random random) {
  final int pushedCount = random.nextInt(_mostPushedRoutes + 1);
  return <AppRoute>[
    SectionRoute(pickOne(random, AppSection.values)),
    for (int i = 0; i < pushedCount; i += 1) _randomRoute(random),
  ];
}

void main() {
  test('test_keep_runner_status_at_root_property_changes_only_the_root', () {
    final Random random = seededRandom(150203);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<AppRoute> routes = _randomRouteStack(random);
      final DeviceRole role = pickOne(random, DeviceRole.values);
      final DeviceId deviceId = DeviceId('device-${random.nextInt(100)}');

      final List<AppRoute> shownRoutes = keepRunnerStatusAtRoot(
        routes: routes,
        deviceId: deviceId,
        role: role,
      );

      if (role != DeviceRole.runner) {
        expect(shownRoutes, routes);
        continue;
      }
      expect(shownRoutes.first, RunnerDetailRoute(deviceId));
      expect(shownRoutes.skip(1).toList(), routes.skip(1).toList());
    }
  });
}

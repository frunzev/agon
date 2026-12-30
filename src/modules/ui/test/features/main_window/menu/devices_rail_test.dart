import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';

void main() {
  test('test_find_bottom_tab_for_property_devices_live_in_more', () {
    final Random random = seededRandom(12101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppSection section = pickOne(random, <AppSection>[
        AppSection.devices,
        AppSection.settings,
      ]);

      expect(findBottomTabFor(section), AppSection.more);
    }
  });

  test('test_runner_detail_route_property_belongs_to_devices', () {
    final Random random = seededRandom(12102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DeviceId runnerId = pickOne(random, <DeviceId>[
        GalleryDeviceIds.macStudio,
        GalleryDeviceIds.gpuBox,
        GalleryDeviceIds.officeServer,
        GalleryDeviceIds.oldMacbook,
      ]);

      expect(RunnerDetailRoute(runnerId).section, AppSection.devices);
    }
    expect(const PairingCodeRoute().section, AppSection.devices);
    expect(const PairingApprovalRoute().section, AppSection.devices);
  });
}

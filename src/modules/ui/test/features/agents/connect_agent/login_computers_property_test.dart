import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/login_computers.dart';
import 'package:agent_orchestration/features/agents/shared/agent_login_places.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_devices.dart';
import '../../../support/gallery/gallery_runners.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';
import '../../../support/runner_pages.dart';

void main() {
  test('test_list_login_computers_property_only_this_one_logs_in_here', () {
    final Random random = seededRandom(1810121);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentSubscription subscription = randomSubscription(random);
      final List<PlaceOffer>? offers = random.nextBool()
          ? randomPlaceOffers(random)
          : null;
      final DeviceId thisDeviceId = pickOne(random, galleryDevices).id;

      final List<LoginComputer> computers = listLoginComputers(
        subscription: subscription,
        runners: galleryRunners,
        deviceNames: DeviceNames(galleryDevices),
        thisDeviceId: thisDeviceId,
        thisDeviceOffers: offers,
      );

      final List<DeviceId> otherOnline = <DeviceId>[
        for (final Runner runner in galleryRunners)
          if (runner.online && runner.deviceId != thisDeviceId)
            runner.deviceId,
      ];
      expect(
        <DeviceId>[for (final LoginComputer it in computers) it.deviceId],
        <DeviceId>[if (offers != null) thisDeviceId, ...otherOnline],
      );
      for (final LoginComputer computer in computers) {
        final bool isThis = computer.deviceId == thisDeviceId;
        final AgentPlace? expectedPlace = isThis
            ? findLoginPlace(subscription, offers!)
            : null;
        expect(computer.loginPlace, expectedPlace);
        expect(computer.elsewhereHint == null, expectedPlace != null);
        expect(
          computer.standing,
          isThis ? thisComputerText : onlineComputerText,
        );
      }
    }
  });
}

import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/gallery/gallery_runners.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/agent_login_places.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/login_computers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import '../support/runner_pages.dart';

void main() {
  test('test_list_login_computers_property_only_this_one_logs_in_here', () {
    final Random random = seededRandom(1810121);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentKind agent = pickOne(random, AgentKind.values);
      final List<PlaceOffer>? offers = random.nextBool()
          ? randomPlaceOffers(random)
          : null;
      final DeviceId thisDeviceId = pickOne(random, galleryDevices).id;

      final List<LoginComputer> computers = listLoginComputers(
        agent: agent,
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
            ? findLoginPlace(agent, offers!)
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

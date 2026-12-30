import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/presentation/name_order.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../features/devices/connect_devices/support/random_devices_page.dart';
import '../../support/random_inputs.dart';

const int _mostNames = 12;

String _randomName(Random random) {
  final String name = randomText(random);
  return random.nextBool() ? name.toUpperCase() : name;
}

bool _areInNameOrder(List<String> names) {
  for (int i = 1; i < names.length; i += 1) {
    final String earlier = names[i - 1].toLowerCase();
    if (earlier.compareTo(names[i].toLowerCase()) > 0) {
      return false;
    }
  }
  return true;
}

void main() {
  test('test_order_by_name_property_sorts_every_name_whatever_its_case', () {
    final Random random = seededRandom(551211);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int count = random.nextInt(_mostNames);
      final List<String> names = <String>[
        for (int index = 0; index < count; index += 1) _randomName(random),
      ];

      final List<String> ordered = orderByName(names, (String name) => name);

      expect(ordered, unorderedEquals(names));
      expect(_areInNameOrder(ordered), isTrue, reason: '$ordered');
    }
  });

  test('test_order_devices_property_this_device_stands_before_the_named', () {
    final Random random = seededRandom(551212);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Device> devices = randomPageDevices(random)..shuffle(random);
      final DeviceId thisDeviceId = pickOne(random, devices).id;

      final List<Device> ordered = orderDevices(devices, thisDeviceId);

      final List<String> otherNames = <String>[
        for (final Device device in ordered.skip(1)) device.name,
      ];
      expect(ordered, unorderedEquals(devices));
      expect(ordered.first.id, thisDeviceId);
      expect(_areInNameOrder(otherNames), isTrue, reason: '$otherNames');
    }
  });
}

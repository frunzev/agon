import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/device_records.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_device_records.dart';
import '../../../support/random_inputs.dart';

const String _unlistedDeviceText = 'unlisted-device';

void main() {
  test('test_find_device_by_id_property_finds_listed_and_refuses_others', () {
    final Random random = seededRandom(9302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Device> devices = randomDeviceRecords(random);
      const DeviceId unlistedId = DeviceId(_unlistedDeviceText);

      for (final Device device in devices) {
        expect(findDeviceById(devices, device.id).id, device.id);
      }
      expect(
        () => findDeviceById(devices, unlistedId),
        throwsA(
          isA<RecordNotFound>()
              .having((RecordNotFound error) => error.kind, 'kind', 'device')
              .having(
                (RecordNotFound error) => error.identifier,
                'identifier',
                _unlistedDeviceText,
              ),
        ),
      );
    }
  });
}

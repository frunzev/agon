import 'dart:math';

import 'package:agent_orchestration/features/main_window/notices/machine_outages.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _mostUpdates = 8;
const List<DeviceId> _machines = <DeviceId>[
  DeviceId('laptop'),
  DeviceId('mini'),
  DeviceId('desktop'),
];

Set<DeviceId> _randomOffline(Random random) {
  return <DeviceId>{
    for (final DeviceId machine in _machines)
      if (random.nextBool()) machine,
  };
}

void main() {
  test('test_follow_property_only_changes_after_the_first_look_count', () {
    final Random random = seededRandom(210051);

    for (int i = 0; i < propertyIterations; i += 1) {
      final MachineOutages outages = MachineOutages();
      final Set<DeviceId> offline = _randomOffline(random);

      outages
        ..follow(offline)
        ..follow(offline);

      for (final DeviceId machine in _machines) {
        expect(outages.hasGoneOut(machine), isFalse);
        expect(outages.hasComeBack(machine), isFalse);
      }
    }
  });

  test('test_follow_property_the_last_change_of_each_machine_counts', () {
    final Random random = seededRandom(210052);

    for (int i = 0; i < propertyIterations; i += 1) {
      final MachineOutages outages = MachineOutages();
      Set<DeviceId> offline = _randomOffline(random);
      final Set<DeviceId> changed = <DeviceId>{};
      outages.follow(offline);

      for (int update = 0; update < random.nextInt(_mostUpdates); update++) {
        final Set<DeviceId> next = _randomOffline(random);
        changed
          ..addAll(next.difference(offline))
          ..addAll(offline.difference(next));
        offline = next;
        outages.follow(offline);
      }

      for (final DeviceId machine in _machines) {
        final bool isOut = offline.contains(machine);
        final bool hasChanged = changed.contains(machine);
        expect(outages.hasGoneOut(machine), hasChanged && isOut);
        expect(outages.hasComeBack(machine), hasChanged && !isOut);
      }
    }
  });
}

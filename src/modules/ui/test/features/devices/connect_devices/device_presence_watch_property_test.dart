import 'dart:math';

import 'package:agent_orchestration/features/devices/connect_devices/device_presence_watch.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_refusal.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/screens/escaped_problems.dart';

const int _mostRefreshes = 6;
const int _unavailableStatus = 503;

void main() {
  testWidgets(
    'test_device_presence_watch_property_reads_again_only_while_shown',
    (WidgetTester tester) async {
      final Random random = seededRandom(2812261);

      for (int i = 0; i < propertyIterations; i += 1) {
        final int laterReads = random.nextInt(_mostRefreshes);
        int reads = 0;
        await tester.pumpWidget(
          DevicePresenceWatch(
            key: ValueKey<int>(i),
            refreshDevices: () async {
              reads += 1;
              if (random.nextBool()) {
                throw AppServerRefusal(
                  status: _unavailableStatus,
                  reason: 'the app server is busy',
                );
              }
            },
            child: const SizedBox.shrink(),
          ),
        );
        for (int read = 0; read < laterReads; read += 1) {
          await tester.pump(deviceListRefreshInterval);
        }
        expect(reads, 1 + laterReads);

        await tester.pumpWidget(const SizedBox.shrink());
        await tester.pump(deviceListRefreshInterval);
        expect(reads, 1 + laterReads);
      }
    },
  );

  testWidgets(
    'test_device_presence_watch_property_an_unexplained_problem_is_reported',
    (WidgetTester tester) async {
      final Random random = seededRandom(2812262);

      for (int i = 0; i < propertyIterations; i += 1) {
        final StateError problem = StateError(randomText(random));
        final List<Object> escapedProblems = await collectEscapedProblems(
          () => tester.pumpWidget(
            DevicePresenceWatch(
              key: ValueKey<int>(i),
              refreshDevices: () async => throw problem,
              child: const SizedBox.shrink(),
            ),
          ),
        );

        expect(escapedProblems, <Object>[problem]);
      }
    },
  );
}

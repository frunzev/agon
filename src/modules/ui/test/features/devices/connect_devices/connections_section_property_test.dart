import 'dart:math';

import 'package:agent_orchestration/features/devices/connect_devices/connections_section.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_runners.dart';
import '../../../support/widget_harness.dart';
import '../../main_window/settings/support/protected_files_section_harness.dart';

const int _mostRunners = 4;

void main() {
  testWidgets('test_connections_section_property_names_every_site_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1810141);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<Runner> runners = <Runner>[
        for (int j = 0; j < random.nextInt(_mostRunners); j += 1)
          randomRunner(random),
      ];
      final Set<String> hosts = <String>{
        for (final Runner runner in runners) ...runner.allowedHosts,
      };

      await pumpScrollableAtWidth(
        tester,
        width: randomSectionWidth(random),
        child: ConnectionsSection(
          runners: runners,
          networkReachRepository: FakeNetworkReachRepository(
            savedReach: pickOne(random, NetworkReach.values),
          ),
        ),
      );

      expect(find.text(alwaysEncryptedText), findsOneWidget);
      expect(
        find.text(reachableSitesTitle),
        hosts.isEmpty ? findsNothing : findsOneWidget,
      );
      for (final String host in hosts) {
        expect(find.textContaining(host, findRichText: true), findsOneWidget);
      }
      expect(tester.takeException(), isNull);
    }
  });
}

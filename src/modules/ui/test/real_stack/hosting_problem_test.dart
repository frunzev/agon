import 'dart:io';

import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:flutter_test/flutter_test.dart';

import 'support/hosting_device.dart';
import 'support/hosting_device_gate.dart';
import 'support/real_stack.dart';
import 'support/stack_waiting.dart';

const String _emptyTasksText = 'No tasks yet';

Future<ServerSocket> _takePort(int port) {
  return ServerSocket.bind(InternetAddress.loopbackIPv4, port);
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_start_app_on_node_property_a_taken_port_shows_the_hosting_problem',
    (WidgetTester tester) async {
      final HostingDevice device = await askNode(tester, hostAndStop);
      final ServerSocket portTaker = await askNode(
        tester,
        () => _takePort(device.appServerPort),
      );

      await openHostingProblemGate(tester, device);

      expect(find.textContaining('${device.appServerPort}'), findsOneWidget);
      expect(find.text(retryStartupLabel), findsOneWidget);
      expect(find.text(setUpDeviceAgainLabel), findsNothing);
      final node.StatusView status = await askNode(tester, device.readStatus);
      expect(status.account, isNotNull);
      expect(status.hostingProblem, contains('${device.appServerPort}'));
      expect(
        status.hostingProblemKind,
        node.HostingProblemKind.portUnavailable,
      );

      await askNode(tester, portTaker.close);
      await tester.tap(find.text(retryStartupLabel));
      await waitUntilShown(tester, find.text(_emptyTasksText));
      final node.StatusView repaired = await askNode(
        tester,
        device.readStatus,
      );
      expect(repaired.hostingProblem, isNull);
      expect(repaired.hostedServerAddress, isNotNull);
      await closeHostingDevice(tester, device);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}

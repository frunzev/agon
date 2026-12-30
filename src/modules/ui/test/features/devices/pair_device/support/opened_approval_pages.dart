import 'dart:math';

import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../pairing_flow_harness.dart';

const String noDeviceTitle = 'No device is waiting';

void expectRequestShown(PairingRequest request) {
  expect(find.text('Approve ${request.deviceName}?'), findsWidgets);
  expect(
    find.textContaining(
      'It wants to join as ${describeRoleWithArticle(request.role)}.',
    ),
    findsOneWidget,
  );
  expect(
    find.textContaining('It is the same device'),
    request.replacedDeviceName == null ? findsNothing : findsOneWidget,
  );
  expect(find.text(noDeviceTitle), findsNothing);
}

Future<PairingPage> openApprovalOfRandomRequest(
  WidgetTester tester,
  Random random,
) {
  return openApprovalPage(
    tester,
    size: randomPairingWindow(random),
    request: randomPairingRequest(random),
    workspaces: randomWorkspaces(random),
  );
}

Future<PairingPage> openApprovalShowing(
  WidgetTester tester,
  Random random, {
  required PairingRequest? request,
}) {
  return openApprovalPage(
    tester,
    size: randomPairingWindow(random),
    request: request,
    workspaces: randomWorkspaces(random),
  );
}

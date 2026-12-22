import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/pairing.dart';

import '../pairing_flow_harness.dart';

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

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_runners.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/presentation/agent_login_text.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../support/app_harness.dart';
import '../../support/form_finders.dart';
import '../../support/runner_memberships.dart';
import '../../support/sample_runners.dart';

FakeRunnerRepository buildGalleryRunnersWithOnline(DeviceId onlineDeviceId) {
  return buildMemberRunnerRepository(
    runners: <Runner>[...galleryRunners, buildOnlineRunnerOn(onlineDeviceId)],
    offers: const <PlaceOffer>[
      PlaceOffer(place: AgentPlace.container, problem: null),
    ],
    problem: null,
  );
}

void expectLoginHintPointsToRunner({
  required bool isThisDevice,
  required String otherRunnerName,
}) {
  final String hint = isThisDevice
      ? thisComputerLoginHint
      : describeOtherRunnerLoginHint(otherRunnerName);
  expect(find.text(hint), findsOneWidget);
  expect(
    find.text(connectClaudeCodeLabel),
    isThisDevice ? findsOneWidget : findsNothing,
  );
}

void expectNoLoginHint() {
  expect(find.text(thisComputerLoginHint), findsNothing);
  expect(find.text(connectClaudeCodeLabel), findsNothing);
}

Future<void> expectConnectOpensRunner(
  WidgetTester tester, {
  required AppNavigation navigation,
  required DeviceId runnerDeviceId,
}) async {
  await tapVisible(tester, find.text(connectClaudeCodeLabel));
  await pumpFrames(tester);

  final AppRoute shown = navigation.currentRoute;
  expect(shown, isA<RunnerDetailRoute>());
  expect((shown as RunnerDetailRoute).deviceId, runnerDeviceId);
}

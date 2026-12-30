import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../app_harness.dart';
import '../fakes.dart';
import '../form_finders.dart';
import '../gallery/gallery_runners.dart';
import '../runner_memberships.dart';
import '../sample_runners.dart';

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
  expect(
    find.text(describeOtherRunnerLoginHint(otherRunnerName)),
    isThisDevice ? findsNothing : findsOneWidget,
  );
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

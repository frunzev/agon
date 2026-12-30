import 'package:agent_orchestration/features/main_window/menu/problem_messenger.dart';
import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/single_window_app.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_stage.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';

const SectionRoute galleryStartRoute = SectionRoute(AppSection.tasks);

StartedApp readStartedApp(NodeStartup startup) {
  final StartupStage stage = startup.stage;
  if (stage is! StartupFinished) {
    throw StateError('the gallery start did not finish: $stage');
  }
  return stage.started;
}

Future<void> pumpStartedGate(
  WidgetTester tester, {
  required NodeStartup startup,
  required MessengerKey messengerKey,
}) async {
  startup.start();
  await tester.pumpWidget(
    buildSingleWindowGate(startup: startup, messengerKey: messengerKey),
  );
  await tester.pump();
  await tester.pump(settleTime);
}

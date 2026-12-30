import 'dart:math';

import 'package:agent_orchestration/app.dart';
import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup_gate.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_windows.dart';
import '../../../../support/widget_harness.dart';
import 'pending_app_starts.dart';

const String alreadyOpenProblem =
    'the app is already open on this computer, so use that one or close it '
    'first';

Widget buildStartedAppWidget(StartedApp started) {
  return AgentOrchestrationApp(
    dependencies: started.dependencies,
    navigation: started.navigation,
    messengerKey: GlobalKey<ScaffoldMessengerState>(),
    runWindowOpener: null,
  );
}

Future<void> pumpGateFailingWith(
  WidgetTester tester, {
  required Size size,
  required PendingAppStarts starts,
  required Object problem,
}) async {
  useViewSize(tester, size);
  final NodeStartup startup = starts.buildStartup();
  startup.start();
  await tester.pumpWidget(
    NodeStartupGate(
      key: UniqueKey(),
      startup: startup,
      buildStartedApp: buildStartedAppWidget,
    ),
  );
  starts.appStarts.last.completeError(problem);
  await tester.pump();
}

Future<PendingAppStarts> pumpRandomGateFailingWith(
  WidgetTester tester,
  Random random,
  Object problem,
) async {
  final PendingAppStarts starts = PendingAppStarts();
  await pumpGateFailingWith(
    tester,
    size: randomPhoneOrDesktopWindowSize(random),
    starts: starts,
    problem: problem,
  );
  return starts;
}

Future<void> tapStartupChoice(WidgetTester tester, String label) async {
  await tester.tap(find.text(label));
  await tester.pumpAndSettle();
}

Future<void> finishLatestStart(
  WidgetTester tester,
  PendingAppStarts starts,
) async {
  starts.everyStartInOrder.last.complete(
    buildGalleryStartedApp(const SectionRoute(AppSection.tasks)),
  );
  await tester.pumpAndSettle();
}

import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/native_windows.dart';
import 'package:agent_orchestration/features/main_window/windows/run_window_app.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'fakes.dart';
import 'widget_harness.dart';

AppDependencies removeApprovals(AppDependencies base) {
  return replaceRepositories(
    base,
    approvalRepository: FakeApprovalRepository(
      approvals: const <ApprovalRequest>[],
    ),
  );
}

Future<AppNavigation> pumpRunWindow(
  WidgetTester tester, {
  required RunId runId,
  required AppDependencies dependencies,
  required OnTopSwitch onTopSwitch,
  VoidCallback? onAgonChosen,
}) async {
  final AppNavigation navigation = AppNavigation.limitedToRunPages(
    runId: runId,
  );
  useViewSize(tester, runWindowSize);
  await tester.pumpWidget(
    RunWindowApp(
      key: UniqueKey(),
      navigation: navigation,
      dependencies: dependencies,
      onTopSwitch: onTopSwitch,
      onAgonChosen: onAgonChosen ?? () {},
      messengerKey: GlobalKey<ScaffoldMessengerState>(),
    ),
  );
  await pumpFrames(tester);
  return navigation;
}

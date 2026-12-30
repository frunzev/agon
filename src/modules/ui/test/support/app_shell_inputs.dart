import 'package:agent_orchestration/features/main_window/menu/app_shell.dart';
import 'package:agent_orchestration/features/main_window/windows/run_window_opener.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

void expectShellGetsTheAppInputs(
  WidgetTester tester, {
  required AppDependencies dependencies,
  required AppNavigation navigation,
  required RunWindowOpener? runWindowOpener,
}) {
  final AppShell shell = tester.widget<AppShell>(find.byType(AppShell));
  expect(tester.takeException(), isNull);
  expect(identical(shell.dependencies, dependencies), isTrue);
  expect(identical(shell.navigation, navigation), isTrue);
  expect(identical(shell.runWindowOpener, runWindowOpener), isTrue);
}

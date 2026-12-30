import 'package:agent_orchestration/features/tasks/use_terminal/terminal_panel.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/watched_terminals.dart';
import 'live_task_world.dart';
import 'runners_ui_dependencies.dart';
import 'runners_ui_world.dart';

final class TerminalUiWorld {
  TerminalUiWorld({required this.tester});

  final WidgetTester tester;
  final List<PairedRunner> _runners = <PairedRunner>[];
  late AppDependencies dependencies;
  late AppNavigation navigation;

  WatchedTerminals get terminals {
    return dependencies.terminalRepository as WatchedTerminals;
  }

  Finder get panel => find.byType(TerminalPanel);

  void pairRunner(String name) {
    _runners.add((name: name, isOnline: true));
  }

  void pairSilentRunner(String name) {
    _runners.add((name: name, isOnline: false));
  }

  Future<void> openRunnersScreen() async {
    dependencies = buildRunnersUiDependencies(
      runners: _runners,
      tasks: const <RunningTask>[],
    );
    await _openPage(const SectionRoute(AppSection.devices));
  }

  Future<void> openRunnerPage(String name) async {
    await openRunnersScreen();
    navigation.openRoute(
      RunnerDetailRoute(identifyScenarioRunnerDevice(name)),
    );
    await pumpFrames(tester);
  }

  Future<void> openTask(String title) async {
    final Task task = buildLiveTask(title: title, status: TaskStatus.running);
    dependencies = LiveTasks(buildGalleryDependencies()).install(
      tasks: <Task>[task],
      runs: <Run>[buildLiveRun(task, StepStatus.running)],
    );
    await _openPage(TaskRunRoute(identifyLiveRun(title)));
  }

  Future<void> press(Finder button) async {
    await tester.ensureVisible(button);
    await tester.tap(button);
    await pumpFrames(tester);
  }

  Future<void> _openPage(AppRoute route) async {
    dependencies = replaceRepositories(
      dependencies,
      terminalRepository: WatchedTerminals(dependencies.terminalRepository),
    );
    navigation = await pumpApp(
      tester,
      size: desktopSize,
      route: route,
      dependencies: dependencies,
    );
  }
}

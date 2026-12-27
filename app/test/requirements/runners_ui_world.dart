import 'package:flutter_test/flutter_test.dart';

import 'main_agent_ui_world.dart';

typedef PairedRunner = ({String name, bool isOnline});
typedef RunningTask = ({String title, String runnerName});

final class RunnersUiWorld implements PageUiWorld {
  RunnersUiWorld({required this.tester});

  final WidgetTester tester;
  @override
  late final MainAgentUiWorld app = MainAgentUiWorld(tester: tester);
  List<PairedRunner> _pairedRunners = const <PairedRunner>[];
  List<RunningTask> _runningTasks = const <RunningTask>[];

  List<PairedRunner> get pairedRunners => _pairedRunners;

  List<RunningTask> get runningTasks => _runningTasks;

  void ensureRunnerPaired(String runnerName) {
    if (_isPaired(runnerName)) {
      return;
    }
    final PairedRunner newRunner = (name: runnerName, isOnline: true);
    _pairedRunners = <PairedRunner>[..._pairedRunners, newRunner];
  }

  void runTask({required String taskTitle, required String runnerName}) {
    ensureRunnerPaired(runnerName);
    final RunningTask newTask = (title: taskTitle, runnerName: runnerName);
    _runningTasks = <RunningTask>[..._runningTasks, newTask];
  }

  void reportRunnerDeath(String deadRunnerName) {
    if (!_isPaired(deadRunnerName)) {
      throw StateError('$deadRunnerName is not paired');
    }

    final List<PairedRunner> runnersAfterDeath = <PairedRunner>[
      for (final PairedRunner runner in _pairedRunners)
        if (runner.name == deadRunnerName)
          (name: runner.name, isOnline: false)
        else
          runner,
    ];
    final String takeoverRunnerName = _findFirstOnlineRunnerName(
      runnersAfterDeath,
    );

    _pairedRunners = runnersAfterDeath;
    _runningTasks = <RunningTask>[
      for (final RunningTask task in _runningTasks)
        if (task.runnerName == deadRunnerName)
          (title: task.title, runnerName: takeoverRunnerName)
        else
          task,
    ];
  }

  bool _isPaired(String runnerName) {
    for (final PairedRunner runner in _pairedRunners) {
      if (runner.name == runnerName) {
        return true;
      }
    }
    return false;
  }
}

String _findFirstOnlineRunnerName(List<PairedRunner> runners) {
  for (final PairedRunner runner in runners) {
    if (runner.isOnline) {
      return runner.name;
    }
  }
  throw StateError('no online runner is left to take over the work');
}

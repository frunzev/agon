import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';

import 'workflows_ui_dependencies.dart';

final class WorkflowsUiWorld {
  WorkflowsUiWorld({required this.tester});

  final WidgetTester tester;
  List<String> _pairedRunnerNames = const <String>[];
  List<PlacedAgent> _placedAgents = const <PlacedAgent>[];
  String? _openedAgentName;
  AppDependencies? _builderDependencies;

  List<String> get pairedRunnerNames => _pairedRunnerNames;

  List<PlacedAgent> get placedAgents => _placedAgents;

  String get openedAgentName {
    final String? agentName = _openedAgentName;
    if (agentName == null) {
      throw StateError('no agent was opened in the workflow builder');
    }
    return agentName;
  }

  AppDependencies get builderDependencies {
    final AppDependencies? dependencies = _builderDependencies;
    if (dependencies == null) {
      throw StateError('the workflow builder was never opened');
    }
    return dependencies;
  }

  set builderDependencies(AppDependencies dependencies) {
    _builderDependencies = dependencies;
  }

  void pairRunner(String runnerName) {
    if (_pairedRunnerNames.contains(runnerName)) {
      return;
    }
    _pairedRunnerNames = <String>[..._pairedRunnerNames, runnerName];
  }

  void placeAgent({required String agentName, required String runnerName}) {
    final PlacedAgent placed = (agentName: agentName, runnerName: runnerName);
    _placedAgents = <PlacedAgent>[..._placedAgents, placed];
  }

  set openedAgentName(String agentName) {
    _openedAgentName = agentName;
  }
}

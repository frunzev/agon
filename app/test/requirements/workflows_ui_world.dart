import 'package:flutter_test/flutter_test.dart';

import 'workflows_ui_dependencies.dart';

final class WorkflowsUiWorld {
  WorkflowsUiWorld({required this.tester});

  final WidgetTester tester;
  List<PlacedAgent> _placedAgents = const <PlacedAgent>[];

  List<PlacedAgent> get placedAgents => _placedAgents;

  void placeAgent({required String agentName, required String runnerName}) {
    final PlacedAgent placed = (agentName: agentName, runnerName: runnerName);
    _placedAgents = <PlacedAgent>[..._placedAgents, placed];
  }
}

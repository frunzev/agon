import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/fakes.dart';
import 'live_task_world.dart';
import 'main_agent_ui_world.dart';
import 'workflows_ui_dependencies.dart';

final class WorkflowsUiWorld implements PageUiWorld {
  WorkflowsUiWorld({required this.tester});

  final WidgetTester tester;
  @override
  late final MainAgentUiWorld app = MainAgentUiWorld(tester: tester);
  final LiveTasks live = LiveTasks(buildGalleryDependencies());
  DateTime? signedAt;
  late String unsignedWorkflowName;
  late WorkflowChange unsignedChange;
  late double stepWidthAtFirst;
  List<node.DiffLine> changedLines = const <node.DiffLine>[];
  List<PlacedAgent> _placedAgents = const <PlacedAgent>[];

  List<PlacedAgent> get placedAgents => _placedAgents;

  void placeAgent({required String agentName, required String runnerName}) {
    final PlacedAgent placed = (agentName: agentName, runnerName: runnerName);
    _placedAgents = <PlacedAgent>[..._placedAgents, placed];
  }
}

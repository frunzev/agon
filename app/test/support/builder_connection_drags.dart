import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/workflow.dart';

import 'builder_harness.dart';

Future<void> expectDragConnectsAgents(
  WidgetTester tester,
  AppDependencies dependencies, {
  required String fromName,
  required String toName,
}) async {
  final Workflow before = readPipeline(dependencies);
  final AgentConnection expectedConnection = AgentConnection(
    from: findAgentNamed(before, fromName).id,
    to: findAgentNamed(before, toName).id,
    condition: null,
    roundLimit: null,
  );

  await dragBetween(
    tester,
    start: tester.getRect(findDiagramNode(fromName)).bottomCenter,
    end: tester.getCenter(findDiagramNode(toName)),
  );

  expect(readPipeline(dependencies).connections, contains(expectedConnection));
}

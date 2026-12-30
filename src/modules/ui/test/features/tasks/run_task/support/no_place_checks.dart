import 'package:agent_orchestration/features/tasks/run_task/no_place_state.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/place_offers.dart';
import 'package:flutter_test/flutter_test.dart';

void expectNoPlaceShownWhenDue(
  WidgetTester tester, {
  required Run run,
  required Task task,
  required List<Runner> runners,
}) {
  final bool isWaiting = isWaitingForPlace(
    run: run,
    place: task.agentPlace,
    runners: runners,
  );
  expect(tester.takeException(), isNull);
  expect(find.byType(NoPlaceState), isWaiting ? findsOneWidget : findsNothing);
}

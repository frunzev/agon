import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/place_offers.dart';
import 'package:agent_orchestration/screens/task_run/no_place_state.dart';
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

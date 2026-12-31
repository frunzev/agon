import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_card.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'main_agent_work_steps.dart';

const List<MainAgentUiStep> mainAgentTaskStateSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'no runner took the task {string} that Agon started',
    handler: _startWithoutRunner,
  ),
  MainAgentUiStep(
    pattern: 'the user looks at {string} in the chat with Agon',
    handler: _lookAtCard,
  ),
  MainAgentUiStep(pattern: 'it says {string}', handler: _checkCardText),
];

Future<void> _startWithoutRunner(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.letAgonAct(<String, Object?>{
    ...buildCreatingAction(world, AgonItemKind.task, captures.texts.single),
    'start': 'now',
  });
}

Future<void> _lookAtCard(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAgon();
  final Finder card = find.widgetWithText(AgonItemCard, captures.texts.single);
  await world.tester.ensureVisible(card);
  await world.tester.pump();
}

Future<void> _checkCardText(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder state = find.descendant(
    of: find.byType(AgonItemCard),
    matching: find.text(captures.texts.single),
  );
  expect(state, findsOneWidget);
}

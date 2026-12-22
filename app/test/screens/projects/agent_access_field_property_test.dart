import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/screens/projects/agent_access_field.dart';
import 'package:agent_orchestration/screens/projects/project_text.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

void main() {
  testWidgets('test_agent_access_field_property_tapping_a_choice_reports_'
      'that_choice', (WidgetTester tester) async {
    final Random random = seededRandom(1193101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AgentAccess selected = pickOne(random, AgentAccess.values);
      final AgentAccess tapped = pickOne(random, AgentAccess.values);
      final List<AgentAccess> reportedAccesses = <AgentAccess>[];
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: AgentAccessField(
          selected: selected,
          onChanged: reportedAccesses.add,
        ),
      );

      await tester.tap(find.text(describeAgentAccess(tapped)));
      await tester.pump();

      expect(find.text(agentAccessFieldLabel), findsOneWidget);
      expect(reportedAccesses, <AgentAccess>[tapped]);
    }
  });
}

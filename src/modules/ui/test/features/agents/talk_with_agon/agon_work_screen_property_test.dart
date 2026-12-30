import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_work_screen.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_work.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';

const List<AgonItemKind> _kindsWithAnAgent = <AgonItemKind>[
  AgonItemKind.task,
  AgonItemKind.job,
];

Future<AppNavigation> _openWork(
  WidgetTester tester,
  Random random,
  AppDependencies dependencies,
  AgonWork work,
) async {
  dependencies.agonStage.open(work);
  await tester.pumpWidget(const SizedBox.shrink());
  return await pumpApp(
    tester,
    size: pickOne(random, const <Size>[desktopSize, phoneSize]),
    route: AgonWorkRoute(work.kind.section),
    dependencies: dependencies,
  );
}

void main() {
  testWidgets('test_build_task_property_how_it_runs_waits_for_a_fact', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90522);

    for (final AgonItemKind kind in _kindsWithAnAgent) {
      for (final int factCount in const <int>[0, 1]) {
        final AgonWork work = AgonWork(
          kind: kind,
          heading: 'New ${kind.wireName}',
          fields: <ItemField>[
            ItemField(label: 'Title', text: 'Draft ${randomText(random)}'),
            for (int i = 0; i < factCount; i += 1)
              const ItemField(label: 'Runs on', text: 'mac-studio'),
          ],
          steps: const <WorkflowAgent>[],
          connections: const <AgentConnection>[],
        );

        await _openWork(tester, random, buildGalleryDependencies(), work);

        expect(find.text('What to do'), findsOneWidget);
        expect(find.text('How it runs'), findsNWidgets(factCount));
        expect(find.text('Runs on'), findsNWidgets(factCount));
      }
    }
  });

  testWidgets('test_build_header_property_back_link_opens_the_section', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90521);

    for (final AgonItemKind kind in AgonItemKind.values) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final Workflow drawnWorkflow = pickOne(
        random,
        dependencies.workflowRepository.listWorkflows(),
      );
      final AppNavigation navigation = await _openWork(
        tester,
        random,
        dependencies,
        AgonWork(
          kind: kind,
          heading: 'New ${kind.wireName}',
          fields: <ItemField>[
            ItemField(label: 'Name', text: 'Draft ${randomText(random)}'),
          ],
          steps: drawnWorkflow.agents,
          connections: drawnWorkflow.connections,
        ),
      );
      final Finder backLink = find.descendant(
        of: find.byType(AgonWorkScreen),
        matching: find.byType(BackLinkButton),
      );
      expect(
        find.descendant(of: backLink, matching: find.text(kind.section.label)),
        findsOneWidget,
      );

      await tester.tap(backLink);
      await pumpFrames(tester);

      expect(navigation.currentRoute, SectionRoute(kind.section));
      expect(find.byType(AgonWorkScreen), findsNothing);
    }
  });
}

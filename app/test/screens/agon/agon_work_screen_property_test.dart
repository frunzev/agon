import 'dart:math';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_work.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/work_fields.dart';
import 'package:agent_orchestration/screens/agon/agon_work_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';

void main() {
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
      dependencies.agonStage.open(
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
      await tester.pumpWidget(const SizedBox.shrink());
      final AppNavigation navigation = await pumpApp(
        tester,
        size: pickOne(random, const <Size>[desktopSize, phoneSize]),
        route: AgonWorkRoute(kind.section),
        dependencies: dependencies,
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

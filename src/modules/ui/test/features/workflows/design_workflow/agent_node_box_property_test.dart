import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/agent_node_box.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/shared/data/models/step_kind.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/blinking_cursor.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/screens/random_page_windows.dart';
import '../../../support/widget_harness.dart';
import 'agent_node_box_scene.dart';
import 'support/random_node_fields.dart';

DiagramNode _randomNewNode(Random random) {
  DiagramNode node = randomDiagramNode(random);
  while (!node.isBeingAdded) {
    node = randomDiagramNode(random);
  }
  return node;
}

void main() {
  testWidgets('test_agent_node_box_build_property_fixed_size_no_overflow', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161901);
    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      await pumpRandomNodeBox(tester, random);

      expect(tester.takeException(), isNull, reason: 'round $i');
      expect(
        tester.getSize(find.byType(AgentNodeBox)),
        findPageStepSize(tester),
      );
    }
  });

  testWidgets('test_agent_node_box_build_property_semantics_name_and_role', (
    WidgetTester tester,
  ) async {
    final SemanticsHandle semantics = tester.ensureSemantics();
    final Random random = seededRandom(1161902);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramNode node = await pumpRandomNodeBox(tester, random);

      expect(
        tester.getSemantics(find.byType(AgentNodeBox)),
        isSemantics(label: '${node.name}, ${node.kindText}'),
      );
    }
    semantics.dispose();
  });

  testWidgets('test_agent_node_box_build_property_shows_each_given_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161903);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramNode node = await pumpRandomNodeBox(tester, random);
      final List<String> shown = <String>[
        for (final Text text in tester.widgetList<Text>(find.byType(Text)))
          text.data ?? '',
      ];

      expect(shown.length, node.agent == null ? lessThan(4) : lessThan(5));
      expect(
        shown,
        containsAllInOrder(<String>[
          node.name,
          node.kindText,
          ?node.targetText,
        ]),
      );
    }
  });

  testWidgets('test_build_name_property_marks_persons_and_the_new_step', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161918);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramNode node = await pumpRandomNodeBox(tester, random);
      final bool isPerson = node.stepKind == StepKind.person;
      final Finder personIcon = find.byWidgetPredicate(
        (Widget widget) =>
            widget is AppIcon && widget.kind == AppIconKind.person,
      );

      expect(personIcon, isPerson ? findsOneWidget : findsNothing);
      expect(
        find.byType(BlinkingCursor),
        node.isBeingAdded ? findsOneWidget : findsNothing,
      );
    }
  });

  testWidgets('test_build_name_property_the_cursor_follows_the_name', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161919);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramNode node = _randomNewNode(random);
      await pumpPageInRandomWindow(
        tester,
        random: random,
        page: Center(child: buildNodeBox(node)),
      );

      expect(
        tester.getTopLeft(find.byType(BlinkingCursor)).dx,
        moreOrLessEquals(tester.getTopRight(find.text(node.name).first).dx),
        reason: node.name,
      );
    }
  });

  testWidgets('test_agent_node_box_build_property_fits_every_window', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161916);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramNode node = randomDiagramNode(random);
      useViewSize(
        tester,
        Size(
          randomWidth(random, least: narrowestWidth, most: widestWidth),
          desktopHeight,
        ),
      );
      await tester.pumpWidget(
        wrapInApp(
          Center(child: buildNodeBox(node)),
          platform: pickOne(random, <TargetPlatform>[
            phonePlatform,
            desktopPlatform,
          ]),
        ),
      );

      expect(tester.takeException(), isNull, reason: 'round $i');
    }
  });

  testWidgets('test_agent_node_box_build_property_a_press_reaches_its_owner', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161917);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      int pressCount = 0;
      final int expectedPresses = 1 + random.nextInt(3);
      await pumpPageInRandomWindow(
        tester,
        random: random,
        page: Center(
          child: AgentNodeBox(
            node: randomDiagramNode(random),
            onPressed: () => pressCount += 1,
          ),
        ),
      );

      for (int press = 0; press < expectedPresses; press += 1) {
        await tester.tap(find.byType(AgentNodeBox));
        await tester.pump();
      }

      expect(pressCount, expectedPresses);
    }
  });
}

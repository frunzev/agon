import 'dart:math';

import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'agent_node_box_scene.dart';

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
        const Size(CanvasMetrics.nodeWidth, CanvasMetrics.nodeHeight),
      );
    }
  });

  testWidgets('test_agent_node_box_build_property_semantics_name_and_role', (
    WidgetTester tester,
  ) async {
    final SemanticsHandle semantics = tester.ensureSemantics();
    final Random random = seededRandom(1161902);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final NodeParts parts = await pumpRandomNodeBox(tester, random);

      expect(
        tester.getSemantics(find.byType(AgentNodeBox)),
        isSemantics(label: '${parts.name}, ${parts.kindText}'),
      );
    }
    semantics.dispose();
  });

  testWidgets('test_agent_node_box_build_property_shows_each_given_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161903);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final NodeParts parts = await pumpRandomNodeBox(tester, random);
      final List<String> shown = <String>[
        for (final Text text in tester.widgetList<Text>(find.byType(Text)))
          text.data ?? '',
      ];

      final List<String> expected = <String>[
        parts.kindText,
        parts.name,
        ?parts.targetText,
      ];
      expect(shown, expected);
    }
  });

  testWidgets('test_agent_node_box_build_property_fits_every_window', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161916);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final NodeParts parts = randomNodeParts(random);
      useViewSize(
        tester,
        Size(
          randomWidth(random, least: narrowestWidth, most: widestWidth),
          desktopHeight,
        ),
      );
      await tester.pumpWidget(
        wrapInApp(
          Center(child: buildNodeBox(parts)),
          platform: pickOne(random, <TargetPlatform>[
            phonePlatform,
            desktopPlatform,
          ]),
        ),
      );

      expect(tester.takeException(), isNull, reason: 'round $i');
    }
  });
}

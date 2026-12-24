import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:agent_orchestration/theme/app_palettes.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../support/random_page_windows.dart';
import 'agent_node_box_scene.dart';

typedef _FilledNodeBoxCheck = Future<void> Function(
  WidgetTester tester,
  NodeParts parts,
);

Future<void> _checkEachFilledNodeBox(
  WidgetTester tester,
  Random random,
  _FilledNodeBoxCheck check,
) async {
  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final NodeParts parts = await pumpRandomNodeBox(tester, random);
    await check(tester, parts);
  }
}

Future<void> _expectThinOutline(WidgetTester tester, NodeParts parts) async {
  final Border border = readNodeOutline(tester).border! as Border;

  expect(border.top.width, AppBorders.thin);
  expect(border.isUniform, isTrue);
}

Future<void> _expectRoundedLikePanels(
  WidgetTester tester,
  NodeParts parts,
) async {
  expect(
    readNodeOutline(tester).borderRadius,
    BorderRadius.circular(AppRadii.panel),
  );
  expect(
    tester.getSize(findNodeOutlineBox()),
    const Size(CanvasMetrics.nodeWidth, CanvasMetrics.nodeHeight),
  );
}

Future<void> _expectFillNeverTransparent(
  WidgetTester tester,
  NodeParts parts,
) async {
  expect(readNodeOutline(tester).color!.a, 1);
}

Future<void> _expectPortsCenteredOnEdges(
  WidgetTester tester,
  NodeParts parts,
) async {
  final Rect node = tester.getRect(find.byType(AgentNodeBox));
  final List<Offset> centers = <Offset>[
    for (final Element port in findNodePorts().evaluate())
      tester.getCenter(
        find.byElementPredicate((Element element) => element == port),
      ),
  ];

  expect(centers.length, 2);
  for (final Offset center in centers) {
    expect(center.dx, closeTo(node.center.dx, 0.01));
  }
  final List<double> heights = <double>[
    for (final Offset center in centers) center.dy,
  ]..sort();
  expect(heights.first, closeTo(node.top, 0.01));
  expect(heights.last, closeTo(node.bottom, 0.01));
  expect(nodePortInset * 2 + CanvasMetrics.portExtent, node.width);
}

void main() {
  testWidgets('test_build_normal_outline_property_people_use_attention', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161907);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final NodeParts parts = await pumpRandomNodeBox(tester, random);
      final BoxDecoration outline = readNodeOutline(tester);
      final bool isPerson = parts.stepKind == StepKind.person;

      expect(
        outline.color,
        isPerson ? lightAppColors.attentionTint : lightAppColors.raised,
      );
      expect(
        (outline.border! as Border).top.color,
        isPerson ? lightAppColors.attention : lightAppColors.lineStrong,
      );
    }
  });

  testWidgets('test_build_normal_outline_property_kinds_look_different', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161908);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final NodeParts parts = randomNodeParts(random);
      final List<BoxDecoration> outlines = <BoxDecoration>[];
      for (final StepKind stepKind in StepKind.values) {
        await pumpPageInRandomWindow(
          tester,
          random: random,
          page: Center(
            child: buildNodeBox((
              kindText: parts.kindText,
              name: parts.name,
              targetText: parts.targetText,
              stepKind: stepKind,
            )),
          ),
        );
        outlines.add(readNodeOutline(tester));
      }

      expect(outlines.first.color, isNot(outlines.last.color));
    }
  });

  testWidgets('test_build_normal_outline_property_text_style_by_kind', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161909);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final NodeParts parts = await pumpRandomNodeBox(tester, random);
      final Text kind = tester.widget(find.text(parts.kindText).first);

      expect(kind.style!.color, lightAppColors.inkMuted);
      expect(
        kind.style!.fontFamily == 'monospace' ||
            (kind.style!.fontFamilyFallback ?? <String>[]).isNotEmpty,
        parts.stepKind == StepKind.agent,
      );
    }
  });

  testWidgets('test_build_filled_outline_property_outline_is_thin', (
    WidgetTester tester,
  ) async {
    await _checkEachFilledNodeBox(
      tester,
      seededRandom(1161910),
      _expectThinOutline,
    );
  });

  testWidgets('test_build_filled_outline_property_rounded_like_panels', (
    WidgetTester tester,
  ) async {
    await _checkEachFilledNodeBox(
      tester,
      seededRandom(1161911),
      _expectRoundedLikePanels,
    );
  });

  testWidgets('test_build_filled_outline_property_fill_never_transparent', (
    WidgetTester tester,
  ) async {
    await _checkEachFilledNodeBox(
      tester,
      seededRandom(1161912),
      _expectFillNeverTransparent,
    );
  });

  testWidgets('test_build_port_property_always_has_two_ports', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161913);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpRandomNodeBox(tester, random);

      expect(findNodePorts(), findsNWidgets(2));
    }
  });

  testWidgets('test_build_port_property_ports_centered_on_top_and_bottom', (
    WidgetTester tester,
  ) async {
    await _checkEachFilledNodeBox(
      tester,
      seededRandom(1161914),
      _expectPortsCenteredOnEdges,
    );
  });

  testWidgets('test_build_port_property_ports_use_the_line_edge', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161915);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpRandomNodeBox(tester, random);

      for (final Container port in tester.widgetList<Container>(
        findNodePorts(),
      )) {
        final BoxDecoration decoration = port.decoration! as BoxDecoration;
        final Border border = decoration.border! as Border;
        expect(border.top.color, lightAppColors.lineStrong);
        expect(border.top.width, AppBorders.selected);
        expect(decoration.color, lightAppColors.raised);
      }
    }
  });
}

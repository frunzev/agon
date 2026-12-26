import 'dart:math';

import 'package:agent_orchestration/data/models/step_kind.dart';
import 'package:agent_orchestration/screens/workflow_builder/canvas_geometry.dart';
import 'package:agent_orchestration/screens/workflow_builder/diagram_nodes.dart';
import 'package:agent_orchestration/theme/app_palettes.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'agent_node_box_scene.dart';

void main() {
  testWidgets('test_build_outline_property_only_a_chosen_step_stands_out', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161907);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramNode node = await pumpRandomNodeBox(tester, random);
      final BoxBorder? outline = readNodeOutline(tester).border;
      if (node.isBeingAdded) {
        expect(outline, isNull);
        continue;
      }

      final Border border = outline! as Border;
      final Color restingColor = node.stepKind == StepKind.person
          ? lightAppColors.attention
          : lightAppColors.lineStrong;

      expect(border.isUniform, isTrue);
      expect(
        border.top.width,
        node.isSelected ? AppBorders.selected : AppBorders.thin,
      );
      expect(
        border.top.color,
        node.isSelected ? lightAppColors.action : restingColor,
      );
    }
  });

  testWidgets('test_build_outline_property_the_tint_tells_the_kind', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161908);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DiagramNode node = await pumpRandomNodeBox(tester, random);

      final Color restingTint = node.stepKind == StepKind.person
          ? lightAppColors.attentionTint
          : lightAppColors.raised;
      expect(
        readNodeOutline(tester).color,
        node.isBeingAdded ? lightAppColors.actionTint : restingTint,
      );
    }
  });

  testWidgets('test_build_outline_property_rounded_like_panels', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1161911);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpRandomNodeBox(tester, random);

      expect(
        readNodeOutline(tester).borderRadius,
        BorderRadius.circular(AppRadii.panel),
      );
      expect(
        tester.getSize(findNodeOutlineBox()),
        const Size(CanvasMetrics.nodeWidth, CanvasMetrics.nodeHeight),
      );
    }
  });
}

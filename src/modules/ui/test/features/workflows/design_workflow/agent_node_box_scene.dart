import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/agent_node_box.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/screens/random_page_windows.dart';
import 'support/random_node_fields.dart';

const Size _desktopStepSize = Size(320, 94);
const Size _phoneStepSize = Size(320, 100);

Size findPageStepSize(WidgetTester tester) {
  final LayoutDensity density = LayoutDensity.of(
    tester.element(find.byType(AgentNodeBox)),
  );
  return density.isTouch ? _phoneStepSize : _desktopStepSize;
}

AgentNodeBox buildNodeBox(DiagramNode node) {
  return AgentNodeBox(node: node, onPressed: null);
}

Future<DiagramNode> pumpRandomNodeBox(
  WidgetTester tester,
  Random random,
) async {
  final DiagramNode node = randomDiagramNode(random);
  await pumpPageInRandomWindow(
    tester,
    random: random,
    page: Center(child: buildNodeBox(node)),
  );
  return node;
}

Finder findNodeOutlineBox() {
  return find
      .descendant(
        of: find.byType(AgentNodeBox),
        matching: find.byType(DecoratedBox),
      )
      .first;
}

BoxDecoration readNodeOutline(WidgetTester tester) {
  final DecoratedBox box = tester.widget(findNodeOutlineBox());
  return box.decoration as BoxDecoration;
}

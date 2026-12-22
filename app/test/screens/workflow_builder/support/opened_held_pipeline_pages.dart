import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/builder_harness.dart';
import '../../support/refused_action_properties.dart';
import 'held_builder_page.dart';

const String pipelinePlannerName = 'plan';

Future<HeldBuilderPage> openHeldPipelinePage(
  WidgetTester tester,
  Random random,
) async {
  final HeldBuilderPage page = HeldBuilderPage(workflowId: pipelineId);
  await tester.pumpWidget(const SizedBox.shrink());
  await page.open(tester, size: randomActionWindowSize(random));
  return page;
}

Future<HeldBuilderPage> openHeldPipelineOnPlanner(
  WidgetTester tester,
  Random random,
) async {
  final HeldBuilderPage page = await openHeldPipelinePage(tester, random);
  await selectDiagramNode(tester, pipelinePlannerName);
  return page;
}

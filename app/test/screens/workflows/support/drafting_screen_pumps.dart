import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/workflow_draft.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/screens/workflows/workflow_drafting_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

Future<void> pumpDraftingScreenAtRandomWidth(
  WidgetTester tester,
  Random random, {
  required WorkflowDraft draft,
  required WorkflowRepository workflows,
  required AppNavigation navigation,
}) async {
  final AppDependencies dependencies = buildGalleryDependencies();
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  useViewSize(tester, Size(width, desktopHeight));
  await tester.pumpWidget(
    wrapInApp(
      WorkflowDraftingScreen(
        key: UniqueKey(),
        draft: draft,
        workflowRepository: workflows,
        deviceRepository: dependencies.deviceRepository,
        skillRepository: dependencies.skillRepository,
        navigation: navigation,
      ),
      platform: platformMeantByWidth(width),
    ),
  );
  await tester.pump();
}

import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../support/app_harness.dart';
import '../support/approval_decision_taps.dart';
import '../support/random_inputs.dart';

const TaskRunRoute _chatRoute = TaskRunRoute(GalleryRunIds.release42);

void main() {
  testWidgets('test_review_approval_property_one_tap_decides_at_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10011);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ApprovalDecision decision = pickOne(
        random,
        ApprovalDecision.values,
      );
      final AppDependencies dependencies = buildGalleryDependencies();
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpApp(
        tester,
        size: phoneSize,
        route: _chatRoute,
        dependencies: dependencies,
      );
      await pumpFrames(tester);

      await tapApprovalDecision(tester, decision);

      expectReleasePushDecided(dependencies, decision);
    }
  });
}

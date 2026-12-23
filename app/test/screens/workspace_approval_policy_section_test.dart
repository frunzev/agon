import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/tab_strip.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/random_inputs.dart';

const String _tabLabel = 'Commands and pushes';
Future<void> _openCommandsTab(WidgetTester tester) async {
  await tapVisible(
    tester,
    find.descendant(of: find.byType(TabStrip), matching: find.text(_tabLabel)),
  );
  await pumpFrames(tester);
}

void main() {
  testWidgets(
    'test_workspace_approval_policy_section_property_tap_sets_workspace',
    (WidgetTester tester) async {
      final Random random = seededRandom(9811);
      final AppDependencies dependencies = buildGalleryDependencies();
      await pumpApp(
        tester,
        size: desktopSize,
        route: const SectionRoute(AppSection.settings),
        dependencies: dependencies,
      );
      await _openCommandsTab(tester);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final ApprovalPolicy chosen = pickOne(random, ApprovalPolicy.values);

        await tapVisible(
          tester,
          find.text(describeApprovalPolicyTitle(chosen)),
        );
        await pumpFrames(tester);

        expect(
          dependencies.workspaceRepository.currentWorkspace().approvalPolicy,
          chosen,
        );
      }
    },
  );
}

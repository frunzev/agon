import 'package:agent_orchestration/features/workspaces/create_workspace/tab_strip.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/screens/refused_action_properties.dart';
import '../../../support/screens/refusing_place_repositories.dart';

const String _autoTitle = 'Auto';
const String _askMeTitle = 'Ask me';

RefusedActionCase _buildChangeApprovalPolicyCase() {
  late WorkspaceRepository workspaceRepository;
  late ApprovalPolicy policyBeforeTap;

  return RefusedActionCase(
    functionName: 'change_approval_policy',
    actionLabel: changeSettingLabel,
    openPage: (tester, {required size, required refusal}) async {
      final AppDependencies gallery = buildGalleryDependencies();
      workspaceRepository = RefusingWorkspaceRepository(
        stored: gallery.workspaceRepository,
        refusal: refusal,
      );
      await pumpApp(
        tester,
        size: size,
        route: const SectionRoute(AppSection.settings),
        dependencies: replaceRepositories(
          gallery,
          workspaceRepository: workspaceRepository,
        ),
      );
      final Finder tab = find.descendant(
        of: find.byType(TabStrip),
        matching: find.text(SettingsTab.commands.label),
      );
      await tester.ensureVisible(tab);
      await tester.tap(tab);
      await pumpFrames(tester);
    },
    performAction: (tester) async {
      policyBeforeTap = workspaceRepository.currentWorkspace().approvalPolicy;
      final String otherTitle = policyBeforeTap == ApprovalPolicy.neverAsk
          ? _askMeTitle
          : _autoTitle;
      final Finder otherChoice = find.text(otherTitle);
      await tester.ensureVisible(otherChoice);
      await tester.tap(otherChoice);
      await pumpFrames(tester);
    },
    expectSucceeded: (tester) {
      final ApprovalPolicy policyAfterTap = workspaceRepository
          .currentWorkspace()
          .approvalPolicy;
      expect(policyAfterTap, isNot(policyBeforeTap));
    },
  );
}

void main() {
  registerRefusedActionProperties(
    _buildChangeApprovalPolicyCase(),
    seed: 91601,
  );
}

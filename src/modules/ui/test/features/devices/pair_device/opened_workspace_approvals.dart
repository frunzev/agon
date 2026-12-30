import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/form_finders.dart';
import 'pairing_approval_steps.dart';
import 'pairing_flow_harness.dart';

typedef OpenedApproval = ({List<Workspace> workspaces, PairingPage page});

Future<OpenedApproval> openApprovalOfRandomWorkspaces(
  WidgetTester tester,
  Random random,
) async {
  final List<Workspace> workspaces = randomWorkspaces(random);
  final PairingPage page = await openRandomApproval(
    tester,
    random,
    workspaces,
  );
  return (workspaces: workspaces, page: page);
}

Future<OpenedApproval> openApprovalWithSpareWorkspaces(
  WidgetTester tester,
  Random random,
) async {
  final List<Workspace> workspaces = <Workspace>[
    ...randomWorkspaces(random),
    ...randomWorkspaces(random).map(renameAsSpare),
  ];
  final PairingPage page = await openRandomApproval(
    tester,
    random,
    workspaces,
  );
  return (workspaces: workspaces, page: page);
}

Future<void> deleteWorkspaceDuringApproval(
  WidgetTester tester, {
  required PairingPage page,
  required WorkspaceId workspaceId,
}) async {
  await page.dependencies.workspaceRepository.deleteWorkspace(workspaceId);
  await pumpFrames(tester);
}

Future<void> chooseEveryWorkspace(
  WidgetTester tester,
  List<Workspace> workspaces,
) async {
  for (final String name in listWorkspaceNames(workspaces)) {
    await addFieldTag(tester, label: workspacesLabel, tag: name);
  }
}

Future<OpenedApproval> deleteFirstChosenOfSpareWorkspaces(
  WidgetTester tester,
  Random random,
) async {
  final OpenedApproval opened = await openApprovalWithSpareWorkspaces(
    tester,
    random,
  );
  await deleteWorkspaceDuringApproval(
    tester,
    page: opened.page,
    workspaceId: opened.workspaces.first.id,
  );
  return opened;
}

typedef ChangedApproval = ({OpenedApproval opened, List<String> chosen});

Future<ChangedApproval> changeChosenOfRandomWorkspaces(
  WidgetTester tester,
  Random random,
) async {
  final OpenedApproval opened = await openApprovalOfRandomWorkspaces(
    tester,
    random,
  );
  final List<String> chosen = await changeChosenWorkspacesRandomly(
    tester,
    random,
    opened.workspaces,
  );
  return (opened: opened, chosen: chosen);
}

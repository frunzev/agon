import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_dialog.dart';

import '../../../support/fresh_app_pumps.dart';
import '../../../support/random_inputs.dart';
import '../../shared/support/scope_fields_scenes.dart';

const Offset dialogBarrierSpot = Offset(4, 4);

List<WorkspaceId> listAvailableIds(WorkspaceScope availability) {
  return switch (availability) {
    AllWorkspaces() => const <WorkspaceId>[],
    OnlyWorkspaces(:final List<WorkspaceId> workspaces) => workspaces,
  };
}

List<Workspace> pickSomeWorkspaces(Random random, List<Workspace> workspaces) {
  final List<Workspace> chosen = <Workspace>[];
  for (final Workspace workspace in workspaces) {
    if (random.nextBool()) {
      chosen.add(workspace);
    }
  }
  if (chosen.isEmpty) {
    chosen.add(pickOne(random, workspaces));
  }
  chosen.shuffle(random);
  return chosen;
}

Future<void> pumpOnRandomWidth(
  WidgetTester tester,
  Random random,
  Widget child,
) async {
  await pumpInFreshAppAtRandomWidth(
    tester,
    random: random,
    child: Center(child: child),
  );
}

Future<void> chooseWorkspacesInDialog(
  WidgetTester tester,
  List<Workspace> chosen,
) async {
  for (final Workspace workspace in chosen) {
    addFieldsTag(tester, scopeWorkspacesLabel, workspace.name);
    await tester.pumpAndSettle();
  }
  final Finder doneButton = find.descendant(
    of: find.byType(WorkflowAvailabilityDialog),
    matching: find.text(availabilityDoneLabel),
  );
  await tester.tap(doneButton);
  await tester.pumpAndSettle();
}

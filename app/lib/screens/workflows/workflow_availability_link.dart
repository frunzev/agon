import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_dialog.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_editor.dart';
import 'package:agent_orchestration/screens/workflows/workflow_text.dart';
import 'package:agent_orchestration/widgets/inline_link.dart';

const String availableInPrefix = 'Available in: ';

class WorkflowAvailabilityLink extends WorkflowAvailabilityEditor {
  const WorkflowAvailabilityLink({
    required super.workspaces,
    required super.availability,
    required super.onChanged,
    super.key,
  });

  @override
  Widget build(BuildContext context) {
    final String places = describeAvailability(availability, workspaces);

    return InlineLink(
      label: '$availableInPrefix$places',
      onPressed: () => unawaited(_askAndReport(context)),
    );
  }

  Future<void> _askAndReport(BuildContext context) async {
    final WorkspaceScope? chosen = await askWorkflowAvailability(
      context: context,
      workspaces: workspaces,
      availability: availability,
    );
    if (chosen == null) {
      return;
    }

    onChanged(chosen);
  }
}

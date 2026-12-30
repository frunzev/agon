import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/rules/workflow_graph.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';

const String _allWorkspacesLabel = 'All workspaces';
const String _noWorkspaceLabel = 'No workspace';
const String _listSeparator = ', ';

String describeAvailability(
  WorkspaceScope availability,
  List<Workspace> workspaces,
) {
  switch (availability) {
    case AllWorkspaces():
      return _allWorkspacesLabel;
    case OnlyWorkspaces():
      final List<String> names = <String>[];
      for (final WorkspaceId workspaceId in availability.workspaces.toSet()) {
        for (final Workspace workspace in workspaces) {
          if (workspace.id == workspaceId) {
            names.add(workspace.name);
          }
        }
      }
      if (names.isEmpty) {
        return _noWorkspaceLabel;
      }
      return names.join(_listSeparator);
  }
}

SignatureState findSignatureState(Workflow workflow, WorkflowChange? change) {
  if (workflow.signature == null) {
    return SignatureState.notSignedYet;
  }
  if (change != null) {
    return SignatureState.changedNotSigned;
  }
  return SignatureState.signed;
}

String describeSignatureState(SignatureState state) {
  switch (state) {
    case SignatureState.signed:
      return 'Signed';
    case SignatureState.notSignedYet:
      return 'Not signed yet';
    case SignatureState.changedNotSigned:
      return 'Changed, not signed';
  }
}

StatusLabel buildSignatureLabel(SignatureState state) {
  final bool isSigned = state == SignatureState.signed;

  return StatusLabel(
    text: describeSignatureState(state),
    tone: isSigned ? StatusTone.muted : StatusTone.attention,
  );
}

RowLead buildSignatureIcon(SignatureState state) {
  final bool isSigned = state == SignatureState.signed;

  return RowLead(
    icon: isSigned ? AppIconKind.check : AppIconKind.alert,
    tone: isSigned ? RowLeadTone.muted : RowLeadTone.attention,
  );
}

String describeAgentNames(Workflow workflow) {
  if (workflow.agents.isEmpty) {
    return 'No agents yet';
  }

  final List<String> names = <String>[
    for (final WorkflowAgent agent in orderAgents(workflow)) agent.name,
  ];
  return names.join(_listSeparator);
}

String describeLastUse(DateTime? lastUsedAt, DateTime now) {
  if (lastUsedAt == null) {
    return 'Never';
  }
  return describeTimeSince(lastUsedAt, now);
}

String describeSignedSummary({
  required Workflow workflow,
  required List<Workspace> workspaces,
  required DeviceNames deviceNames,
  required DateTime now,
}) {
  final String availability = lowercaseFirstLetter(
    describeAvailability(workflow.availability, workspaces),
  );
  final WorkflowSignature? signature = workflow.signature;
  if (signature == null) {
    return 'In $availability · not signed yet';
  }

  final String signer = deviceNames.describeDevice(signature.signedBy);
  final DateTime? signedAt = signature.signedAt;
  if (signedAt == null) {
    return 'In $availability · signed on $signer';
  }

  final String since = lowercaseFirstLetter(describeTimeSince(signedAt, now));
  return 'In $availability · signed on $signer $since';
}

DateTime? findLastWorkflowUse({
  required WorkflowId workflowId,
  required List<Task> tasks,
  required List<Run> Function(TaskId taskId) listRuns,
}) {
  final TaskDoer doer = WorkflowDoer(workflowId);
  DateTime? latest;

  for (final Task task in tasks) {
    if (task.doer != doer) {
      continue;
    }
    for (final Run run in listRuns(task.id)) {
      if (latest == null || run.startedAt.isAfter(latest)) {
        latest = run.startedAt;
      }
    }
  }
  return latest;
}

String describeChangeSummary({
  required WorkflowChange change,
  required DeviceNames deviceNames,
  required DateTime now,
}) {
  final List<String> parts = <String>['Changed'];

  final DateTime? changedAt = change.changedAt;
  if (changedAt != null) {
    parts.add(lowercaseFirstLetter(describeTimeSince(changedAt, now)));
  }

  final DeviceId? changedBy = change.changedBy;
  if (changedBy != null) {
    parts.add('on ${deviceNames.describeDevice(changedBy)}');
  }
  return parts.join(' ');
}

String describeRunsUntilSigned({
  required WorkflowChange change,
  required DateTime? signedAt,
  required DateTime now,
}) {
  if (!change.signedVersionRuns) {
    return 'Until then, runners cannot run it.';
  }
  if (signedAt == null) {
    return 'Until then, runners keep using the signed version.';
  }

  final String since = lowercaseFirstLetter(describeTimeSince(signedAt, now));
  return 'Until then, runners keep using the version signed $since.';
}

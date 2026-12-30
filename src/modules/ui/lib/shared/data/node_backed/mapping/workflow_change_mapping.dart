import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';

String summarizeDocumentChanges(List<node.DiffLine> lines) {
  final List<WorkflowDifference> differences = listDocumentDifferences(lines);
  if (differences.isEmpty) {
    return 'Needs a new signature';
  }

  final List<String> newSites = <String>[
    for (final WorkflowDifference difference in differences)
      ...readNewSites(difference.change),
  ];
  if (newSites.isNotEmpty) {
    return 'Adds ${newSites.join(', ')} to its network allowlist';
  }

  final String subject = differences.first.subject;
  final int otherCount = differences.length - 1;
  if (otherCount == 0) {
    return subject;
  }
  return '$subject and $otherCount more changes';
}

WorkflowChange? mapPendingChangeFromNode(node.WorkflowView view) {
  checkSignatureMatchesState(view);
  if (view.signatureState != node.SignatureState.changedNotSigned) {
    return null;
  }

  return WorkflowChange(
    workflowId: view.workflow.id,
    changedBy: view.changedBy,
    changedAt: view.changedAt,
    summary: summarizeDocumentChanges(view.changes),
    differences: listDocumentDifferences(view.changes),
    signedDocument: readSignedDocument(view),
    changedDocument: view.document,
    signedVersionRuns: view.signedVersionRuns,
  );
}

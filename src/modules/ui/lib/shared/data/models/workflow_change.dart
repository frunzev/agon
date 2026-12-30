import 'package:agent_orchestration/shared/data/models/identifiers.dart';

final class WorkflowDifference {
  const WorkflowDifference({required this.subject, required this.change});

  final String subject;
  final String change;
}

final class WorkflowChange {
  WorkflowChange({
    required this.workflowId,
    required this.changedBy,
    required this.changedAt,
    required this.summary,
    required List<WorkflowDifference> differences,
    required this.signedDocument,
    required this.changedDocument,
    required this.signedVersionRuns,
  }) : differences = List<WorkflowDifference>.unmodifiable(differences);

  final WorkflowId workflowId;
  final DeviceId? changedBy;
  final DateTime? changedAt;
  final String summary;
  final List<WorkflowDifference> differences;
  final String signedDocument;
  final String changedDocument;
  final bool signedVersionRuns;
}

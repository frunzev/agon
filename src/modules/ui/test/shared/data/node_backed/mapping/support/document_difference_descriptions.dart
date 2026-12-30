import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/workflow.dart';

const String addedSubject = 'Added';
const String removedSubject = 'Removed';

List<List<String>> describeDifferences(List<WorkflowDifference> differences) {
  return <List<String>>[
    for (final WorkflowDifference difference in differences)
      <String>[difference.subject, difference.change],
  ];
}

List<List<String>> expectShownLines(List<node.DiffLine> lines) {
  return <List<String>>[
    for (final node.DiffLine line in lines)
      if (line.change == node.DiffLineChange.added)
        <String>[addedSubject, line.text]
      else if (line.change == node.DiffLineChange.removed)
        <String>[removedSubject, line.text],
  ];
}

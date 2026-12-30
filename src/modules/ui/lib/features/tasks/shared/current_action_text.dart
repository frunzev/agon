import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

const String _wordSeparator = ' ';
const Map<String, String> _ongoingVerbs = <String, String>{
  'Ran': 'Running',
  'Edited': 'Editing',
  'Wrote': 'Writing',
  'Changed': 'Changing',
  'Deleted': 'Deleting',
  'Read': 'Reading',
  'Opened': 'Opening',
  'Listed': 'Listing',
  'Searched': 'Searching',
  'Looked': 'Looking',
  'Fetched': 'Fetching',
};

String describeOngoingAction(String finishedAction) {
  final List<String> words = finishedAction.split(_wordSeparator);
  final String? ongoingVerb = _ongoingVerbs[words.first];
  if (ongoingVerb == null) {
    return finishedAction;
  }
  return <String>[ongoingVerb, ...words.skip(1)].join(_wordSeparator);
}

String? describeCurrentAction({required Run run, required RunStep step}) {
  if (step.status != StepStatus.running) {
    return null;
  }

  for (final LogLine line in run.log.reversed) {
    if (line.stepName == step.name && line.toolActivity is ToolCall) {
      return describeOngoingAction(line.text);
    }
  }
  return null;
}

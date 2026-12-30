import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';

const String _separator = ' · ';
const String _agoEnding = ' ago';

String describeRunSummary({
  required Run run,
  required Workflow? workflow,
  required String projectName,
  required DateTime now,
}) {
  final String runName = '${workflow?.name ?? 'Run'} #${run.number}';
  return <String>[
    runName,
    projectName,
    _describeTiming(run, now),
  ].join(_separator);
}

String _describeTiming(Run run, DateTime now) {
  if (run.status != RunStatus.queued) {
    return describeRunTiming(run, now);
  }
  final String since = describeTimeSince(run.startedAt, now);
  if (since == justNowText) {
    return 'waiting';
  }
  if (since.endsWith(_agoEnding)) {
    return 'waiting ${since.substring(0, since.length - _agoEnding.length)}';
  }
  return 'waiting since ${lowercaseFirstLetter(since)}';
}

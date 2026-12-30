import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';

const int _fewestStepsWorthCounting = 2;

String? describeStepProgress(Run run) {
  final bool showsProgress =
      isRunActive(run) || run.status == RunStatus.failed;
  if (!showsProgress || run.steps.length < _fewestStepsWorthCounting) {
    return null;
  }

  final int position = run.steps.indexOf(findCurrentStep(run)) + 1;
  return 'step $position of ${run.steps.length}';
}

String describeRunLabel({
  required Task task,
  required Workflow? workflow,
  required Run run,
}) {
  final String name = workflow?.name ?? task.title;

  return '$name #${run.number}';
}

String lowercaseFirstLetter(String text) {
  if (text.isEmpty) {
    return text;
  }

  final String firstCharacter = String.fromCharCode(text.runes.first);
  final String rest = text.substring(firstCharacter.length);
  return '${firstCharacter.toLowerCase()}$rest';
}

String capitalizeFirstLetter(String text) {
  if (text.isEmpty) {
    return text;
  }
  final String firstCharacter = String.fromCharCode(text.runes.first);
  final String rest = text.substring(firstCharacter.length);
  return '${firstCharacter.toUpperCase()}$rest';
}

String describeFailureLine(RunFailure failure) {
  return 'Failed: ${failure.reason}';
}

String _describeStart(DateTime startedAt, DateTime now) {
  final int daysAgo = countCalendarDaysBetween(startedAt, now);
  if (daysAgo == 1) {
    return 'started yesterday at ${formatClockTime(startedAt)}';
  }

  final String since = describeTimeSince(startedAt, now);
  return 'started ${lowercaseFirstLetter(since)}';
}

String describeRunTiming(Run run, DateTime now) {
  final DateTime? finishedAt = run.finishedAt;
  if (isRunActive(run) || finishedAt == null) {
    return _describeStart(run.startedAt, now);
  }

  final String verb = run.status == RunStatus.done ? 'finished' : 'stopped';
  final int daysAgo = countCalendarDaysBetween(finishedAt, now);
  final String clock = formatClockTime(finishedAt);
  if (daysAgo == 1) {
    return '$verb yesterday at $clock';
  }
  if (daysAgo > 1) {
    return '$verb $daysAgo days ago';
  }
  return '$verb today at $clock';
}

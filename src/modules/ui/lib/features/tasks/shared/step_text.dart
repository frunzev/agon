import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/parts/status_labels.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/runner_target_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';

const String _separator = ' · ';

Duration _measureStep(RunStep step, DateTime until) {
  final DateTime? startedAt = step.startedAt;
  if (startedAt == null) {
    return Duration.zero;
  }
  return until.difference(startedAt);
}

List<TextSegment> _describeSkippedStep({
  required RunStep step,
  required DateTime now,
}) {
  if (step.startedAt == null) {
    return const <TextSegment>[TextSegment('Did not start')];
  }

  final DateTime stoppedAt = step.finishedAt ?? now;
  final String ranFor = describeStepDuration(_measureStep(step, stoppedAt));
  return <TextSegment>[TextSegment('Stopped after $ranFor')];
}

List<TextSegment> describePersonStepSubtitle({
  required RunStep step,
  required DateTime now,
}) {
  switch (step.status) {
    case StepStatus.waiting:
      return const <TextSegment>[TextSegment('Will ask you')];
    case StepStatus.skipped:
      return _describeSkippedStep(step: step, now: now);
    case StepStatus.waitingForPerson:
    case StepStatus.running:
    case StepStatus.waitingForApproval:
      final String asked = describeWholeMinutes(_measureStep(step, now));
      return <TextSegment>[TextSegment('Asked you $asked ago')];
    case StepStatus.done:
    case StepStatus.failed:
      final DateTime answeredAt = step.finishedAt ?? now;
      final String took = describeStepDuration(_measureStep(step, answeredAt));
      return <TextSegment>[TextSegment('You · answered after $took')];
  }
}

String describeStepWait(RunStep step, DeviceNames deviceNames) {
  final DeviceId? runner = step.runner;
  if (runner == null) {
    return waitingForRunnerText;
  }
  return 'Getting ready on ${deviceNames.describeDevice(runner)}';
}

List<TextSegment> describeStepSubtitle({
  required RunStep step,
  required RunnerTarget target,
  required DeviceNames deviceNames,
  required DateTime now,
}) {
  final DeviceId? runner = step.runner;
  final String runnerName = runner == null
      ? waitingForRunnerText
      : deviceNames.describeDevice(runner);

  switch (step.status) {
    case StepStatus.waiting:
      if (runner == null) {
        return describeRunnerTarget(target, deviceNames);
      }
      return <TextSegment>[TextSegment(describeStepWait(step, deviceNames))];
    case StepStatus.skipped:
      return _describeSkippedStep(step: step, now: now);
    case StepStatus.waitingForPerson:
      final String asked = describeWholeMinutes(_measureStep(step, now));
      return <TextSegment>[TextSegment('Asked you $asked ago')];
    case StepStatus.running:
    case StepStatus.waitingForApproval:
      final String elapsed = describeWholeMinutes(_measureStep(step, now));
      final String progress = '$runnerName$_separator$elapsed so far';
      return <TextSegment>[TextSegment(progress)];
    case StepStatus.done:
    case StepStatus.failed:
      final DateTime finishedAt = step.finishedAt ?? now;
      final String took = describeStepDuration(_measureStep(step, finishedAt));
      return <TextSegment>[TextSegment('$runnerName$_separator$took')];
  }
}

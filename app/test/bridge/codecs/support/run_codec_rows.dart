import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/run_progress_values.dart';

import '../../support/random_run_json.dart';
import 'codec_rows.dart';

const List<ConstructorRow> runConstructorRows = <ConstructorRow>[
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'current_step',
      buildJson: randomCurrentStepJson,
      decode: CurrentStep.fromJson,
    ),
    rebuild: _rebuildCurrentStep,
  ),
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'run_progress',
      buildJson: randomRunProgressJson,
      decode: RunProgress.fromJson,
    ),
    rebuild: _rebuildRunProgress,
  ),
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'run_view',
      buildJson: randomRunViewJson,
      decode: RunView.fromJson,
    ),
    rebuild: _rebuildRunView,
  ),
];

JsonEncodable _rebuildCurrentStep(JsonEncodable value) {
  final CurrentStep step = value as CurrentStep;
  return CurrentStep(
    number: step.number,
    name: step.name,
    runner: step.runner,
    status: step.status,
  );
}

JsonEncodable _rebuildRunProgress(JsonEncodable value) {
  final RunProgress progress = value as RunProgress;
  return RunProgress(
    runId: progress.runId,
    number: progress.number,
    status: progress.status,
    link: progress.link,
    startedAt: progress.startedAt,
    finishedAt: progress.finishedAt,
    stepCount: progress.stepCount,
    currentStep: progress.currentStep,
  );
}

JsonEncodable _rebuildRunView(JsonEncodable value) {
  final RunView view = value as RunView;
  return RunView(
    run: view.run,
    progress: view.progress,
    link: view.link,
    linkLostAt: view.linkLostAt,
  );
}

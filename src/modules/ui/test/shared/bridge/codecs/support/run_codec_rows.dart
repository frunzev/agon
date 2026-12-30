import 'package:agent_orchestration/shared/bridge/codecs/run_progress_values.dart';

import '../../support/random_run_json.dart';
import 'codec_rows.dart';

const List<EncodableRow> runConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'current_step',
    buildJson: randomCurrentStepJson,
    decode: CurrentStep.fromJson,
  ),
  EncodableRow(
    typeName: 'run_progress',
    buildJson: randomRunProgressJson,
    decode: RunProgress.fromJson,
  ),
  EncodableRow(
    typeName: 'run_view',
    buildJson: randomRunViewJson,
    decode: RunView.fromJson,
  ),
];

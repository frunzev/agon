import 'package:agent_orchestration/shared/bridge/codecs/person_step_values.dart';

import 'node_shapes.dart';
import 'random_branching_json.dart';
import 'wire_encoded_runs.dart';

const List<NodeShape> branchingNodeShapes = <NodeShape>[
  NodeShape(
    'earlier_round_from_json',
    randomEarlierRoundJson,
    decodeWireEncodedEarlierRound,
  ),
  NodeShape('run_note_from_json', randomRunNoteJson, decodeWireEncodedRunNote),
  NodeShape(
    'open_person_step_from_json',
    randomOpenPersonStepJson,
    OpenPersonStep.fromJson,
  ),
];

import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_step_progress.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../bridge/support/node_wire_names.dart';

const Set<String> _rustFinishedRunStatuses = <String>{
  'done',
  'failed',
  'cancelled',
};

const Set<String> _rustFinishedStepStatuses = <String>{
  'done',
  'failed',
  'skipped',
};

void main() {
  test('test_map_step_status_from_node_property_finished_matches_rust', () {
    for (final String wireName in nodeStepStatuses) {
      final StepStatus status = node.StepStatus.decode(wireName);

      expect(
        isStepFinished(status),
        _rustFinishedStepStatuses.contains(wireName),
      );
    }
  });

  test('test_map_run_status_from_node_property_finished_matches_rust', () {
    for (final String wireName in nodeRunStatuses) {
      final RunStatus status = node.RunStatus.decode(wireName);

      expect(
        isRunFinished(status),
        _rustFinishedRunStatuses.contains(wireName),
      );
    }
  });
}

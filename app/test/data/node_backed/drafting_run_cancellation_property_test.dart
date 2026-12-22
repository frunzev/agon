import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/node_backed/drafting_run_cancellation.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';

import '../../bridge/support/random_run_json.dart';
import '../../support/random_inputs.dart';
import 'support/simulated_node_replies.dart';

const int _largestRunCount = 4;
const String _noRunProblem = 'The draft has no run to stop';
const TaskId _draftingTaskId = TaskId('drafting-task');

typedef _RunJson = Map<String, Object?>;

List<_RunJson> _randomRuns(Random random) {
  final int count = random.nextInt(_largestRunCount + 1);
  return <_RunJson>[for (int i = 0; i < count; i += 1) randomRunJson(random)];
}

String _findLatestRunId(List<_RunJson> runs) {
  _RunJson latest = runs.first;
  for (final _RunJson run in runs) {
    final int number = run['number']! as int;
    final int latestNumber = latest['number']! as int;
    if (number > latestNumber) {
      latest = run;
    }
  }
  return latest['id']! as String;
}

void main() {
  test(
    'test_cancel_latest_drafting_run_property_cancels_only_the_latest_run',
    () async {
      final Random random = seededRandom(9331);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<_RunJson> runs = _randomRuns(random);
        final List<Object?> listedTaskIds = <Object?>[];
        final List<Object?> cancelledRunIds = <Object?>[];
        final NodeCommandChannel channel = buildSimulatedChannel(
          (String inputJson) => answerSimulatedCommand(
            inputJson: inputJson,
            handlers: <String, SimulatedHandler>{
              'list_runs': (SimulatedCommand command) {
                listedTaskIds.add(command['task_id']);
                return runs;
              },
              'cancel_run': (SimulatedCommand command) {
                cancelledRunIds.add(command['run_id']);
                return null;
              },
            },
            failingCommands: const <String>{},
          ),
        );

        final Future<void> cancelling = cancelLatestDraftingRun(
          channel: channel,
          draftingTaskId: _draftingTaskId,
          noRunProblem: _noRunProblem,
        );

        if (runs.isEmpty) {
          await expectLater(
            cancelling,
            throwsA(
              isA<PeopleFacingRefusal>().having(
                (PeopleFacingRefusal refusal) => refusal.message,
                'message',
                _noRunProblem,
              ),
            ),
          );
          expect(cancelledRunIds, isEmpty);
        } else {
          await cancelling;
          expect(cancelledRunIds, <Object?>[_findLatestRunId(runs)]);
        }
        expect(listedTaskIds, <Object?>[_draftingTaskId.value]);
      }
    },
  );
}

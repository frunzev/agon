import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/agon_item_arguments.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';
import 'support/agon_session_rig.dart';

const int _sessionIterations = 8;
const int _mostCommands = 6;
const int _mostMillisecondsTyped = 500;
const Duration _longEnough = Duration(seconds: 3);
const JsonObject _lookUp = <String, Object?>{'command': 'list_tasks'};

String _createTask(AgonSessionRig rig) {
  return writeAgonReply('', <JsonObject>[
    <String, Object?>{
      'command': 'create_task',
      ...buildAgonItemArguments(
        kind: AgonItemKind.task,
        title: askedTaskTitle,
        dependencies: rig.dependencies,
      ),
    },
  ]);
}

Future<Completer<Object?>> _startLookUps(
  WidgetTester tester,
  AgonSessionRig rig,
  int commandCount,
) async {
  final Completer<Object?> firstLookUp = Completer<Object?>();
  rig.agon.lookedUp = firstLookUp.future;
  rig.agon.answerNext(
    writeAgonReply('', List<JsonObject>.filled(commandCount, _lookUp)),
  );
  await rig.session.sendUserMessage(
    'look at the tasks',
    navigation: rig.navigation,
  );
  await tester.pump();
  return firstLookUp;
}

List<String?> _readProblems(AgonSessionRig rig) {
  final AgonResultsNote note = rig.readLastNote()! as AgonResultsNote;
  return <String?>[
    for (final AgonResult carriedOut in note.results) carriedOut.problem,
  ];
}

void main() {
  testWidgets('test_stop_property_no_further_command_is_carried_out', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10181);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final AgonStage stage = rig.dependencies.agonStage;
      final int commandCount = 2 + random.nextInt(_mostCommands);
      final Completer<Object?> firstLookUp = await _startLookUps(
        tester,
        rig,
        commandCount,
      );
      expect(stage.isCarryingOut, isTrue);

      await rig.session.stop();
      firstLookUp.complete(null);
      await tester.pump();

      expect(rig.agon.lookUps, hasLength(1));
      expect(_readProblems(rig), <String?>[
        null,
        ...List<String>.filled(commandCount - 1, stoppedByUserProblem),
      ]);
      expect(stage.isCarryingOut, isFalse);
    }
  });

  testWidgets('test_stop_property_the_next_answer_changes_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10182);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final int taskCount = rig.tasks.listTasks().length;
      final Completer<Object?> firstLookUp = await _startLookUps(
        tester,
        rig,
        1 + random.nextInt(_mostCommands),
      );
      rig.agon.answerNext(_createTask(rig));

      await rig.session.stop();
      firstLookUp.complete(null);
      await tester.pump();
      await tester.pump(_longEnough);

      expect(_readProblems(rig), <Matcher>[isNotNull]);
      expect(rig.tasks.listTasks(), hasLength(taskCount));
    }
  });

  testWidgets('test_stop_property_a_task_being_typed_is_not_saved', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10183);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final int taskCount = rig.tasks.listTasks().length;
      final int typedMilliseconds = random.nextInt(_mostMillisecondsTyped);
      rig.agon.answerNext(_createTask(rig));
      await rig.session.sendUserMessage(
        'write the task',
        navigation: rig.navigation,
      );
      await tester.pump(Duration(milliseconds: typedMilliseconds));

      await rig.session.stop();
      await tester.pump(_longEnough);

      expect(_readProblems(rig), <String>[stoppedByUserProblem]);
      expect(rig.tasks.listTasks(), hasLength(taskCount));
      expect(rig.dependencies.agonStage.activity, isNull);
    }
  });
}

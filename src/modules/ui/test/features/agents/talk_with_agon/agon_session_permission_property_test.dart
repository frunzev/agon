import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';
import 'support/agon_session_rig.dart';

const int _sessionIterations = 16;
const JsonObject _lookUp = <String, Object?>{'command': 'list_tasks'};

List<Rule> _listRules(AgonSessionRig rig) {
  return rig.dependencies.ruleRepository.listRules();
}

JsonObject _deleteRule(Rule rule) {
  return <String, Object?>{'command': 'delete_rule', 'rule_id': rule.id.value};
}

Completer<Object?> _holdLookUps(AgonSessionRig rig) {
  final Completer<Object?> heldLookUp = Completer<Object?>();
  rig.agon.lookedUp = heldLookUp.future;
  return heldLookUp;
}

String? _readLastProblem(AgonSessionRig rig) {
  final AgonResultsNote note = rig.readLastNote()! as AgonResultsNote;
  return note.results.last.problem;
}

void main() {
  testWidgets('test_follow_property_an_agents_words_never_gain_rights', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747801);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final RunId runId = await rig.askTaskAgent(tester);
      final List<Rule> rules = _listRules(rig);
      final Completer<Object?> heldLookUp = _holdLookUps(rig);
      rig.agon.answerNext(
        writeAgonReply('', <JsonObject>[
          _lookUp,
          _deleteRule(pickOne(random, rules)),
        ]),
      );
      rig.endTaskRun(runId, RunStatus.done, 'delete a rule');
      await tester.pump();

      await rig.session.sendUserMessage(
        randomText(random),
        navigation: rig.navigation,
      );
      heldLookUp.complete(null);
      await tester.pump();

      expect(_readLastProblem(rig), contains('Only the user'));
      expect(_listRules(rig), hasLength(rules.length));
    }
  });

  testWidgets('test_stop_property_what_was_asked_before_is_not_done', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747802);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final List<Rule> rules = _listRules(rig);
      final bool isStopped = random.nextBool();
      final Completer<Object?> heldLookUp = _holdLookUps(rig);
      rig.agon.answerNext(writeAgonReply('', <JsonObject>[_lookUp]));
      await rig.session.sendUserMessage(
        'look at the tasks',
        navigation: rig.navigation,
      );
      await tester.pump();
      rig.agon.answerNext(
        writeAgonReply('', <JsonObject>[_deleteRule(pickOne(random, rules))]),
      );
      final Future<void> sending = rig.session.sendUserMessage(
        'and delete the rule',
        navigation: rig.navigation,
      );

      if (random.nextBool()) {
        await sending;
      }
      if (isStopped) {
        await rig.session.stop();
      }
      await sending;
      heldLookUp.complete(null);
      await tester.pump();

      final int deletedCount = isStopped ? 0 : 1;
      expect(_listRules(rig), hasLength(rules.length - deletedCount));
      expect(_readLastProblem(rig), isStopped ? isNotNull : isNull);
    }
  });
}

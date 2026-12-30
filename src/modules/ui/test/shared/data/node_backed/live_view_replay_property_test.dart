import 'dart:math';

import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/agon_repository_rig.dart';
import 'support/held_next_reply_transport.dart';
import 'support/live_run_race.dart';
import 'support/simulated_agon_node.dart';
import 'support/simulated_work_node.dart';
import 'support/task_repository_rig.dart';

const int _raceIterations = 40;
const int _chatIterations = 10;

WireRecord _startWorkingChat(Random random, SimulatedAgonNode simulated) {
  final WireRecord chat = simulated.startChat(randomAgonMessage(random));
  final WireRecord run = simulated.work.runs[chat['run_id']]!;
  run['status'] = 'running';
  return run;
}

void _answerChat(WireRecord run, WireRecord answer) {
  (run['chat']! as List<Object?>).add(answer);
  run['status'] = 'done';
}

void main() {
  test('test_replay_onto_property_no_order_of_answers_loses_a_live_line_or_'
      'the_end', () async {
    final Random random = seededRandom(90601);
    for (int i = 0; i < _raceIterations; i += 1) {
      final LiveRunRace race = await LiveRunRace.open(random);
      while (race.isAgentAtWork) {
        await race.takeRandomStep();
      }
      await race.answerEveryRead();

      final Run shown = race.shownRun;
      expect(shown.status, RunStatus.done);
      expect(shown.steps.single.status, StepStatus.done);
      expect(shown.log.map((LogLine line) => line.text), race.writtenLines);
      expect(
        shown.chat.map((ChatMessage message) => message.text),
        race.writtenMessages,
      );
      race.close();
    }
  });

  test('test_remember_property_polls_without_news_hold_no_last_answer_of_'
      'agon_back', () async {
    final Random random = seededRandom(90602);
    for (int i = 0; i < _chatIterations; i += 1) {
      final SimulatedAgonNode simulated = SimulatedAgonNode(random);
      final HeldNextReplyTransport transport = HeldNextReplyTransport(
        answer: simulated.answer,
      );
      final NodeCommandChannel channel = NodeCommandChannel(
        transport: transport,
      );
      final SingleWorkspaceRepositories repositories =
          buildSingleWorkspaceRepositories(
            channel: channel,
            livePollInterval: Duration.zero,
          );
      final NodeBackedAgonRepository agon = NodeBackedAgonRepository(
        channel: channel,
        taskRepository: repositories.tasks,
        workspaceRepository: repositories.workspaces,
        workspaceContents: const <NodeSynchronized>[],
      );
      final WireRecord run = _startWorkingChat(random, simulated);
      await agon.load();

      final WireRecord answer = buildAgentAnswerJson(random);
      _answerChat(run, answer);
      transport.holdNextReply('show_run');
      final Future<void> refreshing = agon.refreshChat();
      await transport.heldReplyArrival;
      await pumpEventQueue();
      transport.releaseHeldReply();
      await refreshing;

      final AgonChat shown = agon.chat!;
      expect(shown.turn, AgonTurn.answered);
      expect(shown.messages.last.text, answer['text']);
      agon.dispose();
      repositories.tasks.dispose();
      repositories.jobs.dispose();
    }
  });
}

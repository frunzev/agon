import 'dart:math';

import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../desktop/support/time_passing.dart';
import 'support/agon_repository_rig.dart';
import 'support/lost_answers.dart';
import 'support/out_of_order_replies.dart';
import 'support/simulated_agon_node.dart';
import 'support/simulated_node_replies.dart';
import 'support/task_repository_rig.dart';

const int _iterations = 10;
const int _longestOutageSeconds = 10;
const int _raceIterations = 40;
const int _fewestRaceSteps = 3;
const int _raceStepVariety = 10;
const int _raceStepKinds = 4;
const Set<String> _runReads = <String>{'show_run'};

typedef _OpenedAgon = ({
  NodeBackedAgonRepository agon,
  SingleWorkspaceRepositories repositories,
});

_OpenedAgon _openAgon(NodeCommandChannel channel) {
  final SingleWorkspaceRepositories repositories =
      buildSingleWorkspaceRepositories(
        channel: channel,
        livePollInterval: quietLivePollInterval,
      );
  final NodeBackedAgonRepository agon = NodeBackedAgonRepository(
    channel: channel,
    taskRepository: repositories.tasks,
    workspaceRepository: repositories.workspaces,
    workspaceContents: const <NodeSynchronized>[],
  );
  return (agon: agon, repositories: repositories);
}

void _closeAgon(_OpenedAgon opened) {
  opened.agon.dispose();
  opened.repositories.tasks.dispose();
  opened.repositories.jobs.dispose();
}

final class _ChatRace {
  _ChatRace(this._random);

  final Random _random;
  late final SimulatedAgonNode simulated = SimulatedAgonNode(_random);
  late final AnnouncingNodeAnswer _announcements = AnnouncingNodeAnswer(
    answer: simulated.answer,
    changeCommands: const <String>{'start_agon_chat'},
  );
  late final OutOfOrderReplyTransport _transport = OutOfOrderReplyTransport(
    answer: _announcements.answerAndAnnounce,
    random: _random,
  )..isHoldingReplies = true;
  late final _OpenedAgon opened = _openAgon(
    NodeCommandChannel(transport: _transport),
  );
  final PendingRaceWork _work = PendingRaceWork();

  Future<void> takeRandomStep() async {
    switch (_random.nextInt(_raceStepKinds)) {
      case 0:
        _loadChat();
      case 1:
        simulated.startChat(randomAgonMessage(_random));
        _announcements.waitingAnnouncements += 1;
      case 2:
        opened.agon.leaveChat();
        _work.start(opened.agon.sendMessage(randomAgonMessage(_random)));
      default:
        _transport.releaseRandomReply();
    }
    await pumpEventQueue();
  }

  Future<void> finish() async {
    await releaseRepliesAndAnnouncements(
      transport: _transport,
      announcements: _announcements,
      deliverAnnouncement: _loadChat,
    );
    await _work.finish();
  }

  void _loadChat() => _work.start(opened.agon.load());
}

void main() {
  testWidgets('test_send_message_property_a_started_chat_outlives_lost_'
      'answers', (WidgetTester tester) async {
    final Random random = seededRandom(90711);
    for (int i = 0; i < _iterations; i += 1) {
      final SimulatedAgonNode simulated = SimulatedAgonNode(random);
      final LostAnswers lostAnswers = LostAnswers(
        random: random,
        answer: simulated.answer,
        serverCommands: _runReads,
        isNextLost: random.nextBool,
      );
      final _OpenedAgon opened = _openAgon(
        buildSimulatedChannel(lostAnswers.deliver),
      );
      final String message = randomAgonMessage(random);

      final Future<ChatMessage?> sending = opened.agon.sendMessage(message);
      await pumpUntilOver(tester, sending);

      final ChatMessage? sent = await sending;
      expect(sent?.text, message);
      expect(opened.agon.chat?.messages.first.text, message);
      expect(simulated.starts, hasLength(1));
      _closeAgon(opened);
      await tester.pump(quietLivePollInterval);
    }
  });

  testWidgets('test_send_message_property_a_closed_app_asks_no_more', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90712);
    for (int i = 0; i < _iterations; i += 1) {
      final SimulatedAgonNode simulated = SimulatedAgonNode(random);
      final LostAnswers lostAnswers = LostAnswers(
        random: random,
        answer: simulated.answer,
        serverCommands: _runReads,
        isNextLost: () => true,
      );
      final _OpenedAgon opened = _openAgon(
        buildSimulatedChannel(lostAnswers.deliver),
      );

      final Future<ChatMessage?> sending = opened.agon.sendMessage(
        randomAgonMessage(random),
      );
      await tester.pump(
        Duration(seconds: random.nextInt(_longestOutageSeconds)),
      );
      _closeAgon(opened);
      await pumpUntilOver(tester, sending);

      expect(await sending, isNull);
    }
  });

  test('test_load_property_late_answers_bring_no_old_chat_back', () async {
    final Random random = seededRandom(90713);
    for (int i = 0; i < _raceIterations; i += 1) {
      final _ChatRace race = _ChatRace(random);
      final int stepCount =
          _fewestRaceSteps + random.nextInt(_raceStepVariety);
      for (int step = 0; step < stepCount; step += 1) {
        await race.takeRandomStep();
      }
      await race.finish();

      final ChatMessage? shown = race.opened.agon.chat?.messages.first;
      expect(shown?.text, race.simulated.chat?['first_message']);
      _closeAgon(race.opened);
    }
  });
}

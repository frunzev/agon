import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/scripted_node_transport.dart';
import 'support/instant_polling_repositories.dart';
import 'support/node_backed_harness.dart';
import 'support/simulated_node_replies.dart' show simulatedOutageMessage;
import 'support/simulated_work_node.dart';

const int _sequenceIterations = 10;
const int _messagesPerRun = 6;
const String _refreshCommandName = 'show_run';
const String _sendCommandName = 'send_chat_message';
const List<String> _refreshFailureTexts = <String>[
  simulatedOutageMessage,
  'the app server answered 503: the app server is busy',
  'run gone-run was not found',
];

final class _RefreshOutage {
  _RefreshOutage({required this.simulated});

  final SimulatedWorkNode simulated;
  String? failureText;

  String answer(String inputJson) {
    final Map<String, Object?> command =
        jsonDecode(inputJson) as Map<String, Object?>;
    final String? plannedFailure = failureText;
    final bool isFailingRefresh =
        plannedFailure != null && command['command'] == _refreshCommandName;
    if (isFailingRefresh) {
      return encodeErrorReply(plannedFailure);
    }
    return simulated.answer(inputJson);
  }
}

typedef _Fixture = ({
  SimulatedWorkNode node,
  _RefreshOutage outage,
  NodeBackedTaskRepository tasks,
  NodeBackedChatRepository chat,
  RunId runId,
});

Future<_Fixture> _openFixtureWithRun(Random random) async {
  final SimulatedWorkNode simulated = SimulatedWorkNode(thisDeviceId: 'me');
  final _RefreshOutage outage = _RefreshOutage(simulated: simulated);
  final WorkspaceRepository workspaces = buildSingleWorkspaceRepository();
  final TaskChatRepositories repositories =
      buildInstantPollingTaskChatRepositories(
        answer: outage.answer,
        workspaces: workspaces,
      );
  final Run run = await startRandomTaskRun(random, repositories.tasks);
  return (
    node: simulated,
    outage: outage,
    tasks: repositories.tasks,
    chat: repositories.chat,
    runId: run.id,
  );
}

void _planRandomRefresh(Random random, _Fixture fixture) {
  fixture.outage.failureText = random.nextBool()
      ? pickOne(random, _refreshFailureTexts)
      : null;
}

String _randomMessageText(Random random) => ' said ${randomText(random)} ';

List<String> _listNodeChatTexts(SimulatedWorkNode simulated, RunId runId) {
  final WireRecord run = simulated.runs[runId.value]!;
  return <String>[
    for (final Object? message in run['chat']! as List<Object?>)
      (message! as WireRecord)['text']! as String,
  ];
}

int _countSends(SimulatedWorkNode simulated) {
  return simulated.receivedCommands
      .where((String name) => name == _sendCommandName)
      .length;
}

List<String> _listShownTexts(_Fixture fixture, RunId runId) {
  final Conversation conversation = fixture.chat.findConversation(runId);
  return <String>[
    for (final ChatMessage message in conversation.messages) message.text,
  ];
}

void main() {
  test(
    'test_send_message_property_failed_refresh_still_returns_the_message',
    () async {
      final Random random = seededRandom(80711);
      for (int i = 0; i < _sequenceIterations; i += 1) {
        final _Fixture fixture = await _openFixtureWithRun(random);

        for (int message = 0; message < _messagesPerRun; message += 1) {
          _planRandomRefresh(random, fixture);
          final String text = _randomMessageText(random);
          final ChatMessage sent = await fixture.chat.sendMessage(
            fixture.runId,
            text,
          );

          expect(sent.author, ChatAuthor.you);
          expect(sent.text, text.trim());
          expect(sent.isError, isFalse);
        }
      }
    },
  );

  test(
    'test_send_message_property_failed_refresh_sends_each_message_once',
    () async {
      final Random random = seededRandom(80712);
      for (int i = 0; i < _sequenceIterations; i += 1) {
        final _Fixture fixture = await _openFixtureWithRun(random);
        final List<String> sentTexts = <String>[];

        for (int message = 0; message < _messagesPerRun; message += 1) {
          _planRandomRefresh(random, fixture);
          final String text = _randomMessageText(random);
          await fixture.chat.sendMessage(fixture.runId, text);
          sentTexts.add(text.trim());

          expect(_listNodeChatTexts(fixture.node, fixture.runId), sentTexts);
          expect(_countSends(fixture.node), sentTexts.length);
        }
      }
    },
  );

  test(
    'test_send_message_property_next_refresh_catches_up_after_a_failure',
    () async {
      final Random random = seededRandom(80713);
      for (int i = 0; i < _sequenceIterations; i += 1) {
        final _Fixture fixture = await _openFixtureWithRun(random);
        final List<String> sentTexts = <String>[];
        final List<String> shownBeforeFailures = _listShownTexts(
          fixture,
          fixture.runId,
        );

        for (int message = 0; message < _messagesPerRun; message += 1) {
          fixture.outage.failureText = pickOne(random, _refreshFailureTexts);
          final String text = _randomMessageText(random);
          await fixture.chat.sendMessage(fixture.runId, text);
          sentTexts.add(text.trim());

          expect(_listShownTexts(fixture, fixture.runId), shownBeforeFailures);
        }

        fixture.outage.failureText = null;
        await fixture.tasks.refreshRun(fixture.runId);
        expect(_listShownTexts(fixture, fixture.runId), sentTexts);
      }
    },
  );
}

import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/bridge/codecs/change_values.dart' as node;
import 'package:agent_orchestration/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/data/rules/turn_choice.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../bridge/support/random_agent_choice_json.dart';
import '../../bridge/support/random_catalog_json.dart';
import '../../support/random_inputs.dart';
import 'support/instant_polling_repositories.dart';
import 'support/node_backed_harness.dart';
import 'support/simulated_agon_node.dart';
import 'support/simulated_catalog_node.dart';
import 'support/simulated_node_replies.dart';
import 'support/unloaded_workspace_repositories.dart';

const int _chatIterations = 10;

final class _AgonRig {
  _AgonRig(Random random)
    : this._over(SimulatedAgonNode(random), buildSingleWorkspaceRepository());

  _AgonRig.withoutWorkspace(Random random)
    : this._over(
        SimulatedAgonNode(random),
        buildUnloadedWorkspaceRepository(
          SimulatedCatalogNode(hasAccount: false).channel,
        ),
      );

  _AgonRig._over(this.simulated, this.workspaces) {
    final TaskChatRepositories repositories =
        buildInstantPollingTaskChatRepositories(
          answer: simulated.answer,
          workspaces: workspaces,
        );
    agon = NodeBackedAgonRepository(
      channel: buildSimulatedChannel(simulated.answer),
      taskRepository: repositories.tasks,
      chatRepository: repositories.chat,
      workspaceRepository: workspaces,
    );
  }

  final SimulatedAgonNode simulated;
  final WorkspaceRepository workspaces;
  late final NodeBackedAgonRepository agon;

  Future<void> close() async {
    simulated.chat = null;
    await agon.load();
    agon.dispose();
  }
}

String _randomMessage(Random random) => 'ask ${randomText(random)}';

void main() {
  test('test_send_message_property_the_first_one_opens_the_chat', () async {
    final Random random = seededRandom(10068);
    for (int i = 0; i < _chatIterations; i += 1) {
      final _AgonRig rig = _AgonRig(random);
      final String message = _randomMessage(random);
      expect(rig.agon.chat, isNull);

      await rig.agon.sendMessage(message);

      final AgonChat chat = rig.agon.chat!;
      expect(chat.messages.first.text, message);
      expect(chat.messages.first.author, ChatAuthor.you);
      await rig.close();
    }
  });

  test('test_send_message_property_later_ones_join_the_same_chat', () async {
    final Random random = seededRandom(10069);
    for (int i = 0; i < _chatIterations; i += 1) {
      final _AgonRig rig = _AgonRig(random);
      final String first = _randomMessage(random);
      final String second = _randomMessage(random);

      await rig.agon.sendMessage(first);
      await rig.agon.sendMessage(second);

      final List<ChatMessage> messages = rig.agon.chat!.messages;
      expect(messages.first.text, first);
      expect(messages.last.text, second.trim());
      await rig.close();
    }
  });

  test('test_send_message_property_a_new_chat_carries_its_choices', () async {
    final Random random = seededRandom(91071);
    for (int i = 0; i < _chatIterations; i += 1) {
      final _AgonRig rig = _AgonRig(random);
      final AgentChoice choice = randomAgentChoice(random);
      final RunnerTarget runner = decodeRunnerTarget(
        randomRunnerTargetJson(random),
      );

      await rig.agon.sendMessage(
        _randomMessage(random),
        choice: choice,
        runnerOfNewChat: runner,
      );

      expect(rig.simulated.starts.single['choice'], encodeAgentChoice(choice));
      final AgonChat chat = rig.agon.chat!;
      expect(
        chat.choice,
        findTurnChoice(stepChoice: choice, messages: chat.messages),
      );
      expect(chat.runsOn, runner);
      await rig.close();
    }
  });

  test('test_send_message_property_only_a_changed_choice_is_sent', () async {
    final Random random = seededRandom(91072);
    for (int i = 0; i < _chatIterations; i += 1) {
      final _AgonRig rig = _AgonRig(random);
      final AgentChoice first = randomAgentChoice(random);
      final AgentChoice next = randomChoiceOf(random, first.agent);
      await rig.agon.sendMessage(_randomMessage(random), choice: first);

      await rig.agon.sendMessage(_randomMessage(random), choice: next);

      final ChatMessage sent = rig.agon.chat!.messages.last;
      expect(sent.choice, next == first ? null : next);
      expect(rig.agon.chat!.choice, next);
      await rig.close();
    }
  });

  test('test_stop_property_ends_only_an_open_chat', () async {
    final Random random = seededRandom(91073);
    for (int i = 0; i < _chatIterations; i += 1) {
      final _AgonRig rig = _AgonRig(random);
      await expectLater(rig.agon.stop(), throwsA(isA<PeopleFacingRefusal>()));
      await rig.agon.sendMessage(_randomMessage(random));

      if (rig.agon.chat!.turn == AgonTurn.working) {
        await rig.agon.stop();
        expect(rig.agon.chat!.turn, isNot(AgonTurn.working));
      }

      rig.agon.leaveChat();
      await expectLater(rig.agon.stop(), throwsA(isA<PeopleFacingRefusal>()));
      await rig.close();
    }
  });

  test('test_leave_chat_property_the_next_message_opens_a_new_one', () async {
    final Random random = seededRandom(10070);
    for (int i = 0; i < _chatIterations; i += 1) {
      final _AgonRig rig = _AgonRig(random);
      final String second = _randomMessage(random);
      await rig.agon.sendMessage(_randomMessage(random));

      rig.agon.leaveChat();
      expect(rig.agon.chat, isNull);
      await rig.agon.load();
      expect(rig.agon.chat, isNull);
      await rig.agon.sendMessage(second);

      expect(rig.agon.chat!.messages.first.text, second);
      await rig.close();
    }
  });

  test('test_apply_change_property_only_task_changes_find_the_chat', () async {
    final Random random = seededRandom(10071);
    for (int i = 0; i < _chatIterations; i += 1) {
      final _AgonRig rig = _AgonRig(random);
      final String message = _randomMessage(random);
      rig.simulated.startChat(message);
      final node.ChangeArea area = pickOne(random, node.ChangeArea.values);

      await rig.agon.applyChange(node.AreaChanged(area: area));

      final bool isFound = area == node.ChangeArea.tasks;
      expect(rig.agon.chat?.messages.first.text, isFound ? message : null);
      await rig.close();
    }
  });

  test('test_load_property_a_workspace_change_finds_its_chat', () async {
    final Random random = seededRandom(10072);
    for (int i = 0; i < _chatIterations; i += 1) {
      final _AgonRig rig = _AgonRig(random);
      final String message = _randomMessage(random);
      rig.simulated.startChat(message);

      await rig.workspaces.switchWorkspace(
        rig.workspaces.currentWorkspace().id,
      );
      await waitUntilLivePollingReaches(() => rig.agon.chat != null);

      expect(rig.agon.chat!.messages.first.text, message);
      await rig.close();
    }
  });

  test('test_load_property_finds_no_chat_without_a_workspace', () async {
    final Random random = seededRandom(10074);
    for (int i = 0; i < _chatIterations; i += 1) {
      final _AgonRig rig = _AgonRig.withoutWorkspace(random);
      rig.simulated.startChat(_randomMessage(random));

      await rig.agon.load();

      expect(rig.agon.chat, isNull);
      await rig.close();
    }
  });

  test('test_look_up_property_returns_what_the_node_says', () async {
    final Random random = seededRandom(10073);
    final _AgonRig rig = _AgonRig(random);
    for (int i = 0; i < _chatIterations; i += 1) {
      final Map<String, Object?> arguments = <String, Object?>{
        'asked': randomText(random),
      };

      final Object? reply = await rig.agon.lookUp(
        AgonAction(name: 'list_devices', arguments: arguments),
      );

      expect(reply, rig.simulated.lookUps.length);
      expect(rig.simulated.lookUps.last['asked'], arguments['asked']);
    }
    await rig.close();
  });
}

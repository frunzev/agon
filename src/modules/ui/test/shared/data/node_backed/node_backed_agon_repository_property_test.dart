import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/turn_choice.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_agent_choice_json.dart';
import '../../bridge/support/random_catalog_json.dart';
import 'support/agon_repository_rig.dart';
import 'support/instant_polling_repositories.dart';

const int _chatIterations = 10;

void main() {
  test('test_send_message_property_the_first_one_opens_the_chat', () async {
    final Random random = seededRandom(10068);
    for (int i = 0; i < _chatIterations; i += 1) {
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final String message = randomAgonMessage(random);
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
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final String first = randomAgonMessage(random);
      final String second = randomAgonMessage(random);

      await rig.agon.sendMessage(first);
      await rig.agon.sendMessage(second);

      final List<ChatMessage> messages = rig.agon.chat!.messages;
      expect(messages.first.text, first);
      expect(messages.last.text, second);
      await rig.close();
    }
  });

  test('test_send_message_property_gives_back_what_the_chat_shows', () async {
    final Random random = seededRandom(2747007);
    for (int i = 0; i < _chatIterations; i += 1) {
      final AgonRepositoryRig rig = AgonRepositoryRig(random);

      final ChatMessage? first = await rig.agon.sendMessage(
        randomAgonMessage(random),
      );
      final ChatMessage? later = await rig.agon.sendMessage(
        randomAgonMessage(random),
      );

      final List<ChatMessage> messages = rig.agon.chat!.messages;
      expect(messages.first.at, first!.at);
      expect(messages.first.text, first.text);
      expect(messages.last.at, later!.at);
      expect(messages.last.text, later.text);
      await rig.close();
    }
  });

  test('test_refresh_chat_property_shows_what_another_device_wrote', () async {
    final Random random = seededRandom(2747008);
    for (int i = 0; i < _chatIterations; i += 1) {
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final String writtenOnPhone = randomAgonMessage(random);
      await rig.agon.refreshChat();
      expect(rig.agon.chat, isNull);
      await rig.agon.sendMessage(randomAgonMessage(random));
      rig.simulated.answer(
        jsonEncode(<String, Object?>{
          'command': 'send_chat_message',
          'workspace_id': rig.simulated.chat!['workspace_id'],
          'run_id': rig.simulated.chat!['run_id'],
          'text': writtenOnPhone,
        }),
      );

      await rig.agon.refreshChat();

      expect(rig.agon.chat!.messages.last.text, writtenOnPhone);
      await rig.close();
    }
  });

  test('test_send_message_property_a_new_chat_carries_its_choices', () async {
    final Random random = seededRandom(91071);
    for (int i = 0; i < _chatIterations; i += 1) {
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final AgentChoice choice = randomAgentChoice(random);
      final RunnerTarget runner = decodeRunnerTarget(
        randomRunnerTargetJson(random),
      );

      await rig.agon.sendMessage(
        randomAgonMessage(random),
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
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final AgentChoice first = randomAgentChoice(random);
      final AgentChoice next = randomChoiceOf(random, first.agent);
      await rig.agon.sendMessage(randomAgonMessage(random), choice: first);

      await rig.agon.sendMessage(randomAgonMessage(random), choice: next);

      final ChatMessage sent = rig.agon.chat!.messages.last;
      expect(sent.choice, next == first ? null : next);
      expect(rig.agon.chat!.choice, next);
      await rig.close();
    }
  });

  test('test_stop_property_ends_only_an_open_chat', () async {
    final Random random = seededRandom(91073);
    for (int i = 0; i < _chatIterations; i += 1) {
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      await expectLater(rig.agon.stop(), throwsA(isA<PeopleFacingRefusal>()));
      await rig.agon.sendMessage(randomAgonMessage(random));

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
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final String second = randomAgonMessage(random);
      await rig.agon.sendMessage(randomAgonMessage(random));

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
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final String message = randomAgonMessage(random);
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
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final String message = randomAgonMessage(random);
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
      final AgonRepositoryRig rig = AgonRepositoryRig.withoutWorkspace(random);
      rig.simulated.startChat(randomAgonMessage(random));

      await rig.agon.load();

      expect(rig.agon.chat, isNull);
      await rig.close();
    }
  });

  test('test_look_up_property_returns_what_the_node_says', () async {
    final Random random = seededRandom(10073);
    final AgonRepositoryRig rig = AgonRepositoryRig(random);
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

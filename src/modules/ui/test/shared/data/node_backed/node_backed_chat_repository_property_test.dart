import 'dart:convert';
import 'dart:math';
import 'dart:typed_data';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/run_conversation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/attached_file_samples.dart';
import '../../../support/random_inputs.dart';
import '../../bridge/support/random_file_json.dart';
import '../../bridge/support/random_run_json.dart';
import 'support/chat_repository_rig.dart';

void _expectConversationOf(Conversation conversation, Run run) {
  final Conversation expected = buildConversationFromRun(run);
  expect(conversation.messages, expected.messages);
  expect(conversation.linkLostAt, expected.linkLostAt);
  expect(conversation.agentActivity, expected.agentActivity);
}

RunId _pickStoredRunId(Random random, ChatRig fixture) {
  return pickOne(random, fixture.runSource.runs.keys.toList());
}

void main() {
  test(
    'test_node_backed_chat_repository_constructor_property_reads_its_source',
    () {
      final Random random = seededRandom(76601);
      for (int i = 0; i < propertyIterations; i += 1) {
        final ChatRig fixture = buildChatRig(random);

        for (final Run run in fixture.runSource.runs.values) {
          _expectConversationOf(fixture.chat.findConversation(run.id), run);
        }
        expect(fixture.node.commands, isEmpty);
      }
    },
  );

  test(
    'test_node_backed_chat_repository_constructor_property_sends_to_the_run',
    () async {
      final Random random = seededRandom(76602);
      for (int i = 0; i < propertyIterations; i += 1) {
        final ChatRig fixture = buildChatRig(random);
        final List<Workspace> workspaces = fixture.workspaces.listWorkspaces();
        await fixture.workspaces.switchWorkspace(
          pickOne(random, workspaces).id,
        );
        final RunId runId = _pickStoredRunId(random, fixture);

        await fixture.chat.sendMessage(runId, 'hello ${randomText(random)}');

        final JsonObject sent = fixture.node.commands.single;
        expect(sent['command'], 'send_chat_message');
        expect(sent['workspace_id'], fixture.runWorkspaceId.value);
        expect(sent['run_id'], runId.value);
        expect(fixture.runSource.refreshedRunIds, <RunId>[runId]);
      }
    },
  );

  test(
    'test_node_backed_chat_repository_constructor_property_isolates_sources',
    () async {
      final Random random = seededRandom(76603);
      for (int i = 0; i < propertyIterations; i += 1) {
        final ChatRig first = buildChatRig(random);
        final ChatRig second = buildChatRig(random);
        final RunId runId = first.runSource.runs.keys.first;

        await first.chat.sendMessage(runId, 'only here');

        expect(first.node.commands.length, 1);
        expect(second.node.commands, isEmpty);
        expect(second.runSource.refreshedRunIds, isEmpty);
      }
    },
  );

  test('test_find_conversation_property_follows_the_newest_run', () {
    final Random random = seededRandom(76604);
    for (int i = 0; i < propertyIterations; i += 1) {
      final ChatRig fixture = buildChatRig(random);
      final RunId runId = _pickStoredRunId(random, fixture);
      final Map<String, Object?> newestJson = <String, Object?>{
        ...randomRunJson(random),
        'id': runId.value,
      };
      final Run newest = node.decodeRun(newestJson);

      fixture.chat.findConversation(runId);
      fixture.runSource.storeRun(newest);

      _expectConversationOf(fixture.chat.findConversation(runId), newest);
    }
  });

  test('test_find_conversation_property_is_stable_without_changes', () {
    final Random random = seededRandom(76605);
    for (int i = 0; i < propertyIterations; i += 1) {
      final ChatRig fixture = buildChatRig(random);
      final RunId runId = _pickStoredRunId(random, fixture);

      final Conversation first = fixture.chat.findConversation(runId);
      final Conversation second = fixture.chat.findConversation(runId);

      expect(second.messages, first.messages);
      expect(second.agentActivity, first.agentActivity);
    }
  });

  test('test_attach_file_property_returns_the_file_the_node_kept', () async {
    final Random random = seededRandom(76612);
    for (int i = 0; i < propertyIterations; i += 1) {
      final ChatRig fixture = buildChatRig(random);
      final String path = '~/${randomText(random)}.png';
      final AttachedFile kept = AttachedFile(
        id: buildAttachedFileId(i),
        name: randomText(random),
      );
      fixture.node.plannedReply = <String, Object?>{
        'id': kept.id,
        'name': kept.name,
      };

      final AttachedFile attached = await fixture.chat.attachFile(
        _pickStoredRunId(random, fixture),
        path,
      );

      expect(attached, kept);
      expect(attached.hashCode, kept.hashCode);
      expect(fixture.node.commands.single, <String, Object?>{
        'command': 'attach_file',
        'workspace_id': fixture.runWorkspaceId.value,
        'path': path,
      });
    }
  });

  test('test_read_picture_property_gives_only_what_is_a_picture', () async {
    final Random random = seededRandom(76613);
    for (int i = 0; i < propertyIterations; i += 1) {
      final ChatRig fixture = buildChatRig(random);
      final AttachedFile file = AttachedFile(
        id: buildAttachedFileId(i),
        name: randomText(random),
      );
      final JsonObject preview = randomFilePreviewJson(random);
      fixture.node.plannedReply = preview;

      final Future<Uint8List> reading = fixture.chat.readPicture(
        _pickStoredRunId(random, fixture),
        file,
      );

      final Object? content = preview['base64_content'];
      if (content == null) {
        await expectLater(reading, throwsA(isA<PeopleFacingRefusal>()));
      } else {
        expect(base64Encode(await reading), content);
      }
      expect(fixture.node.commands.single, <String, Object?>{
        'command': 'read_attached_picture',
        'workspace_id': fixture.runWorkspaceId.value,
        'file_id': file.id,
      });
    }
  });
}

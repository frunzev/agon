import 'dart:typed_data';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_chat_view.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/theme/app_theme.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';

final class FixedChatAgon extends ChangeNotifier implements AgonRepository {
  FixedChatAgon(this.chat);

  @override
  final AgonChat? chat;

  @override
  Future<void> stop() => throw UnimplementedError();

  @override
  void leaveChat() => throw UnimplementedError();

  @override
  Future<Object?> lookUp(AgonAction action) => throw UnimplementedError();

  @override
  Future<AttachedFile> attachFile(String path) => throw UnimplementedError();

  @override
  Future<Uint8List> readPicture(AttachedFile file) {
    throw UnimplementedError();
  }

  @override
  Future<void> openWorkspace(WorkspaceId workspaceId) {
    throw UnimplementedError();
  }

  @override
  Future<void> refreshChat() => throw UnimplementedError();

  @override
  Future<ChatMessage?> sendMessage(
    String text, {
    AgentChoice? choice,
    RunnerTarget? runnerOfNewChat,
  }) => throw UnimplementedError();
}

ChatMessage writeAgonChatMessage(ChatAuthor author, String text) {
  return ChatMessage(
    at: DateTime.utc(2026),
    author: author,
    text: text,
    isError: false,
    waitingToSend: false,
  );
}

Future<List<AgonItem>> pumpAgonChat(
  WidgetTester tester,
  AgonTurn turn,
  List<ChatMessage> messages, {
  String? problem,
}) async {
  final AppDependencies dependencies = replaceRepositories(
    buildGalleryDependencies(),
    agonRepository: FixedChatAgon(
      AgonChat(messages: messages, turn: turn, problem: problem),
    ),
  );
  final List<AgonItem> openedItems = <AgonItem>[];
  await tester.pumpWidget(
    MaterialApp(
      theme: buildLightAppTheme(),
      home: Material(
        child: AgonChatView(
          dependencies: dependencies,
          onItemOpened: openedItems.add,
          onIdeaChosen: (String _) {},
        ),
      ),
    ),
  );
  await tester.pump();
  return openedItems;
}

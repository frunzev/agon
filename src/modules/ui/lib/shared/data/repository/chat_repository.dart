import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter/foundation.dart';

abstract interface class ChatRepository implements Listenable {
  Conversation findConversation(RunId runId);

  Future<ChatMessage> sendMessage(
    RunId runId,
    String text, {
    AgentChoice? choice,
    String? forStep,
  });

  Future<AttachedFile> attachFile(RunId runId, String path);

  Future<Uint8List> readPicture(RunId runId, AttachedFile file);
}

import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/attached_file.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';

abstract interface class ChatRepository implements Listenable {
  Conversation findConversation(RunId runId);

  Future<ChatMessage> sendMessage(
    RunId runId,
    String text, {
    AgentChoice? choice,
  });

  Future<AttachedFile> attachFile(RunId runId, String path);

  Future<Uint8List> readPicture(RunId runId, AttachedFile file);
}

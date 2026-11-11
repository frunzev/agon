import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:flutter/foundation.dart';

abstract interface class ChatRepository implements Listenable {
  Conversation findConversation(RunId runId);

  Future<ChatMessage> sendMessage(RunId runId, String text);
}

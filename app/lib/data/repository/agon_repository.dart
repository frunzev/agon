import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';

abstract interface class AgonRepository implements Listenable {
  AgonChat? get chat;

  Future<void> sendMessage(String text);

  void leaveChat();

  Future<Object?> lookUp(AgonAction action);
}

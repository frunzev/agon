import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/data/server_waiting.dart';
import 'package:flutter/foundation.dart';

Future<ChatMessage?> sendNoteOnce(
  AgonRepository agon, {
  required ValueGetter<String> writeNote,
  required ChatMessage? after,
  required ValueGetter<bool> isUnwanted,
}) {
  return askUntilServerAnswers<ChatMessage?>(() async {
    await agon.refreshChat();
    if (isUnwanted()) {
      return null;
    }

    final String note = writeNote();
    return agon.chat?.findLaterMessage(note, after: after) ??
        await agon.sendMessage(note);
  }, isUnwanted: isUnwanted);
}

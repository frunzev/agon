import 'dart:convert';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/agon_progress_store.dart';
import 'package:agent_orchestration/shared/data/models/agon_progress.dart';
import 'package:shared_preferences/shared_preferences.dart';

const String _progressKey = 'agon_progress';
const String _askedAtField = 'asked_at';
const String _doneItemIdsField = 'done_item_ids';

final class SharedPreferencesAgonProgressStore implements AgonProgressStore {
  const SharedPreferencesAgonProgressStore();

  @override
  Future<AgonProgress?> readProgress() async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    final String? storedProgress = preferences.getString(_progressKey);
    if (storedProgress == null) {
      return null;
    }

    final JsonObject fields = decodeObject(jsonDecode(storedProgress));
    return AgonProgress(
      askedAt: readField(fields, _askedAtField, decodeMoment),
      doneItemIds: readListField(fields, _doneItemIdsField, _decodeItemId),
    );
  }

  @override
  Future<bool> saveProgress(AgonProgress progress) async {
    final SharedPreferences preferences =
        await SharedPreferences.getInstance();
    final JsonObject fields = <String, Object?>{
      _askedAtField: encodeMoment(progress.askedAt),
      _doneItemIdsField: progress.doneItemIds,
    };
    return await preferences.setString(_progressKey, jsonEncode(fields));
  }
}

String? _decodeItemId(Object? json) {
  if (json == null) {
    return null;
  }
  return decodeText(json);
}

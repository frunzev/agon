import 'dart:convert';
import 'dart:io';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/agon_progress_store.dart';
import 'package:agent_orchestration/shared/data/models/agon_progress.dart';

const String _askedAtField = 'asked_at';
const String _doneItemIdsField = 'done_item_ids';

final class FileAgonProgressStore implements AgonProgressStore {
  const FileAgonProgressStore(this.record);

  final File record;

  @override
  Future<AgonProgress?> readProgress() async {
    if (!record.existsSync()) {
      return null;
    }

    final JsonObject fields = decodeObject(
      jsonDecode(record.readAsStringSync()),
    );
    return AgonProgress(
      askedAt: readField(fields, _askedAtField, decodeMoment),
      doneItemIds: readListField(fields, _doneItemIdsField, _decodeItemId),
    );
  }

  @override
  Future<bool> saveProgress(AgonProgress progress) async {
    final JsonObject fields = <String, Object?>{
      _askedAtField: encodeMoment(progress.askedAt),
      _doneItemIdsField: progress.doneItemIds,
    };
    record.writeAsStringSync(jsonEncode(fields));
    return true;
  }
}

String? _decodeItemId(Object? itemId) {
  return itemId == null ? null : decodeText(itemId);
}

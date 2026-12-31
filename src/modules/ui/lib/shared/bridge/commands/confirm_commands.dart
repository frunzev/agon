import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/unconfirmed_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';

final class ListUnconfirmedCommand
    implements NodeCommand<List<UnconfirmedItem>> {
  const ListUnconfirmedCommand();

  @override
  String get name => 'list_unconfirmed';

  @override
  JsonObject get arguments => noArguments;

  @override
  List<UnconfirmedItem> decodeReply(Object? okValue) {
    return decodeList(okValue, UnconfirmedItem.fromJson);
  }
}

final class ConfirmItemCommand implements NodeCommand<void> {
  const ConfirmItemCommand({
    required this.kind,
    required this.itemId,
    required this.fingerprint,
  });

  final UnconfirmedKind kind;
  final String itemId;
  final String fingerprint;

  @override
  String get name => 'confirm_item';

  @override
  JsonObject get arguments {
    return <String, Object?>{
      'kind': kind.wireName,
      'item_id': itemId,
      'fingerprint': fingerprint,
    };
  }

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}

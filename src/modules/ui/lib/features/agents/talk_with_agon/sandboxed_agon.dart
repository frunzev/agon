import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';

const String hiddenFolderText = 'a folder on a computer';
const Set<String> hiddenComputerFields = <String>{
  'machine_fingerprint',
  'peer_address',
};

bool reachesComputer(AgonCommand command, JsonObject arguments) {
  return switch (command) {
    LookAtScreenCommand() || UseComputerCommand() => true,
    ChangeCommand(:final bool touchesComputer) => touchesComputer,
    WriteItemCommand(:final AgonItemKind kind) =>
      kind == AgonItemKind.project && _namesLocalFolder(arguments),
    _ => false,
  };
}

Object? hideComputerFacts(Object? reply) {
  return switch (reply) {
    final Map<Object?, Object?> fields => <String, Object?>{
      for (final MapEntry<Object?, Object?> field in fields.entries)
        if (!hiddenComputerFields.contains(field.key))
          '${field.key}': hideComputerFacts(field.value),
    },
    final List<Object?> items => <Object?>[
      for (final Object? item in items) hideComputerFacts(item),
    ],
    final String text when _isLocalFolder(text) => hiddenFolderText,
    _ => reply,
  };
}

bool _namesLocalFolder(Object? argument) {
  return switch (argument) {
    final Map<Object?, Object?> fields => fields.values.any(_namesLocalFolder),
    final List<Object?> items => items.any(_namesLocalFolder),
    final String text => _isLocalFolder(text),
    _ => false,
  };
}

bool _isLocalFolder(String text) {
  return text.trimLeft().startsWith(localAddressPrefix);
}

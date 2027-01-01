import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/folder_hiding.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';

const String hiddenFolderProblem =
    'This text names $hiddenFolderText, and only the user can change it';
const Set<String> hiddenComputerFields = <String>{
  'machine_fingerprint',
  'peer_address',
};
const Set<String> _writtenFields = <String>{
  'answer',
  'branch',
  'choice',
  'choices',
  'condition',
  'default_branch',
  'details',
  'file',
  'guide',
  'instruction',
  'instructions',
  'loop_source',
  'name',
  'outcome',
  'question',
  'replaced_instructions',
  'result',
  'summary',
  'task',
  'text',
  'title',
};

bool isAgonKeptAway(AppDependencies dependencies) {
  return !isSandboxOff(dependencies.runnerRepository.findThisDeviceOffers());
}

bool reachesComputer(AgonCommand command, JsonObject arguments) {
  return switch (command) {
    LookAtScreenCommand() || UseComputerCommand() => true,
    ChangeCommand(:final bool touchesComputer) => touchesComputer,
    WriteItemCommand(:final AgonItemKind kind) =>
      kind == AgonItemKind.project && _holdsText(arguments, _isLocalFolder),
    _ => false,
  };
}

bool namesHiddenFolder(JsonObject arguments) {
  return _holdsText(
    arguments,
    (String text) => text.contains(hiddenFolderText),
  );
}

Object? hideComputerFacts(
  Object? facts, {
  TextOrigin origin = TextOrigin.machine,
}) {
  return switch (facts) {
    final Map<Object?, Object?> fields => <String, Object?>{
      for (final MapEntry<Object?, Object?> field in fields.entries)
        if (!hiddenComputerFields.contains(field.key))
          '${field.key}': hideComputerFacts(
            field.value,
            origin: _writtenFields.contains(field.key)
                ? TextOrigin.person
                : TextOrigin.machine,
          ),
    },
    final List<Object?> items => <Object?>[
      for (final Object? item in items)
        hideComputerFacts(item, origin: origin),
    ],
    final String text => hideFolders(text, origin),
    _ => facts,
  };
}

AgonResult hideResultFacts(AgonResult result) {
  final AgonItem? item = result.item;
  final String? problem = result.problem;
  return AgonResult(
    command: hideFolders(result.command, TextOrigin.machine),
    item: item == null
        ? null
        : AgonItem(
            kind: item.kind,
            id: item.id,
            title: hideFolders(item.title, TextOrigin.person),
          ),
    reply: hideComputerFacts(result.reply),
    problem: problem == null ? null : hideFolders(problem, TextOrigin.machine),
    picture: result.picture,
  );
}

TaskAnswerNote hideAnswerFacts(TaskAnswerNote note) {
  return TaskAnswerNote(
    taskTitle: hideFolders(note.taskTitle, TextOrigin.person),
    answer: hideFolders(note.answer, TextOrigin.person),
  );
}

bool _holdsText(Object? argument, bool Function(String text) isMeant) {
  return switch (argument) {
    final Map<Object?, Object?> fields => fields.values.any(
      (Object? value) => _holdsText(value, isMeant),
    ),
    final List<Object?> items => items.any(
      (Object? item) => _holdsText(item, isMeant),
    ),
    final String text => isMeant(text),
    _ => false,
  };
}

bool _isLocalFolder(String text) {
  return text.trimLeft().startsWith(localAddressPrefix);
}

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command_list.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:flutter_test/flutter_test.dart';

const Duration _oneStep = Duration(milliseconds: 100);
const int _mostSteps = 400;

String nameIdField(AgonItemKind kind) {
  return switch (kind) {
    AgonItemKind.task || AgonItemKind.job => 'task_id',
    AgonItemKind.project ||
    AgonItemKind.workflow ||
    AgonItemKind.skill ||
    AgonItemKind.rule => '${kind.wireName}_id',
  };
}

String nameChangeCommand(AgonItemKind kind) {
  return switch (kind) {
    AgonItemKind.project => 'create_repository',
    AgonItemKind.workflow => 'save_workflow',
    AgonItemKind.task ||
    AgonItemKind.job ||
    AgonItemKind.skill ||
    AgonItemKind.rule => 'update_${kind.wireName}',
  };
}

JsonObject buildItemChange(AgonItem item, JsonObject fields) {
  if (item.kind == AgonItemKind.workflow) {
    return <String, Object?>{
      'workflow': <String, Object?>{...fields, 'id': item.id},
    };
  }
  return <String, Object?>{...fields, nameIdField(item.kind): item.id};
}

Future<String> writeAsAgon(
  String commandName,
  AppDependencies dependencies,
  JsonObject arguments,
) {
  final AgonCommand? command = agonCommands[commandName];
  return (command! as WriteItemCommand).write(dependencies, arguments);
}

Future<void> removeAsAgon(
  AgonItemKind kind,
  AppDependencies dependencies,
  JsonObject arguments,
) {
  final AgonCommand? command = agonCommands['delete_${kind.wireName}'];
  return (command! as RemoveItemCommand).remove(dependencies, arguments);
}

Future<JsonObject?> changeAsAgon(
  String commandName,
  AppDependencies dependencies,
  JsonObject arguments,
) {
  final AgonCommand? command = agonCommands[commandName];
  return (command! as ChangeCommand).change(dependencies, arguments);
}

Future<Result> finishWhilePumping<Result>(
  WidgetTester tester,
  Future<Result> work,
) async {
  bool isFinished = false;
  final Future<void> watching = work.then<void>(
    (Result _) => isFinished = true,
    onError: (Object _) => isFinished = true,
  );
  for (int step = 0; step < _mostSteps && !isFinished; step += 1) {
    await tester.pump(_oneStep);
  }
  await watching;
  return await work;
}

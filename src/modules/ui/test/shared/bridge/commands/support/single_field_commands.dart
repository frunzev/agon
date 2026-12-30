import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';

import 'modelled_command_properties.dart';

ModelledCommand
modelSingleFieldCommand<Command extends NodeCommand<Object?>, Field>({
  required String wireField,
  required String wireText,
  required Field givenField,
  required Command Function(Field field) construct,
  required Field Function(Command command) readField,
}) {
  final Command command = construct(givenField);
  return (
    command: command,
    givenFields: <Object?>[givenField],
    keptFields: <Object?>[readField(command)],
    expectedArguments: <String, Object?>{wireField: wireText},
  );
}

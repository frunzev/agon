import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/project_commands.dart';

import '../../support/hostile_texts.dart';
import 'modelled_command_properties.dart';
import 'single_field_commands.dart';

const List<ModelledCommandRow> localFolderCommandRows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'check_local_folder_command',
    commandName: 'check_local_folder',
    build: _buildCheckLocalFolder,
  ),
  ModelledCommandRow(
    typeName: 'create_local_folder_command',
    commandName: 'create_local_folder',
    build: _buildCreateLocalFolder,
  ),
];

ModelledCommand _buildCheckLocalFolder(Random random) {
  final String path = randomHostileText(random);
  return modelSingleFieldCommand<CheckLocalFolderCommand, String>(
    wireField: 'path',
    wireText: path,
    givenField: path,
    construct: (String path) => CheckLocalFolderCommand(path: path),
    readField: (CheckLocalFolderCommand command) => command.path,
  );
}

ModelledCommand _buildCreateLocalFolder(Random random) {
  final String parent = randomHostileText(random);
  final String folderName = randomHostileText(random);
  final CreateLocalFolderCommand command = CreateLocalFolderCommand(
    parent: parent,
    folderName: folderName,
  );
  return (
    command: command,
    givenFields: <Object?>[parent, folderName],
    keptFields: <Object?>[command.parent, command.folderName],
    expectedArguments: <String, Object?>{'parent': parent, 'name': folderName},
  );
}

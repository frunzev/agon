import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';

import 'node_json_primitives.dart';
import 'random_catalog_json.dart';

typedef RandomJsonElement = Object? Function(Random random);

typedef DecodedWorkspaceList = ({
  List<Object?> workspacesJson,
  List<Workspace> workspaces,
});

List<Object?> randomTextsWithOneBadElement(
  Random random, {
  required RandomJsonElement randomBadElement,
}) {
  final List<Object?> texts = List<Object?>.of(randomTexts(random));
  final int badIndex = random.nextInt(texts.length + 1);
  texts.insert(badIndex, randomBadElement(random));
  return texts;
}

DecodedWorkspaceList decodeRandomWorkspaceList(Random random) {
  final List<Object?> workspacesJson = randomListOf(
    random,
    randomWorkspaceJson,
  );
  final List<Workspace> workspaces = decodeList(
    workspacesJson,
    Workspace.fromJson,
  );
  return (workspacesJson: workspacesJson, workspaces: workspaces);
}

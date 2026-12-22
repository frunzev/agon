import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/workspace_values.dart';

import '../../support/random_catalog_json.dart';
import '../../support/wire_encoded_scopes.dart';
import 'codec_rows.dart';

const List<ConstructorRow> workspaceConstructorRows = <ConstructorRow>[
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'repository',
      buildJson: randomRepositoryJson,
      decode: Repository.fromJson,
    ),
    rebuild: _rebuildRepository,
  ),
];

const List<EncodableRow> workspaceEncodableRows = <EncodableRow>[
  EncodableRow(
    typeName: 'workspace_scope',
    buildJson: randomWorkspaceScopeJson,
    decode: decodeWireEncodedWorkspaceScope,
  ),
  EncodableRow(
    typeName: 'all_workspaces',
    buildJson: randomAllWorkspacesJson,
    decode: decodeWireEncodedWorkspaceScope,
  ),
  EncodableRow(
    typeName: 'only_workspaces',
    buildJson: randomOnlyWorkspacesJson,
    decode: decodeWireEncodedWorkspaceScope,
  ),
  EncodableRow(
    typeName: 'project_scope',
    buildJson: randomProjectScopeJson,
    decode: decodeWireEncodedProjectScope,
  ),
  EncodableRow(
    typeName: 'all_projects',
    buildJson: randomAllProjectsJson,
    decode: decodeWireEncodedProjectScope,
  ),
  EncodableRow(
    typeName: 'only_projects',
    buildJson: randomOnlyProjectsJson,
    decode: decodeWireEncodedProjectScope,
  ),
  EncodableRow(
    typeName: 'scope',
    buildJson: randomScopeJson,
    decode: decodeWireEncodedScope,
  ),
  EncodableRow(
    typeName: 'workspace',
    buildJson: randomWorkspaceJson,
    decode: Workspace.fromJson,
  ),
  EncodableRow(
    typeName: 'project',
    buildJson: randomProjectJson,
    decode: Project.fromJson,
  ),
];

Object? randomAllWorkspacesJson(Random random) {
  return randomJsonOfKind<AllWorkspaces>(
    random: random,
    buildJson: randomWorkspaceScopeJson,
    decode: decodeWorkspaceScope,
  );
}

Object? randomOnlyWorkspacesJson(Random random) {
  return randomJsonOfKind<OnlyWorkspaces>(
    random: random,
    buildJson: randomWorkspaceScopeJson,
    decode: decodeWorkspaceScope,
  );
}

Object? randomAllProjectsJson(Random random) {
  return randomJsonOfKind<AllProjects>(
    random: random,
    buildJson: randomProjectScopeJson,
    decode: decodeProjectScope,
  );
}

Object? randomOnlyProjectsJson(Random random) {
  return randomJsonOfKind<OnlyProjects>(
    random: random,
    buildJson: randomProjectScopeJson,
    decode: decodeProjectScope,
  );
}

JsonEncodable _rebuildRepository(JsonEncodable value) {
  final Repository repository = value as Repository;
  return Repository(
    address: repository.address,
    defaultBranch: repository.defaultBranch,
    agentAccess: repository.agentAccess,
  );
}

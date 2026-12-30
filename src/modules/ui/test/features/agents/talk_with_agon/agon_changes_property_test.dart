import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import 'support/agon_command_runs.dart';

const String _parentFolder = '/projects';

void main() {
  test('test_create_local_folder_property_can_be_checked_after', () async {
    final Random random = seededRandom(90211);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = 'folder-$i-${random.nextInt(1000)}';
      final JsonObject? created = await changeAsAgon(
        'create_local_folder',
        dependencies,
        <String, Object?>{'parent': _parentFolder, 'name': name},
      );
      final JsonObject? checked = await changeAsAgon(
        'check_local_folder',
        dependencies,
        <String, Object?>{'path': '$_parentFolder/$name'},
      );

      expect(created!['address'], endsWith(name));
      expect(checked!['address'], created['address']);
      expect(checked['default_branch'], created['default_branch']);
      expect(checked['has_started_git'], isFalse);
    }
  });

  test('test_create_workspace_property_deleting_it_undoes_it', () async {
    final Random random = seededRandom(90212);
    final AppDependencies dependencies = buildGalleryDependencies();
    List<WorkspaceId> listIds() {
      return dependencies.workspaceRepository
          .listWorkspaces()
          .map((Workspace workspace) => workspace.id)
          .toList();
    }

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WorkspaceId> before = listIds();
      final JsonObject? created = await changeAsAgon(
        'create_workspace',
        dependencies,
        <String, Object?>{'name': 'team-$i-${random.nextInt(1000)}'},
      );
      final String createdId = created!['id']! as String;
      expect(listIds(), contains(WorkspaceId(createdId)));

      final JsonObject? reply = await changeAsAgon(
        'delete_workspace',
        dependencies,
        <String, Object?>{'workspace_id': createdId},
      );
      expect(reply, isNull);
      expect(listIds(), before);
    }
  });

  test('test_rename_workspace_property_only_the_name_changes', () async {
    final Random random = seededRandom(90214);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workspace before = dependencies.workspaceRepository
          .currentWorkspace();
      final String name = 'renamed-$i-${random.nextInt(1000)}';

      final JsonObject? reply = await changeAsAgon(
        'rename_workspace',
        dependencies,
        <String, Object?>{'workspace_id': before.id.value, 'name': name},
      );

      final Workspace after = dependencies.workspaceRepository
          .currentWorkspace();
      expect(reply, isNull);
      expect(after.id, before.id);
      expect(after.name, name);
      expect(after.protectedFiles, before.protectedFiles);
      expect(after.approvalPolicy, before.approvalPolicy);
    }
  });

  test('test_change_approval_policy_property_saves_the_policy', () async {
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final ApprovalPolicy policy in ApprovalPolicy.values) {
      await changeAsAgon(
        'change_workspace_approval_policy',
        dependencies,
        <String, Object?>{
          'workspace_id': dependencies.workspaceRepository
              .currentWorkspace()
              .id
              .value,
          'approval_policy': policy.wireName,
        },
      );

      expect(
        dependencies.workspaceRepository.currentWorkspace().approvalPolicy,
        policy,
      );
    }
  });

  test('test_switch_rule_property_the_rule_follows_the_switch', () async {
    final Random random = seededRandom(90213);
    final AppDependencies dependencies = buildGalleryDependencies();
    final RuleId ruleId = dependencies.ruleRepository.listRules().first.id;

    for (int i = 0; i < propertyIterations; i += 1) {
      final bool isOn = random.nextBool();
      await changeAsAgon('set_rule_enabled', dependencies, <String, Object?>{
        'rule_id': ruleId.value,
        'enabled': isOn,
      });

      expect(dependencies.ruleRepository.findRule(ruleId).enabled, isOn);
    }
  });
}

import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    show encodeScope;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';

import '../../../../support/random_inputs.dart';
import '../../node_backed/support/simulated_catalog_node.dart';
import 'scope_picker.dart';

typedef SeededSkillNamer = String Function(Random random, int index);

Object? _encodeWire(Object? json) => jsonDecode(jsonEncode(json));

List<Skill> seedSimulatedSkills({
  required Random random,
  required SimulatedCatalogNode simulated,
  required List<WorkspaceId> workspaceIds,
  required int count,
  required SeededSkillNamer nameSkill,
  required ScopePicker pickScope,
}) {
  final List<Skill> skills = <Skill>[];
  for (int index = 0; index < count; index += 1) {
    final Map<String, Object?> wire = simulated.addSkill(
      workspaceId: pickOne(random, workspaceIds).value,
      name: nameSkill(random, index),
    );
    final Scope scope = pickScope(random);
    wire['scope'] = _encodeWire(encodeScope(scope));
    skills.add(node.decodeSkill(_encodeWire(wire)));
  }
  return skills;
}

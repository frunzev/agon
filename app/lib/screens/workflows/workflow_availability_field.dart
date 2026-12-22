import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/shared/scope_selection.dart';
import 'package:agent_orchestration/screens/shared/workspace_scope_field.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_editor.dart';

class WorkflowAvailabilityField extends WorkflowAvailabilityEditor {
  const WorkflowAvailabilityField({
    required super.workspaces,
    required super.availability,
    required super.onChanged,
    super.key,
  });

  @override
  Widget build(BuildContext context) {
    final ScopeCatalog catalog = ScopeCatalog(
      workspaces: workspaces,
      projects: const <Project>[],
    );
    final Scope availabilityScope = Scope(
      workspaces: availability,
      projects: const AllProjects(),
    );

    return WorkspaceScopeField(
      catalog: catalog,
      selection: ScopeSelection.fromScope(availabilityScope),
      onChanged: _reportAvailability,
    );
  }

  void _reportAvailability(ScopeSelection selection) {
    onChanged(selection.toScope().workspaces);
  }
}

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workspace.dart';

abstract class WorkflowAvailabilityEditor extends StatelessWidget {
  const WorkflowAvailabilityEditor({
    required this.workspaces,
    required this.availability,
    required this.onChanged,
    super.key,
  });

  final List<Workspace> workspaces;
  final WorkspaceScope availability;
  final ValueChanged<WorkspaceScope> onChanged;
}

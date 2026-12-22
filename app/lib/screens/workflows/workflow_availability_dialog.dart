import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_field.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_dialog.dart';

const String availabilityDialogTitle = 'Where this workflow is available';
const String availabilityDoneLabel = 'Done';

Future<WorkspaceScope?> askWorkflowAvailability({
  required BuildContext context,
  required List<Workspace> workspaces,
  required WorkspaceScope availability,
}) {
  return showAppDialog<WorkspaceScope>(
    context: context,
    builder: (BuildContext _) => WorkflowAvailabilityDialog(
      workspaces: workspaces,
      initialAvailability: availability,
    ),
  );
}

class WorkflowAvailabilityDialog extends StatefulWidget {
  const WorkflowAvailabilityDialog({
    required this.workspaces,
    required this.initialAvailability,
    super.key,
  });

  final List<Workspace> workspaces;
  final WorkspaceScope initialAvailability;

  @override
  State<WorkflowAvailabilityDialog> createState() =>
      _WorkflowAvailabilityDialogState();
}

class _WorkflowAvailabilityDialogState
    extends State<WorkflowAvailabilityDialog> {
  late WorkspaceScope _availability = widget.initialAvailability;

  @override
  Widget build(BuildContext context) {
    return AppDialog(
      title: availabilityDialogTitle,
      content: <Widget>[
        WorkflowAvailabilityField(
          workspaces: widget.workspaces,
          availability: _availability,
          onChanged: _changeAvailability,
        ),
      ],
      actions: <Widget>[
        AppButton.primary(
          label: availabilityDoneLabel,
          onPressed: () => Navigator.of(context).pop(_availability),
        ),
      ],
    );
  }

  void _changeAvailability(WorkspaceScope availability) {
    setState(() => _availability = availability);
  }
}

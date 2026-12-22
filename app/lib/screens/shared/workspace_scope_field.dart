import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/rules/scope_rules.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/shared/scope_selection.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';
import 'package:agent_orchestration/widgets/forms/tag_input_field.dart';

const String _allWorkspacesHint = 'All workspaces unless you add some.';
const String _noWorkspaceLeftHint =
    'Nowhere: its workspaces are gone. It stays off until you add one.';

class WorkspaceScopeField extends StatelessWidget {
  const WorkspaceScopeField({
    required this.catalog,
    required this.selection,
    required this.onChanged,
    super.key,
  });

  final ScopeCatalog catalog;
  final ScopeSelection selection;
  final ValueChanged<ScopeSelection> onChanged;

  @override
  Widget build(BuildContext context) {
    final Scope knownScope = catalog.keepKnownPlaces(selection.toScope());
    final ScopeSelection shownSelection = ScopeSelection.fromScope(knownScope);
    final String hint = listsNoWorkspace(knownScope.workspaces)
        ? _noWorkspaceLeftHint
        : _allWorkspacesHint;

    return FormFieldBlock(
      label: 'Workspaces',
      hint: hint,
      children: <Widget>[
        TagInputField(
          tags: <String>[
            for (final WorkspaceId workspaceId in shownSelection.workspaceIds)
              catalog.nameOfWorkspace(workspaceId),
          ],
          suggestions: <String>[
            for (final Workspace workspace in catalog.workspaces)
              workspace.name,
          ],
          placeholder: 'Add a workspace',
          onTagAdded: _addWorkspace,
          onTagRemoved: _removeWorkspace,
        ),
      ],
    );
  }

  void _addWorkspace(String workspaceName) {
    final WorkspaceId workspaceId = catalog.findWorkspaceId(workspaceName);

    onChanged(selection.withWorkspace(workspaceId, catalog));
  }

  void _removeWorkspace(String workspaceName) {
    final WorkspaceId workspaceId = catalog.findWorkspaceId(workspaceName);

    onChanged(selection.withoutWorkspace(workspaceId, catalog));
  }
}

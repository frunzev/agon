import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_menu.dart';
import 'package:flutter/widgets.dart';

const String _startInHeading = 'Start in';

Future<ProjectId?> chooseStartProject({
  required BuildContext buttonContext,
  required List<Project> projects,
}) async {
  if (projects.length == 1) {
    return projects.single.id;
  }

  final SelectOption<ProjectId?>? chosen = await showSelectMenu<ProjectId?>(
    context: buttonContext,
    entries: <SelectEntry<ProjectId?>>[
      const SelectGroupHeading<ProjectId?>(_startInHeading),
      for (final Project project in projects)
        SelectOption<ProjectId?>(value: project.id, label: project.name),
    ],
    value: null,
  );
  return chosen?.value;
}

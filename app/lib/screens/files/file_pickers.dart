import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/identifier_text.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

const String repositoryPickerLabel = 'Repository';
const String branchPickerLabel = 'Branch';

class FilePickers extends StatelessWidget {
  const FilePickers({
    required this.repository,
    required this.branch,
    super.key,
  });

  final Widget repository;
  final Widget? branch;

  @override
  Widget build(BuildContext context) {
    final Widget? branchPicker = branch;
    return Row(
      spacing: AppSpacing.space1,
      children: <Widget>[
        Flexible(child: repository),
        if (branchPicker != null) Flexible(child: branchPicker),
      ],
    );
  }
}

class RepositoryPicker extends StatelessWidget {
  const RepositoryPicker({
    required this.repositories,
    required this.chosenAddress,
    required this.onChosen,
    super.key,
  });

  final List<Repository> repositories;
  final String chosenAddress;
  final ValueChanged<String> onChosen;

  @override
  Widget build(BuildContext context) {
    return SelectField<String>.soft(
      menuLabel: repositoryPickerLabel,
      leading: const AppIcon(AppIconKind.project, size: AppIconSize.small),
      value: chosenAddress,
      entries: <SelectEntry<String>>[
        for (final Repository repository in repositories)
          SelectOption<String>(
            value: repository.address,
            label: describeRepositoryPath(repository.address),
          ),
      ],
      onChanged: onChosen,
    );
  }
}

class BranchPicker extends StatelessWidget {
  const BranchPicker({
    required this.entries,
    required this.chosenBranch,
    required this.onChosen,
    super.key,
  });

  final List<SelectEntry<String>> entries;
  final String chosenBranch;
  final ValueChanged<String> onChosen;

  @override
  Widget build(BuildContext context) {
    return SelectField<String>.soft(
      menuLabel: branchPickerLabel,
      leading: const AppIcon(AppIconKind.branch, size: AppIconSize.small),
      value: chosenBranch,
      entries: entries,
      onChanged: onChosen,
    );
  }
}

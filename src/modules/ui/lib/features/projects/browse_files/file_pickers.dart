import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/widgets.dart';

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
    return Wrap(
      spacing: AppSpacing.space1,
      runSpacing: AppSpacing.space1,
      children: <Widget>[repository, ?branchPicker],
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
      leading: const AppIcon(AppIconKind.project, size: AppIconSize.menu),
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
      leading: const AppIcon(AppIconKind.branch, size: AppIconSize.menu),
      value: chosenBranch,
      entries: entries,
      onChanged: onChosen,
    );
  }
}

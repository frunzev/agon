import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/context_chip.dart';
import 'package:agent_orchestration/shared/widgets/forms/remove_button.dart';
import 'package:flutter/widgets.dart';

class FileChips extends StatelessWidget {
  const FileChips({required this.files, this.onRemoved, super.key});

  final List<AttachedFile> files;
  final ValueChanged<AttachedFile>? onRemoved;

  @override
  Widget build(BuildContext context) {
    final ValueChanged<AttachedFile>? onRemoved = this.onRemoved;
    return Wrap(
      spacing: AppSpacing.space1,
      runSpacing: AppSpacing.space1,
      children: <Widget>[
        for (final AttachedFile file in files)
          ContextChip(
            icon: AppIconKind.file,
            label: file.name,
            removal: onRemoved == null
                ? null
                : RemoveButton(
                    removedName: file.name,
                    onPressed: () => onRemoved(file),
                  ),
          ),
      ],
    );
  }
}

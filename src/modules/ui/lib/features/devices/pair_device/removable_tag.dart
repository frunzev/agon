import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/forms/remove_button.dart';
import 'package:flutter/widgets.dart';

class RemovableTag extends StatelessWidget {
  const RemovableTag({
    required this.label,
    required this.onRemoved,
    super.key,
  });

  final String label;
  final ValueChanged<String> onRemoved;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.only(left: AppSpacing.space2),
      decoration: BoxDecoration(
        color: context.colors.actionTint,
        borderRadius: BorderRadius.circular(AppRadii.control),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Flexible(
            child: Text(
              label,
              style: context.textStyles.small.merge(AppTextStyles.monospace),
            ),
          ),
          const SizedBox(width: AppSpacing.space1),
          RemoveButton(removedName: label, onPressed: () => onRemoved(label)),
        ],
      ),
    );
  }
}

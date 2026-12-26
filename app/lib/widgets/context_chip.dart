import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/forms/remove_button.dart';

class ContextChip extends StatelessWidget {
  const ContextChip({
    required this.icon,
    required this.label,
    this.removal,
    super.key,
  });

  final AppIconKind icon;
  final String label;
  final RemoveButton? removal;

  @override
  Widget build(BuildContext context) {
    return Container(
      constraints: const BoxConstraints(minHeight: AppSpacing.space5),
      padding: EdgeInsets.only(
        left: AppSpacing.space2,
        right: removal == null ? AppSpacing.space2 : 0,
      ),
      decoration: BoxDecoration(
        color: context.colors.sunken,
        borderRadius: BorderRadius.circular(AppRadii.control),
      ),
      child: DefaultTextStyle.merge(
        style: context.textStyles.caption.copyWith(
          color: context.colors.inkMuted,
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          spacing: AppSpacing.space1,
          children: <Widget>[
            AppIcon(icon, size: AppIconSize.chevron),
            Flexible(
              child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis),
            ),
            ?removal,
          ],
        ),
      ),
    );
  }
}

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/agon/typed_text.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_density.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';

const String showAllTasksLabel = 'Show all tasks';
const EdgeInsets _fieldPadding = EdgeInsets.symmetric(
  horizontal: AppSpacing.space3,
);

class AgonTaskSearchBar extends StatelessWidget {
  const AgonTaskSearchBar({
    required this.words,
    required this.onClosed,
    super.key,
  });

  final String words;
  final VoidCallback onClosed;

  @override
  Widget build(BuildContext context) {
    return Row(
      spacing: AppSpacing.space2,
      children: <Widget>[
        Flexible(
          child: ConstrainedBox(
            constraints: const BoxConstraints(
              maxWidth: AppSizes.searchMaximumWidth,
            ),
            child: _buildField(context),
          ),
        ),
        AppIconButton.secondary(
          label: showAllTasksLabel,
          icon: AppIconKind.close,
          onPressed: onClosed,
        ),
      ],
    );
  }

  Widget _buildField(BuildContext context) {
    return Container(
      constraints: BoxConstraints(
        minHeight: AppSizes.controlHeightFor(LayoutDensity.of(context)),
      ),
      padding: _fieldPadding,
      decoration: BoxDecoration(
        color: context.colors.raised,
        border: Border.all(color: context.colors.action),
        borderRadius: BorderRadius.circular(AppRadii.control),
      ),
      child: DefaultTextStyle.merge(
        style: context.textStyles.body,
        child: Row(
          spacing: AppSpacing.space2,
          children: <Widget>[
            AppIcon(AppIconKind.search, color: context.colors.inkMuted),
            Expanded(child: TypedText(words)),
          ],
        ),
      ),
    );
  }
}

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';

class ListRowMain extends StatelessWidget {
  const ListRowMain({
    required this.title,
    super.key,
    this.subtitle = const <TextSegment>[],
  }) : titleFace = TextFace.body;

  const ListRowMain.monospace({
    required this.title,
    super.key,
    this.subtitle = const <TextSegment>[],
  }) : titleFace = TextFace.monospace;

  final String title;
  final TextFace titleFace;
  final List<TextSegment> subtitle;

  @override
  Widget build(BuildContext context) {
    final TextStyle titleStyle = titleFace == TextFace.monospace
        ? context.textStyles.bodyBold.merge(AppTextStyles.monospace)
        : context.textStyles.bodyBold;

    return _RowMainColumn(
      title: Text(title, style: titleStyle),
      subtitle: subtitle,
    );
  }
}

class _RowMainColumn extends StatelessWidget {
  const _RowMainColumn({required this.title, required this.subtitle});

  final Widget title;
  final List<TextSegment> subtitle;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        title,
        if (subtitle.isNotEmpty) const SizedBox(height: AppSpacing.space1),
        if (subtitle.isNotEmpty)
          MixedText(subtitle, style: context.textStyles.smallMuted),
      ],
    );
  }
}

class RowAction extends StatelessWidget {
  const RowAction({super.key, this.label});

  final String? label;

  @override
  Widget build(BuildContext context) {
    final String? actionLabel = label;

    return Row(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        if (actionLabel != null)
          Flexible(
            child: Text(
              actionLabel,
              style: context.textStyles.bodyBold.copyWith(
                color: context.colors.action,
              ),
            ),
          ),
        if (actionLabel != null) const SizedBox(width: AppSpacing.space1),
        AppIcon(
          AppIconKind.chevronRight,
          size: AppIconSize.small,
          color: context.colors.action,
        ),
      ],
    );
  }
}

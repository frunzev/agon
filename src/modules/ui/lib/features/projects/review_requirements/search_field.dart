import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/field_padding.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';

const double _gapAfterPrefixIcon = AppSpacing.space1;
const double _iconBoxWidth = searchWordsInset - _gapAfterPrefixIcon;

class SearchField extends StatelessWidget {
  const SearchField({
    required this.initialText,
    required this.hintText,
    required this.onChanged,
    super.key,
  });

  final String initialText;
  final String hintText;
  final ValueChanged<String> onChanged;

  @override
  Widget build(BuildContext context) {
    final double iconExtent = AppSizes.iconFor(LayoutDensity.of(context));

    return TextFormField(
      initialValue: initialText,
      style: context.textStyles.body,
      onChanged: onChanged,
      decoration: InputDecoration(
        hintText: hintText,
        prefixIconConstraints: const BoxConstraints(),
        prefixIcon: Padding(
          padding: EdgeInsets.only(
            left: AppSpacing.space3,
            right: _iconBoxWidth - AppSpacing.space3 - iconExtent,
          ),
          child: AppIcon(AppIconKind.search, color: context.colors.inkMuted),
        ),
      ),
    );
  }
}

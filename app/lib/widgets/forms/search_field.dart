import 'package:flutter/material.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

const EdgeInsets _iconPadding = EdgeInsets.only(
  left: AppSpacing.space3,
  right: AppSpacing.space1,
);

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
    return TextFormField(
      initialValue: initialText,
      style: context.textStyles.body,
      onChanged: onChanged,
      decoration: InputDecoration(
        hintText: hintText,
        prefixIconConstraints: const BoxConstraints(),
        prefixIcon: Padding(
          padding: _iconPadding,
          child: AppIcon(AppIconKind.search, color: context.colors.inkMuted),
        ),
      ),
    );
  }
}

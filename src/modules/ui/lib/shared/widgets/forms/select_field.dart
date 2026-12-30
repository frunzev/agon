import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_button_style.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_look.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_menu.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_parts.dart';
import 'package:flutter/material.dart';

class SelectField<T> extends StatefulWidget {
  const SelectField({
    required this.value,
    required this.entries,
    required this.onChanged,
    this.leading,
    this.placeholder = '',
    super.key,
  }) : look = SelectLook.field,
       menuLabel = null,
       parts = SelectParts.whole;

  const SelectField.soft({
    required this.value,
    required this.entries,
    required this.onChanged,
    required String this.menuLabel,
    required Widget this.leading,
    super.key,
  }) : look = SelectLook.soft,
       placeholder = '',
       parts = SelectParts.whole;

  const SelectField.filter({
    required this.value,
    required this.entries,
    required this.onChanged,
    this.placeholder = '',
    super.key,
  }) : look = SelectLook.filter,
       menuLabel = null,
       leading = null,
       parts = SelectParts.whole;

  const SelectField.quiet({
    required this.value,
    required this.entries,
    required this.onChanged,
    required String this.menuLabel,
    this.leading,
    this.placeholder = '',
    this.parts = SelectParts.whole,
    super.key,
  }) : look = SelectLook.quiet;

  final T value;
  final List<SelectEntry<T>> entries;
  final ValueChanged<T> onChanged;
  final SelectLook look;
  final String? menuLabel;
  final Widget? leading;
  final String placeholder;
  final SelectParts parts;

  @override
  State<SelectField<T>> createState() => _SelectFieldState<T>();
}

class _SelectFieldState<T> extends State<SelectField<T>> {
  bool _isOpen = false;

  @override
  Widget build(BuildContext context) {
    final String? menuLabel = widget.menuLabel;
    final Widget button = TextButton(
      onPressed: _openMenu,
      style: _buildStyle(context),
      child: _buildContent(),
    );
    if (menuLabel == null) {
      return button;
    }

    return Tooltip(
      message: menuLabel,
      excludeFromSemantics: true,
      child: MergeSemantics(
        child: Semantics(
          label: menuLabel,
          value: widget.parts.showsValue ? null : _describeValue(),
          child: button,
        ),
      ),
    );
  }

  Widget _buildContent() {
    final SelectLook look = widget.look;
    final Widget? leading = widget.leading;
    final SelectParts parts = widget.parts;

    return Row(
      mainAxisSize: look.rowSize,
      spacing: look.gap,
      children: <Widget>[
        ?leading,
        if (parts.showsValue)
          Flexible(
            fit: look.rowSize == MainAxisSize.max
                ? FlexFit.tight
                : FlexFit.loose,
            child: Text(
              _describeValue(),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ),
        if (parts.showsChevron)
          const AppIcon(AppIconKind.chevronDown, size: AppIconSize.chevron),
      ],
    );
  }

  ButtonStyle _buildStyle(BuildContext context) {
    final AppColors colors = context.colors;
    final SelectLook look = widget.look;

    return buildSelectButtonStyle(
      context,
      look: look,
      restingFill: _isOpen ? look.activeFillIn(colors) : look.fillIn(colors),
      restingText: _isOpen ? colors.ink : look.textIn(colors),
    );
  }

  String _describeValue() {
    for (final SelectEntry<T> entry in widget.entries) {
      if (entry is SelectOption<T> && entry.value == widget.value) {
        return entry.label;
      }
    }
    return widget.placeholder;
  }

  Future<void> _openMenu() async {
    setState(() => _isOpen = true);
    final SelectOption<T>? chosen = await showSelectMenu<T>(
      context: context,
      entries: widget.entries,
      value: widget.value,
    );

    if (mounted) {
      setState(() => _isOpen = false);
    }
    if (chosen != null) {
      widget.onChanged(chosen.value);
    }
  }
}

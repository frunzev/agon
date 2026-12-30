import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/floating_panel_decoration.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_option_tile.dart';
import 'package:flutter/material.dart';

const double _middleOfList = 0.5;

class SelectMenuList<T> extends StatefulWidget {
  const SelectMenuList({
    required this.entries,
    required this.value,
    required this.onChosen,
    super.key,
  });

  final List<SelectEntry<T>> entries;
  final T value;
  final ValueChanged<SelectOption<T>> onChosen;

  @override
  State<SelectMenuList<T>> createState() => _SelectMenuListState<T>();
}

class _SelectMenuListState<T> extends State<SelectMenuList<T>> {
  final GlobalKey _selectedOptionKey = GlobalKey();

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback(_showSelectedOption);
  }

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.all(AppSpacing.space2),
      decoration: buildFloatingPanelDecoration(context.colors),
      child: Material(
        color: AppColors.transparent,
        child: SingleChildScrollView(
          child: IntrinsicWidth(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                for (final SelectEntry<T> entry in widget.entries)
                  _buildEntry(entry),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildEntry(SelectEntry<T> entry) {
    switch (entry) {
      case SelectGroupHeading<T>(:final String label):
        return _SelectGroupLabel(label);
      case SelectOption<T>():
        final bool isSelected = entry.value == widget.value;
        return SelectOptionTile<T>(
          key: isSelected ? _selectedOptionKey : null,
          option: entry,
          isSelected: isSelected,
          onChosen: widget.onChosen,
        );
    }
  }

  void _showSelectedOption(Duration _) {
    final BuildContext? selectedOption = _selectedOptionKey.currentContext;
    if (selectedOption != null) {
      Scrollable.ensureVisible(
        selectedOption,
        alignment: _middleOfList,
      ).ignore();
    }
  }
}

class _SelectGroupLabel extends StatelessWidget {
  const _SelectGroupLabel(this.label);

  final String label;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(
        AppSpacing.space2,
        AppSpacing.space2,
        AppSpacing.space2,
        AppSpacing.space1,
      ),
      child: Text(
        label,
        style: context.textStyles.caption.copyWith(
          color: context.colors.inkMuted,
        ),
      ),
    );
  }
}

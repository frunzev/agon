import 'package:flutter/material.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_density.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/floating_panel_decoration.dart';

const double _maximumHeight = 240;
const double _middleOfView = 0.5;

class SlashCommandList extends StatefulWidget {
  const SlashCommandList({
    required this.commands,
    required this.selectedCommand,
    required this.onChosen,
    super.key,
  });

  final List<String> commands;
  final String selectedCommand;
  final ValueChanged<String> onChosen;

  @override
  State<SlashCommandList> createState() => _SlashCommandListState();
}

class _SlashCommandListState extends State<SlashCommandList> {
  final GlobalKey _selectedKey = GlobalKey();

  @override
  void didUpdateWidget(SlashCommandList oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.selectedCommand != widget.selectedCommand) {
      WidgetsBinding.instance.addPostFrameCallback(_revealSelected);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Container(
      constraints: const BoxConstraints(maxHeight: _maximumHeight),
      padding: const EdgeInsets.all(AppSpacing.space2),
      decoration: buildFloatingPanelDecoration(context.colors),
      child: Material(
        type: MaterialType.transparency,
        child: SingleChildScrollView(
          primary: false,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              for (final String command in widget.commands)
                _buildOption(context, command),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildOption(BuildContext context, String command) {
    final bool isSelected = command == widget.selectedCommand;
    return Semantics(
      key: isSelected ? _selectedKey : ValueKey<String>(command),
      button: true,
      selected: isSelected,
      child: InkWell(
        onTap: () => widget.onChosen(command),
        canRequestFocus: false,
        mouseCursor: WidgetStateMouseCursor.clickable,
        borderRadius: BorderRadius.circular(AppRadii.control),
        child: Container(
          constraints: BoxConstraints(
            minHeight: AppSizes.controlHeightFor(LayoutDensity.of(context)),
          ),
          alignment: Alignment.centerLeft,
          padding: const EdgeInsets.symmetric(
            horizontal: AppSpacing.space2,
            vertical: AppSpacing.space1,
          ),
          decoration: BoxDecoration(
            color: isSelected ? context.colors.actionTint : null,
            borderRadius: BorderRadius.circular(AppRadii.control),
          ),
          child: Text(command, style: context.textStyles.body),
        ),
      ),
    );
  }

  void _revealSelected(Duration _) {
    final BuildContext? selectedContext = _selectedKey.currentContext;
    if (selectedContext != null) {
      Scrollable.ensureVisible(selectedContext, alignment: _middleOfView);
    }
  }
}

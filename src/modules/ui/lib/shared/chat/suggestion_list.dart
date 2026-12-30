import 'package:agent_orchestration/shared/data/models/message_suggestion.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/floating_panel_decoration.dart';
import 'package:flutter/material.dart';

const double _maximumHeight = 240;
const double _middleOfView = 0.5;

class SuggestionList extends StatefulWidget {
  const SuggestionList({
    required this.suggestions,
    required this.selected,
    required this.onChosen,
    super.key,
  });

  final List<MessageSuggestion> suggestions;
  final MessageSuggestion selected;
  final ValueChanged<MessageSuggestion> onChosen;

  @override
  State<SuggestionList> createState() => _SuggestionListState();
}

class _SuggestionListState extends State<SuggestionList> {
  final GlobalKey _selectedKey = GlobalKey();

  @override
  void didUpdateWidget(SuggestionList oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.selected != widget.selected) {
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
              for (final MessageSuggestion suggestion in widget.suggestions)
                _buildOption(context, suggestion),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildOption(BuildContext context, MessageSuggestion suggestion) {
    final bool isSelected = suggestion == widget.selected;
    final String? detail = suggestion.detail;
    return Semantics(
      key: isSelected ? _selectedKey : ValueKey<MessageSuggestion>(suggestion),
      button: true,
      selected: isSelected,
      child: InkWell(
        onTap: () => widget.onChosen(suggestion),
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
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Text(suggestion.label, style: context.textStyles.body),
              if (detail != null)
                Text(
                  detail,
                  style: context.textStyles.caption.copyWith(
                    color: context.colors.inkMuted,
                  ),
                ),
            ],
          ),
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

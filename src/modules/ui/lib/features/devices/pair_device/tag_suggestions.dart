import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/floating_panel_decoration.dart';
import 'package:flutter/material.dart';

const double _suggestionListMaximumWidth = 280;
const double _suggestionListMaximumHeight = 240;

List<String> findTagSuggestions({
  required List<String> suggestions,
  required List<String> chosenTags,
  required String typedText,
}) {
  final String typed = typedText.trim().toLowerCase();
  final List<String> matches = <String>[];

  for (final String suggestion in suggestions) {
    final bool isChosen = chosenTags.contains(suggestion);
    final bool isMatch = suggestion.toLowerCase().contains(typed);
    if (!isChosen && isMatch) {
      matches.add(suggestion);
    }
  }

  return matches;
}

String? matchTagSuggestion({
  required List<String> suggestions,
  required List<String> chosenTags,
  required String typedText,
}) {
  final String typed = typedText.trim().toLowerCase();

  for (final String suggestion in suggestions) {
    final bool isChosen = chosenTags.contains(suggestion);
    if (!isChosen && suggestion.toLowerCase() == typed) {
      return suggestion;
    }
  }
  return null;
}

class TagSuggestionList extends StatelessWidget {
  const TagSuggestionList({
    required this.options,
    required this.onSelected,
    super.key,
  });

  final Iterable<String> options;
  final AutocompleteOnSelected<String> onSelected;

  @override
  Widget build(BuildContext context) {
    return Align(
      alignment: Alignment.topLeft,
      child: Container(
        margin: const EdgeInsets.only(top: AppSpacing.space1),
        padding: const EdgeInsets.all(AppSpacing.space2),
        constraints: const BoxConstraints(
          maxWidth: _suggestionListMaximumWidth,
          maxHeight: _suggestionListMaximumHeight,
        ),
        decoration: buildFloatingPanelDecoration(context.colors),
        child: Material(
          color: AppColors.transparent,
          child: ListView(
            shrinkWrap: true,
            padding: EdgeInsets.zero,
            children: <Widget>[
              for (final String option in options)
                InkWell(
                  onTap: () => onSelected(option),
                  mouseCursor: WidgetStateMouseCursor.clickable,
                  borderRadius: BorderRadius.circular(AppRadii.control),
                  child: Padding(
                    padding: const EdgeInsets.symmetric(
                      horizontal: AppSpacing.space2,
                      vertical: AppSpacing.space1,
                    ),
                    child: Text(
                      option,
                      style: context.textStyles.body.merge(
                        AppTextStyles.monospace,
                      ),
                    ),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}

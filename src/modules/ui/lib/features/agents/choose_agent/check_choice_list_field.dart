import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/icons/app_icon_painter.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/forms/choice_tile_frame.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';

const double _tickStroke = 4;

final class CheckChoiceOption<T> {
  const CheckChoiceOption({
    required this.value,
    required this.title,
    required this.detail,
    required this.problem,
  });

  final T value;
  final String title;
  final String detail;
  final String? problem;
}

class CheckChoiceListField<T> extends StatelessWidget {
  const CheckChoiceListField({
    required this.options,
    required this.selected,
    required this.onToggled,
    super.key,
  });

  final List<CheckChoiceOption<T>> options;
  final Set<T> selected;
  final ValueChanged<T> onToggled;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: spaceVertically(<Widget>[
        for (final CheckChoiceOption<T> option in options) _buildTile(option),
      ], AppSpacing.space2),
    );
  }

  Widget _buildTile(CheckChoiceOption<T> option) {
    final bool isSelected = selected.contains(option.value);
    final String? problem = option.problem;

    return Semantics(
      container: true,
      checked: isSelected,
      child: ChoiceTileFrame(
        title: option.title,
        detail: option.detail,
        mark: _CheckMark(isSelected: isSelected),
        isSelected: isSelected,
        onPressed: () => onToggled(option.value),
        below: <Widget>[
          if (problem != null) const SizedBox(height: AppSpacing.space1),
          if (problem != null)
            StatusLabel(
              text: problem,
              tone: StatusTone.attention,
              icon: AppIconKind.alert,
            ),
        ],
      ),
    );
  }
}

class _CheckMark extends StatelessWidget {
  const _CheckMark({required this.isSelected});

  final bool isSelected;

  @override
  Widget build(BuildContext context) {
    final double extent = AppSizes.iconFor(LayoutDensity.of(context));

    return Container(
      width: extent,
      height: extent,
      decoration: BoxDecoration(
        color: isSelected ? context.colors.action : context.colors.raised,
        borderRadius: BorderRadius.circular(AppSpacing.space1),
        border: Border.fromBorderSide(
          isSelected
              ? buildChosenEdge(context.colors)
              : buildOpenEdge(context.colors),
        ),
      ),
      child: isSelected
          ? CustomPaint(
              painter: AppIconPainter(
                kind: AppIconKind.check,
                color: context.colors.paper,
                strokeWidth: _tickStroke,
              ),
            )
          : null,
    );
  }
}

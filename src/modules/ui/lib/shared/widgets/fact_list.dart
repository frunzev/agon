import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/label_chip.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_panel.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_divider.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/widgets.dart';

final class Fact {
  const Fact({required this.term, required this.description})
    : chips = const <String>[],
      content = null;

  const Fact.chips({required this.term, required this.chips})
    : description = const <TextSegment>[],
      content = null;

  const Fact.content({required this.term, required Widget this.content})
    : description = const <TextSegment>[],
      chips = const <String>[];

  final String term;
  final List<TextSegment> description;
  final List<String> chips;
  final Widget? content;
}

const double _factGap = AppSpacing.space3;

int countFactColumns({required double width, required int factCount}) {
  const double columnWithGap = AppSizes.factColumnMinimumWidth + _factGap;
  final int fittingColumns = ((width + _factGap) / columnWithGap).floor();
  return max(1, min(fittingColumns, factCount));
}

class FactList extends StatelessWidget {
  const FactList({required this.facts, super.key});

  final List<Fact> facts;

  @override
  Widget build(BuildContext context) {
    return Align(
      alignment: AlignmentDirectional.centerStart,
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: AppSizes.measure),
        child: ListPanel(
          child: Column(
            children: <Widget>[
              for (
                int index = 0;
                index < facts.length;
                index += 1
              ) ...<Widget>[
                if (index > 0) const RowDivider(),
                _FactPanelRow(facts[index]),
              ],
            ],
          ),
        ),
      ),
    );
  }
}

class _FactPanelRow extends StatelessWidget {
  const _FactPanelRow(this.fact);

  final Fact fact;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildRow);
  }

  Widget _buildRow(BuildContext context, BoxConstraints constraints) {
    final bool fitsSideBySide =
        constraints.maxWidth >= AppSizes.sideBySideFactMinimumWidth;

    return Padding(
      padding: const EdgeInsets.symmetric(
        horizontal: AppSpacing.space4,
        vertical: AppSpacing.space3,
      ),
      child: fitsSideBySide
          ? _SideBySideFact(fact)
          : SizedBox(width: double.infinity, child: _FactView(fact)),
    );
  }
}

class _SideBySideFact extends StatelessWidget {
  const _SideBySideFact(this.fact);

  final Fact fact;

  @override
  Widget build(BuildContext context) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.baseline,
      textBaseline: TextBaseline.alphabetic,
      spacing: AppSpacing.space4,
      children: <Widget>[
        SizedBox(
          width: AppSizes.factTermWidth,
          child: Text(fact.term, style: context.textStyles.smallMuted),
        ),
        Expanded(child: _FactValue(fact)),
      ],
    );
  }
}

class FactRow extends StatelessWidget {
  const FactRow({required this.facts, super.key});

  final List<Fact> facts;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildColumns);
  }

  Widget _buildColumns(BuildContext context, BoxConstraints constraints) {
    final double width = constraints.maxWidth;
    final int columns = countFactColumns(
      width: width,
      factCount: facts.length,
    );
    final double columnWidth = (width - (columns - 1) * _factGap) / columns;

    return Wrap(
      spacing: _factGap,
      runSpacing: _factGap,
      children: <Widget>[
        for (final Fact fact in facts)
          SizedBox(width: columnWidth, child: _FactView(fact)),
      ],
    );
  }
}

class _FactView extends StatelessWidget {
  const _FactView(this.fact);

  final Fact fact;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text(fact.term, style: context.textStyles.smallMuted),
        const SizedBox(height: AppSpacing.space1),
        _FactValue(fact),
      ],
    );
  }
}

class _FactValue extends StatelessWidget {
  const _FactValue(this.fact);

  final Fact fact;

  @override
  Widget build(BuildContext context) {
    final Widget? content = fact.content;
    if (content != null) {
      return content;
    }
    if (fact.chips.isNotEmpty) {
      return ChipList(fact.chips);
    }
    return MixedText(fact.description, style: context.textStyles.body);
  }
}

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

class SlotsIndicator extends StatelessWidget {
  SlotsIndicator({required this.total, required this.busy, super.key}) {
    if (total < 0 || busy < 0 || busy > total) {
      throw ArgumentError('Busy slots must be between 0 and $total');
    }
  }

  final int total;
  final int busy;

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label: '$busy of $total busy',
      child: Wrap(
        spacing: AppSpacing.space1,
        runSpacing: AppSpacing.space1,
        children: <Widget>[
          for (int index = 0; index < total; index += 1)
            _buildSlot(context, index),
        ],
      ),
    );
  }

  Widget _buildSlot(BuildContext context, int index) {
    return Container(
      width: AppSpacing.space3,
      height: AppSpacing.space3,
      decoration: BoxDecoration(
        color: index < busy ? context.colors.ink : null,
        border: Border.all(color: context.colors.ink),
      ),
    );
  }
}

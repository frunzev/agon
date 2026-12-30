import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/widgets.dart';

const double _stepPanelWidth = 320;

class WorkflowStepsLayout extends StatelessWidget {
  const WorkflowStepsLayout({
    required this.map,
    required this.stepPanel,
    super.key,
  });

  final Widget map;
  final Widget stepPanel;

  @override
  Widget build(BuildContext context) {
    final bool isPanelBesideMap = LayoutSize.of(context).isLarge;

    return Flex(
      direction: isPanelBesideMap ? Axis.horizontal : Axis.vertical,
      crossAxisAlignment: isPanelBesideMap
          ? CrossAxisAlignment.start
          : CrossAxisAlignment.stretch,
      spacing: isPanelBesideMap ? AppSpacing.space6 : AppSpacing.space5,
      children: <Widget>[
        Flexible(
          flex: isPanelBesideMap ? 1 : 0,
          fit: isPanelBesideMap ? FlexFit.tight : FlexFit.loose,
          child: map,
        ),
        SizedBox(
          width: isPanelBesideMap ? _stepPanelWidth : null,
          child: stepPanel,
        ),
      ],
    );
  }
}

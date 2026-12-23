import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder/canvas_geometry.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';

const double _stepDistance = CanvasMetrics.nodeHeight + AppSpacing.space7;

List<WorkflowAgent> placeStepsInColumn(List<WorkflowAgent> steps) {
  return <WorkflowAgent>[
    for (int index = 0; index < steps.length; index += 1)
      steps[index].copyWith(
        position: CanvasPosition(
          horizontal: 0,
          vertical: index * _stepDistance,
        ),
      ),
  ];
}

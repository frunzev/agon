import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';

List<WorkflowAgent> placeStepsInColumn(
  List<WorkflowAgent> steps, {
  required double nodeHeight,
}) {
  final double stepDistance = nodeHeight + AppSpacing.space5;

  return <WorkflowAgent>[
    for (int index = 0; index < steps.length; index += 1)
      steps[index].copyWith(
        position: CanvasPosition(
          horizontal: 0,
          vertical: index * stepDistance,
        ),
      ),
  ];
}

bool _standInOneColumn(List<WorkflowAgent> steps) {
  final Set<double> columns = <double>{
    for (final WorkflowAgent step in steps) step.position.horizontal,
  };
  return columns.length == 1;
}

int _compareHeights(WorkflowAgent first, WorkflowAgent second) {
  return first.position.vertical.compareTo(second.position.vertical);
}

List<WorkflowAgent> arrangeSteps(
  List<WorkflowAgent> steps, {
  required double nodeHeight,
}) {
  if (!_standInOneColumn(steps)) {
    return spreadWideSteps(steps);
  }

  final List<WorkflowAgent> sortedSteps = List<WorkflowAgent>.of(steps);
  sortedSteps.sort(_compareHeights);
  return placeStepsInColumn(sortedSteps, nodeHeight: nodeHeight);
}

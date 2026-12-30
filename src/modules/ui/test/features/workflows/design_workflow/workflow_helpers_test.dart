import 'package:agent_orchestration/features/workflows/design_workflow/workflow_text.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflows_screen.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_devices.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_runs.dart';
import '../../../support/gallery/gallery_tasks.dart';
import '../../../support/gallery/gallery_workflows.dart';

final DeviceNames _deviceNames = DeviceNames(galleryDevices);
final Workflow _pipeline = galleryWorkflows[2];

List<Run> _listGalleryRuns(TaskId taskId) {
  return <Run>[
    for (final Run run in galleryRuns)
      if (run.taskId == taskId) run,
  ];
}

void main() {
  test('test_find_last_workflow_use_property_latest_run_start', () {
    for (final WorkflowId workflowId in <WorkflowId>[
      GalleryWorkflowIds.release,
      GalleryWorkflowIds.featurePipeline,
    ]) {
      final DateTime? lastUse = findLastWorkflowUse(
        workflowId: workflowId,
        tasks: galleryTasks,
        listRuns: _listGalleryRuns,
      );

      if (workflowId == GalleryWorkflowIds.featurePipeline) {
        expect(lastUse, isNull);
      } else {
        expect(describeLastUse(lastUse, galleryNow), '4 min ago');
      }
    }
  });

  test('test_describe_change_summary_property_names_device_and_age', () {
    expect(
      describeChangeSummary(
        change: galleryWorkflowChanges.first,
        deviceNames: _deviceNames,
        now: galleryNow,
      ),
      'Changed 1 h ago on air-laptop',
    );
  });

  test('test_find_workflow_route_property_every_state_has_a_page', () {
    for (final SignatureState state in SignatureState.values) {
      final AppRoute route = findWorkflowRoute(_pipeline.id, state);

      switch (state) {
        case SignatureState.signed:
        case SignatureState.notSignedYet:
          expect(route, isA<WorkflowDetailRoute>());
        case SignatureState.changedNotSigned:
          expect(route, isA<WorkflowChangeRoute>());
      }
      expect(route.section, AppSection.workflows);
    }
  });
}

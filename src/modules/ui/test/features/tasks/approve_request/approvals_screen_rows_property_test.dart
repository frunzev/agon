import 'dart:math';

import 'package:agent_orchestration/features/tasks/approve_request/approval_text.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/parts/run_label_lookup.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import 'support/approvals_screen_scene.dart';

const int _screenIterations = 6;

String _titleOf(AppDependencies dependencies, ApprovalRequest request) {
  final List<Workflow> workflows = dependencies.workflowRepository
      .listWorkflows();
  return describeApprovalTitle(request.action, workflows);
}

String? _runLabelOf(AppDependencies dependencies, ApprovalRequest request) {
  final RunId? runId = request.runId;
  if (runId == null) {
    return null;
  }
  return findRunLabel(
    runId: runId,
    taskRepository: dependencies.taskRepository,
    workflows: dependencies.workflowRepository.listWorkflows(),
  );
}

Future<AppDependencies> _pumpWith(
  WidgetTester tester,
  Random random,
  List<ApprovalRequest> approvals,
) async {
  final AppDependencies dependencies = replaceApprovals(
    buildGalleryDependencies(),
    approvals,
  );
  await pumpApprovalsScreen(
    tester,
    random: random,
    dependencies: dependencies,
  );
  return dependencies;
}

void main() {
  testWidgets('test_build_page_property_newer_requests_stand_higher', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616507);
    for (int i = 0; i < _screenIterations; i += 1) {
      final List<ApprovalRequest> pending = listPending(approvalPool)
        ..shuffle(random);

      final AppDependencies dependencies = await _pumpWith(
        tester,
        random,
        pending,
      );

      final Map<ApprovalRequest, double> tops = <ApprovalRequest, double>{
        for (final ApprovalRequest request in pending)
          request: findTopOf(tester, _titleOf(dependencies, request)),
      };
      for (final ApprovalRequest newer in pending) {
        for (final ApprovalRequest older in pending) {
          if (newer.requestedAt.isAfter(older.requestedAt)) {
            expect(tops[newer], lessThan(tops[older]!));
          }
        }
      }
    }
  });

  testWidgets('test_build_row_property_title_follows_the_approval_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616501);
    for (int i = 0; i < _screenIterations; i += 1) {
      final List<ApprovalRequest> pending = listPending(pickApprovals(random));

      final AppDependencies dependencies = await _pumpWith(
        tester,
        random,
        pending,
      );

      expectNoProblem(tester);
      for (final ApprovalRequest request in pending) {
        expect(find.text(_titleOf(dependencies, request)), findsWidgets);
      }
    }
  });

  testWidgets('test_build_row_property_names_the_device_never_its_id', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616502);
    for (int i = 0; i < _screenIterations; i += 1) {
      final List<ApprovalRequest> pending = listPending(pickApprovals(random));

      final AppDependencies dependencies = await _pumpWith(
        tester,
        random,
        pending,
      );

      final DeviceNames names = DeviceNames(
        dependencies.deviceRepository.listDevices(),
      );
      for (final ApprovalRequest request in pending) {
        final String deviceName = names.describeDevice(request.requestedBy);
        expect(find.textContaining(deviceName), findsWidgets);
        expect(find.textContaining(request.requestedBy.value), findsNothing);
      }
    }
  });

  testWidgets('test_build_row_property_asked_reads_time_since', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616503);
    for (int i = 0; i < _screenIterations; i += 1) {
      final List<ApprovalRequest> pending = listPending(pickApprovals(random));

      final AppDependencies dependencies = await _pumpWith(
        tester,
        random,
        pending,
      );

      final DateTime now = dependencies.clock.now();
      for (final ApprovalRequest request in pending) {
        final String asked = describeTimeSince(request.requestedAt, now);
        expect(find.text(asked), findsWidgets);
      }
    }
  });

  testWidgets('test_describe_run_label_property_known_runs_lead_the_'
      'subtitle', (WidgetTester tester) async {
    final Random random = seededRandom(616504);
    for (int i = 0; i < _screenIterations; i += 1) {
      final List<ApprovalRequest> pending = listPending(pickApprovals(random));

      final AppDependencies dependencies = await _pumpWith(
        tester,
        random,
        pending,
      );

      for (final ApprovalRequest request in pending) {
        final String? runLabel = _runLabelOf(dependencies, request);
        if (runLabel != null && request.action is! SignWorkflowAction) {
          expect(find.textContaining(runLabel), findsWidgets);
        }
      }
    }
  });

  testWidgets('test_describe_run_label_property_runless_rows_name_no_run', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(616505);
    for (int i = 0; i < _screenIterations; i += 1) {
      final ApprovalRequest request = pickOne(random, <ApprovalRequest>[
        deployApproval,
        withRun(deleteApproval, null),
      ]);

      await _pumpWith(tester, random, <ApprovalRequest>[request]);

      expectNoProblem(tester);
      expect(find.textContaining('#'), findsNothing);
    }
  });

  testWidgets('test_describe_run_label_property_unknown_runs_keep_the_'
      'row', (WidgetTester tester) async {
    final Random random = seededRandom(616506);
    for (int i = 0; i < _screenIterations; i += 1) {
      final ApprovalRequest request = withUnknownRun(
        pickOne(random, listPending(approvalPool)),
        random,
      );

      final AppDependencies dependencies = await _pumpWith(
        tester,
        random,
        <ApprovalRequest>[request],
      );

      expectNoProblem(tester);
      expect(find.text(_titleOf(dependencies, request)), findsWidgets);
      expect(find.text(reviewLabel), findsOneWidget);
    }
  });
}

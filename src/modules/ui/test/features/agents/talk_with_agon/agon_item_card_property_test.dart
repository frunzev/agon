import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_card.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/listed_tasks.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/person_step_dependencies.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const double _leastCardHeight = 40;

AgonItem _describeTask(Task task) {
  return AgonItem(
    kind: AgonItemKind.task,
    id: task.id.value,
    title: task.title,
  );
}

void main() {
  test('test_describe_item_state_property_a_missing_item_says_so', () {
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final AgonItemKind kind in AgonItemKind.values) {
      final AgonItem missing = AgonItem(
        kind: kind,
        id: 'missing',
        title: 'missing',
      );
      final StatusLabel state = describeItemState(missing, dependencies)!;
      expect(state.text, 'Not in this workspace');
    }
  });

  test('test_describe_item_state_property_says_what_a_task_waits_for', () {
    final AppDependencies dependencies = buildDependenciesWithQuestion(
      notes: const <RunNote>[],
    );
    final List<ListedTask> tasks = readListedTasks(dependencies);

    expect(
      tasks.where((ListedTask listed) => listed.question != null),
      hasLength(1),
    );
    for (final ListedTask listed in tasks) {
      final StatusLabel state = describeItemState(
        _describeTask(listed.task),
        dependencies,
      )!;

      final bool isAsking = listed.question != null;
      expect(state.text == 'Answer', isAsking, reason: listed.task.title);
      expect(state.icon == AppIconKind.person, isAsking);
      expect(
        state.text == 'Not started',
        !isAsking && listed.task.status == TaskStatus.toDo,
      );
    }
  });

  test(
    'test_describe_item_state_property_a_started_task_waits_first',
    () async {
      final AppDependencies dependencies = buildGalleryDependencies();
      final TaskRepository tasks = dependencies.taskRepository;
      final List<Task> startable = <Task>[
        for (final Task task in tasks.listTasks())
          if (task.status == TaskStatus.toDo) task,
      ];

      expect(startable, isNotEmpty);
      for (final Task task in startable) {
        await tasks.startTask(task.id);

        final StatusLabel state = describeItemState(
          _describeTask(task),
          dependencies,
        )!;
        expect(state.text, 'Waiting for a runner', reason: task.title);
        expect(state.icon, AppIconKind.clock);
      }
    },
  );

  test('test_describe_item_state_property_running_needs_a_runner', () {
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final Task task in dependencies.taskRepository.listTasks()) {
      final Run? latestRun = dependencies.taskRepository
          .listRuns(task.id)
          .firstOrNull;
      final StatusLabel state = describeItemState(
        _describeTask(task),
        dependencies,
      )!;

      if (state.text == 'Running') {
        expect(findCurrentStep(latestRun!).runner, isNotNull);
      }
    }
  });

  testWidgets('test_build_property_every_task_shows_its_state_and_opens', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270341);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final Task task in dependencies.taskRepository.listTasks()) {
      final AgonItem item = _describeTask(task);
      final List<AgonItem> opened = <AgonItem>[];
      final StatusLabel state = describeItemState(item, dependencies)!;
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: AgonItemCard(
          item: item,
          state: state,
          onOpened: () => opened.add(item),
        ),
      );

      await tester.tap(find.byType(AgonItemCard));

      expect(opened, <AgonItem>[item]);
      expect(find.text(task.title), findsOneWidget);
      expect(find.text(state.text), findsOneWidget);

      final Finder card = find.byType(AgonItemCard);
      final Finder kindIcon = find.byType(AppIcon).first;
      expect(
        tester.getSize(card).height,
        greaterThanOrEqualTo(_leastCardHeight),
      );
      expect(
        tester.widget<AppIcon>(kindIcon).color,
        tester.element(card).colors.ink,
      );
      expect(
        tester.getSize(kindIcon).width,
        AppSizes.iconFor(densityMeantByWidth(width)),
      );
      await tester.pumpWidget(const SizedBox.shrink());
    }
  });
}

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/agon/agon_item_card.dart';
import 'package:agent_orchestration/screens/shared/status_labels.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/widget_harness.dart';

AgonItem _describeTask(Task task) {
  return AgonItem(
    kind: AgonItemKind.task,
    id: task.id.value,
    title: task.title,
  );
}

void main() {
  test('test_describe_item_state_property_a_missing_item_is_deleted', () {
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final AgonItemKind kind in AgonItemKind.values) {
      final AgonItem missing = AgonItem(
        kind: kind,
        id: 'missing',
        title: 'missing',
      );
      expect(describeItemState(missing, dependencies)!.text, 'Deleted');
    }
  });

  testWidgets('test_build_property_every_task_shows_its_state_and_opens', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final Task task in dependencies.taskRepository.listTasks()) {
      final AgonItem item = _describeTask(task);
      final List<AgonItem> opened = <AgonItem>[];
      await pumpScrollableAtWidth(
        tester,
        width: phoneWidth,
        child: AgonItemCard(
          item: item,
          state: describeItemState(item, dependencies),
          onOpened: () => opened.add(item),
        ),
      );

      await tester.tap(find.byType(AgonItemCard));

      expect(opened, <AgonItem>[item]);
      expect(find.text(task.title), findsOneWidget);
      expect(
        find.text(buildTaskStatusLabel(task.status).text),
        findsOneWidget,
      );
      await tester.pumpWidget(const SizedBox.shrink());
    }
  });
}

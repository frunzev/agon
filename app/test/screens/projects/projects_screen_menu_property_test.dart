import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/screens/projects.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/lists/item_action.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';

import '../../support/item_menus.dart';
import '../../support/random_inputs.dart';
import '../support/row_menu_checks.dart';
import 'project_rows_inputs.dart';
import 'projects_page_inputs.dart';

const List<String> _projectLabels = <String>['Open', 'Delete'];
const String _confirmDeleteLabel = 'Delete project';

String _nameOf(Project project) => project.name;

List<ProjectId> _listProjectIds(ProjectsPage page) {
  return <ProjectId>[
    for (final Project project in listCurrentProjects(page)) project.id,
  ];
}

Finder _findProjectName(Project project) {
  return find.descendant(
    of: find.byType(ProjectsScreen),
    matching: find.text(project.name),
  );
}

List<ItemAction> _buildRecordingActions(Random random, List<String> chosen) {
  final int count = random.nextInt(4);
  return <ItemAction>[
    for (int index = 0; index < count; index += 1)
      ItemAction(
        label: 'Action $index',
        onSelected: () => chosen.add('$index'),
      ),
  ];
}

ListRowData _buildRandomProjectRow(
  Random random, {
  required List<ItemAction> menuActions,
  required VoidCallback onTap,
}) {
  final List<Project> projects = randomWorkspaceProjects(random);
  final Project project = projects.isEmpty
      ? Project(
          id: const ProjectId('menu-project'),
          workspaceId: const WorkspaceId('menu-workspace'),
          name: 'menu project',
          repositories: const <Repository>[],
          approvalPolicy: null,
        )
      : pickOne(random, projects);
  final RandomProjectWork work = randomProjectWork(random);

  return buildProjectRow(
    project: project,
    work: ProjectWork(tasks: work.tasks, runs: work.runs),
    now: galleryNow,
    onTap: onTap,
    menuActions: menuActions,
  );
}

typedef _ClickedProject = ({ProjectsPage page, Project project});

Future<_ClickedProject?> _openPageAndPickClickableProject(
  WidgetTester tester,
  Random random,
) async {
  final ProjectsPage page = await openProjectsPage(tester, random);
  final List<Project> clickable = listUniquelyTitled(
    listCurrentProjects(page),
    titleOf: _nameOf,
  );
  if (clickable.isEmpty) {
    return null;
  }
  return (page: page, project: pickOne(random, clickable));
}

void main() {
  testWidgets('test_projects_screen_build_row_property_every_project_offers_'
      'open_then_delete', (WidgetTester tester) async {
    final Random random = seededRandom(97301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ProjectsPage page = await openProjectsPage(tester, random);

      for (final Project project in listCurrentProjects(page)) {
        final ListRowData row = findListedRow(
          tester,
          screen: find.byType(ProjectsScreen),
          key: ValueKey<ProjectId>(project.id),
        );
        expect(readActionLabels(row), _projectLabels);
      }
    }
  });

  testWidgets('test_projects_screen_build_row_property_open_shows_the_'
      'clicked_project', (WidgetTester tester) async {
    final Random random = seededRandom(97302);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ClickedProject? clicked = await _openPageAndPickClickableProject(
        tester,
        random,
      );
      if (clicked == null) {
        continue;
      }

      await rightClick(tester, _findProjectName(clicked.project));
      expect(readMenuLabels(), _projectLabels);
      await chooseMenuEntry(tester, 'Open');

      expect(clicked.page.navigation.routes, <AppRoute>[
        projectsSectionRoute,
        ProjectRoute(clicked.project.id),
      ]);
    }
  });

  testWidgets('test_projects_screen_build_row_property_delete_confirms_'
      'before_removing_only_that_project', (WidgetTester tester) async {
    final Random random = seededRandom(97303);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ClickedProject? clicked = await _openPageAndPickClickableProject(
        tester,
        random,
      );
      if (clicked == null) {
        continue;
      }

      await expectMenuDeletionConfirmedFirst<ProjectId>(
        tester,
        rowTarget: _findProjectName(clicked.project),
        confirmationTitle: 'Delete ${clicked.project.name}?',
        confirmLabel: _confirmDeleteLabel,
        listIds: () => _listProjectIds(clicked.page),
        deletedId: clicked.project.id,
        navigation: clicked.page.navigation,
      );
    }
  });

  test('test_build_project_row_property_keeps_menu_actions_in_order', () {
    final Random random = seededRandom(97304);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> chosen = <String>[];
      final List<ItemAction> actions = _buildRecordingActions(random, chosen);
      final ListRowData row = _buildRandomProjectRow(
        random,
        menuActions: actions,
        onTap: () {},
      );
      expect(row.menuActions, actions);
    }
  });

  test('test_build_project_row_property_building_runs_no_action', () {
    final Random random = seededRandom(97305);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> chosen = <String>[];
      int taps = 0;
      _buildRandomProjectRow(
        random,
        menuActions: _buildRecordingActions(random, chosen),
        onTap: () => taps += 1,
      );
      expect(chosen, isEmpty);
      expect(taps, 0);
    }
  });

  test('test_build_project_row_property_tap_stays_apart_from_the_menu', () {
    final Random random = seededRandom(97306);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> chosen = <String>[];
      int taps = 0;
      final ListRowData row = _buildRandomProjectRow(
        random,
        menuActions: _buildRecordingActions(random, chosen),
        onTap: () => taps += 1,
      );

      row.onTap!();

      expect(taps, 1);
      expect(chosen, isEmpty);
    }
  });
}

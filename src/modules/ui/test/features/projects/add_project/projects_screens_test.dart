import 'dart:math';

import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/random_width_app_routes.dart';
import '../../../support/widget_harness.dart';

const SectionRoute _projectsRoute = SectionRoute(AppSection.projects);

const String _workspaceLinkText = 'acme workspace';

void main() {
  testWidgets(
    'test_projects_screen_property_workspace_link_only_when_narrow',
    (WidgetTester tester) async {
      final Random random = seededRandom(9002);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final double width = randomWidth(
          random,
          least: narrowestWidth,
          most: widestWidth,
        );
        final bool isNarrow = width < LayoutSize.mediumMinimumWidth;
        await pumpApp(
          tester,
          size: Size(width, desktopHeight),
          route: _projectsRoute,
          dependencies: buildGalleryDependencies(),
        );

        expect(
          find.text(_workspaceLinkText),
          isNarrow ? findsOne : findsNothing,
          reason: 'at $width',
        );
      }
    },
  );

  testWidgets('test_project_screens_fuzz_property_render_at_any_width', (
    WidgetTester tester,
  ) async {
    await expectAppRoutesRenderAtRandomWidths(
      tester,
      seed: 9001,
      routes: <AppRoute>[
        _projectsRoute,
        const WorkspaceSwitcherRoute(),
        const AgonWorkRoute(AppSection.projects),
        const ProjectRoute(GalleryProjectIds.acmeApp),
      ],
    );
  });
}

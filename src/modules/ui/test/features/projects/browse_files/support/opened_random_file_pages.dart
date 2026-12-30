import 'dart:math';

import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../files_screen_pumps.dart';
import '../files_screen_scenarios.dart';
import '../repository_file_screen_steps.dart';

typedef OpenedFilePage = ({FilePage page, AppNavigation navigation});

typedef FilePageWithPickedRepository = ({
  AppNavigation navigation,
  Repository picked,
});

typedef FilePageWithPickedBranch = ({
  FilePage page,
  AppNavigation navigation,
  String branch,
});

Future<OpenedFilePage> openRandomStackedFilePage(
  WidgetTester tester,
  Random random,
) async {
  final FilePage page = randomFilePage(random);
  final AppNavigation navigation = await openStackedFilePage(
    tester,
    page: page,
    size: randomLargeScreenSize(random),
  );
  return (page: page, navigation: navigation);
}

Future<OpenedFilePage> openRandomFilePageAbove(
  WidgetTester tester,
  Random random, {
  required List<AppRoute> routesBelow,
}) async {
  final FilePage page = randomFilePage(random);
  final AppNavigation navigation = await openFilePageThrough(
    tester,
    page: page,
    size: randomLargeScreenSize(random),
    routes: <AppRoute>[...routesBelow, page.$2],
  );
  return (page: page, navigation: navigation);
}

Repository pickRandomRepository(
  WidgetTester tester,
  Random random,
  FilePage page,
) {
  final Repository picked = pickOne(random, page.$1.project.repositories);
  pickRepository(tester, picked.address);
  return picked;
}

Future<FilePageWithPickedRepository> openStackedPageAndPickRepository(
  WidgetTester tester,
  Random random,
) async {
  final OpenedFilePage opened = await openRandomStackedFilePage(
    tester,
    random,
  );
  final Repository picked = pickRandomRepository(tester, random, opened.page);
  return (navigation: opened.navigation, picked: picked);
}

Future<FilePageWithPickedBranch> openStackedPageAndPickBranch(
  WidgetTester tester,
  Random random,
) async {
  final OpenedFilePage opened = await openRandomStackedFilePage(
    tester,
    random,
  );
  final String branch = pickOne(random, listBranchesOf(opened.page.$1));
  pickBranch(tester, branch);
  return (page: opened.page, navigation: opened.navigation, branch: branch);
}

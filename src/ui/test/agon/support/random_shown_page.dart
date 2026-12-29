import 'dart:math';

import 'package:agent_orchestration/agon/agon_shown_page.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';

import '../../support/random_inputs.dart';

String addRandomShownPage(
  Random random,
  String words,
  AppDependencies dependencies,
) {
  return addShownPage(
    message: words,
    route: SectionRoute(pickOne(random, AppSection.values)),
    dependencies: dependencies,
  );
}

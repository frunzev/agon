import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/shown_text_colors.dart';
import 'gherkin/scenario_running.dart';

typedef AppearanceUiStep = StepDefinition<AppearanceUiWorld>;

final class AppearanceUiWorld {
  AppearanceUiWorld({required this.tester, required this.section});

  final WidgetTester tester;
  final AppSection section;
  late AppNavigation navigation;
  List<ShownText> shownTexts = const <ShownText>[];
  List<String> hints = const <String>[];

  Future<void> useSystemAppearance(Brightness brightness) async {
    tester.platformDispatcher.platformBrightnessTestValue = brightness;
    addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
    await pumpFrames(tester);
  }

  Future<void> openApp(AppRoute route, {Size size = desktopSize}) async {
    await tester.pumpWidget(const SizedBox.shrink());
    navigation = await pumpApp(
      tester,
      size: size,
      route: route,
      dependencies: buildGalleryDependencies(),
    );
  }

  Future<void> openSection(AppSection nextSection) async {
    navigation.openSection(SectionRoute(nextSection));
    await pumpFrames(tester);
  }
}

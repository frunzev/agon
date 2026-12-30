import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/shown_text_colors.dart';
import 'gherkin/scenario_running.dart';

typedef AppearanceUiStep = StepDefinition<AppearanceUiWorld>;

final class AppearanceUiWorld {
  AppearanceUiWorld({required this.tester, required this.section});

  final WidgetTester tester;
  final AppSection section;
  final FakeAppearanceStore appearanceStore = FakeAppearanceStore();
  AppDependencies dependencies = buildGalleryDependencies();
  late AppNavigation navigation;
  late Brightness shownBrightness;
  late AppRoute itemPage;
  Size windowSize = desktopSize;
  int pointedFillsBefore = 0;
  int pointedFillsAfter = 0;
  List<ShownText> shownTexts = const <ShownText>[];
  List<String> hints = const <String>[];

  Future<void> useSystemAppearance(Brightness brightness) async {
    tester.platformDispatcher.platformBrightnessTestValue = brightness;
    addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
    await pumpFrames(tester);
  }

  Future<void> rememberAppearance(Appearance appearance) {
    return appearanceStore.saveAppearance(appearance);
  }

  Future<void> openApp(AppRoute route, {Size size = desktopSize}) async {
    await tester.pumpWidget(const SizedBox.shrink());
    dependencies = replaceRepositories(
      dependencies,
      appearanceSetting: await AppearanceSetting.load(appearanceStore),
    );
    navigation = await pumpApp(
      tester,
      size: size,
      route: route,
      dependencies: dependencies,
    );
  }

  Future<void> openSection(AppSection nextSection) async {
    navigation.openSection(SectionRoute(nextSection));
    await pumpFrames(tester);
  }
}

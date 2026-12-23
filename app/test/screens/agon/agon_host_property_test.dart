import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/screens/agon/agon_frame.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/agon_item_arguments.dart';
import '../../support/app_harness.dart';
import '../../support/chat_composer_harness.dart';
import '../../support/scripted_agon.dart';

int _countFrames(AgonPlacement placement) {
  return switch (placement) {
    AgonPlacement.popup || AgonPlacement.panel => 1,
    AgonPlacement.both => 2,
  };
}

void main() {
  testWidgets('test_choose_placement_property_the_choice_is_kept', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = buildGalleryDependencies();
    final AppNavigation navigation = await pumpApp(
      tester,
      size: desktopSize,
      route: const SectionRoute(AppSection.tasks),
      dependencies: dependencies,
    );
    navigation.openAgon();
    await pumpFrames(tester);

    for (final AgonPlacement placement in <AgonPlacement>[
      ...AgonPlacement.values,
      ...AgonPlacement.values.reversed,
    ]) {
      tester
          .widget<SelectField<AgonPlacement>>(
            find.byType(SelectField<AgonPlacement>).first,
          )
          .onChanged(placement);
      await pumpFrames(tester);

      expect(
        find.byType(AgonFrame),
        findsNWidgets(_countFrames(placement)),
        reason: placement.name,
      );
      expect(await dependencies.agonPlacementStore.readPlacement(), placement);
    }
  });

  testWidgets('test_build_property_on_phones_agon_shares_the_screen', (
    WidgetTester tester,
  ) async {
    for (final AppSection section in AppSection.values) {
      await tester.pumpWidget(const SizedBox.shrink());
      final AppNavigation navigation = await pumpApp(
        tester,
        size: phoneSize,
        route: SectionRoute(section),
        dependencies: buildGalleryDependencies(),
      );
      expect(find.byType(AgonFrame), findsNothing);

      navigation.openAgon();
      await pumpFrames(tester);

      final Rect frame = tester.getRect(find.byType(AgonFrame));
      expect(frame.width, phoneSize.width, reason: section.name);
      expect(frame.top, greaterThan(0), reason: section.name);
      expect(
        frame.bottom,
        lessThanOrEqualTo(phoneSize.height),
        reason: section.name,
      );
      expect(find.byType(SelectField<AgonPlacement>), findsNothing);
    }
  }, variant: TargetPlatformVariant.only(TargetPlatform.android));

  testWidgets('test_open_item_property_deleted_items_are_explained', (
    WidgetTester tester,
  ) async {
    final ScriptedAgon agon = ScriptedAgon();
    final AppDependencies dependencies = agon.joinTo(
      buildGalleryDependencies(),
    );
    final AgonItem rule = await saveAgonItem(
      kind: AgonItemKind.rule,
      title: 'Never push',
      dependencies: dependencies,
    );
    final AppNavigation navigation = await pumpApp(
      tester,
      size: desktopSize,
      route: const SectionRoute(AppSection.tasks),
      dependencies: dependencies,
    );
    agon.answerNext(
      writeAgonReply('', <JsonObject>[
        <String, Object?>{
          'command': 'open',
          'kind': rule.kind.wireName,
          'id': rule.id,
        },
      ]),
    );
    navigation.openAgon();
    await pumpFrames(tester);
    await tester.enterText(findComposerField(), 'show the rule');
    await tester.pump();
    await tester.tap(find.text('Send'));
    await pumpFrames(tester);
    navigation.openSection(const SectionRoute(AppSection.tasks));
    await dependencies.ruleRepository.deleteRule(RuleId(rule.id));
    await pumpFrames(tester);

    await tester.tap(find.text(rule.title));
    await pumpFrames(tester);

    expect(navigation.currentRoute, const SectionRoute(AppSection.tasks));
    expect(find.textContaining(rule.id), findsWidgets);
  });
}

import 'dart:math';

import 'package:agent_orchestration/features/main_window/settings/computer_permissions_section.dart';
import 'package:agent_orchestration/shared/data/models/computer_permission.dart';
import 'package:agent_orchestration/shared/data/repository/computer_permission_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import 'support/protected_files_section_harness.dart';
import 'support/saved_switch_harness.dart';

const int _mostTaps = 4;

final class _RefusingPermissions implements ComputerPermissionRepository {
  const _RefusingPermissions(this.reason);

  final String reason;

  @override
  Future<bool> readIsAllowed(ComputerPermission permission) async {
    throw PeopleFacingRefusal(reason);
  }

  @override
  Future<void> choosePermission(
    ComputerPermission permission, {
    required bool isAllowed,
  }) async {
    throw PeopleFacingRefusal(reason);
  }
}

Future<void> _pumpSection(
  WidgetTester tester,
  Random random,
  ComputerPermissionRepository permissions,
) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    tester,
    width: randomSectionWidth(random),
    child: ComputerPermissionsSection(
      computerPermissionRepository: permissions,
    ),
  );
  await pumpFrames(tester);
}

void main() {
  testWidgets('test_computer_permissions_section_property_each_switch_saves_'
      'its_own_choice', (WidgetTester tester) async {
    final Random random = seededRandom(1811601);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Set<ComputerPermission> expected = <ComputerPermission>{
        for (final ComputerPermission permission in ComputerPermission.values)
          if (random.nextBool()) permission,
      };
      final FakeComputerPermissionRepository permissions =
          FakeComputerPermissionRepository(allowed: expected);
      await _pumpSection(tester, random, permissions);

      for (int j = 0; j < random.nextInt(_mostTaps); j += 1) {
        final ComputerPermission tapped = pickOne(
          random,
          ComputerPermission.values,
        );
        await tapSwitch(tester, describeComputerPermission(tapped));
        if (!expected.remove(tapped)) {
          expected.add(tapped);
        }
      }

      expect(permissions.allowed, expected);
      for (final ComputerPermission permission in ComputerPermission.values) {
        expect(
          readSwitch(tester, describeComputerPermission(permission)).value,
          expected.contains(permission),
        );
        expect(find.text(describePermissionRisk(permission)), findsOneWidget);
      }
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_computer_permissions_section_property_never_guesses_a_'
      'choice', (WidgetTester tester) async {
    final Random random = seededRandom(1811602);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String reason = randomWordPhrase(random);

      await _pumpSection(tester, random, _RefusingPermissions(reason));

      for (final ComputerPermission permission in ComputerPermission.values) {
        final String label = describeComputerPermission(permission);
        expect(findSwitch(label), findsNothing);
      }
      expect(
        find.textContaining(reason),
        findsNWidgets(ComputerPermission.values.length),
      );
    }
  });
}

import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/project.dart';

import '../../support/form_finders.dart';
import '../../support/random_inputs.dart';
import 'project_repositories_editor_inputs.dart';
import '../support/refused_action_properties.dart';
import 'support/repository_change_pages.dart';

Future<RepositoryChangePage> _openAddDialog(
  WidgetTester tester,
  Random random, {
  required String? refusalMessage,
}) async {
  final RepositoryChangePage page = await pumpRepositoryChangePage(
    tester,
    random,
    refusalMessage: refusalMessage,
  );
  await tapButtonLabelled(tester, 'Add repo');
  return page;
}

Future<void> _addTyped(WidgetTester tester, String address) async {
  await enterFieldText(tester, label: 'Address', text: address);
  await tapButtonLabelled(tester, 'Add repo');
}

void main() {
  testWidgets('test_save_repository_property_refusal_keeps_the_dialog', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1052001);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RepositoryChangePage dialog = await _openAddDialog(
        tester,
        random,
        refusalMessage: 'refused $i',
      );
      final String address = randomCanonicalHostedAddress(random);
      await _addTyped(tester, address);

      await tapButtonLabelled(tester, 'Close');

      expect(find.text('Add repo to ${dialog.project.name}'), findsOneWidget);
      expect(find.textContaining('refused $i'), findsNothing);
      expect(findFieldText('Address', address), findsOneWidget);
    }
  });

  testWidgets('test_save_repository_property_refusal_names_the_project', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1052002);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RepositoryChangePage dialog = await _openAddDialog(
        tester,
        random,
        refusalMessage: 'no $i',
      );

      await _addTyped(tester, randomCanonicalHostedAddress(random));

      expect(
        find.text('Add repo to ${dialog.project.name}'),
        findsNWidgets(2),
      );
      expect(find.textContaining('no $i'), findsOneWidget);
    }
  });

  testWidgets('test_save_repository_property_success_closes_and_adds', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1052003);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RepositoryChangePage dialog = await _openAddDialog(
        tester,
        random,
        refusalMessage: null,
      );
      final bool isReadOnly = random.nextBool();
      if (isReadOnly) {
        await tapVisible(tester, find.text('Read').last);
        await tester.pump();
      }
      final String address = '${randomCanonicalHostedAddress(random)}-new';

      await _addTyped(tester, address);

      final Repository added = dialog.repository
          .findProject(dialog.project.id)
          .repositories
          .last;
      expect(find.text('Add repo to ${dialog.project.name}'), findsNothing);
      expect(added.address, address);
      expect(
        added.agentAccess,
        isReadOnly ? AgentAccess.readOnly : AgentAccess.pushAfterApproval,
      );
    }
  });
}

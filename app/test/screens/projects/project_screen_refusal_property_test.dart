import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/screens/projects.dart';

import '../../support/form_finders.dart';
import '../../support/random_inputs.dart';
import 'project_repositories_editor_inputs.dart';
import '../support/refused_action_properties.dart';
import 'support/repository_change_pages.dart';

List<String> _listStoredAddresses(RepositoryChangePage page) {
  return <String>[
    for (final Repository repository
        in page.repository.findProject(page.project.id).repositories)
      repository.address,
  ];
}

Future<void> _typeAddressAndAdd(WidgetTester tester, String text) async {
  await tapButtonLabelled(tester, 'Add repo');
  await enterFieldText(tester, label: 'Address', text: text);
  await tapButtonLabelled(tester, 'Add repo');
}

void main() {
  testWidgets('test_build_page_property_add_repo_refusal_is_shown', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String message = 'refused add $i';
      final RepositoryChangePage page = await pumpRepositoryChangePage(
        tester,
        random,
        refusalMessage: message,
      );
      final List<String> before = _listStoredAddresses(page);

      await _typeAddressAndAdd(tester, randomCanonicalHostedAddress(random));

      expect(tester.takeException(), isNull);
      expect(find.textContaining(message), findsOneWidget);
      expect(_listStoredAddresses(page), before);
    }
  });

  testWidgets('test_build_page_property_add_repo_refuses_listed_repos', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1051202);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RepositoryChangePage page = await pumpRepositoryChangePage(
        tester,
        random,
        refusalMessage: 'never asked',
      );
      final List<String> hosted = <String>[
        for (final String address in _listStoredAddresses(page))
          if (!address.startsWith('local:')) address,
      ];
      if (hosted.isEmpty) {
        continue;
      }

      await _typeAddressAndAdd(
        tester,
        randomSpellingOf(random, pickOne(random, hosted)).trim(),
      );

      expect(find.text(repositoryAlreadyAddedProblem), findsOneWidget);
      expect(find.textContaining('never asked'), findsNothing);
    }
  });

  testWidgets('test_build_repository_row_property_remove_refusal_keeps_'
      'the_repo', (WidgetTester tester) async {
    final Random random = seededRandom(1051203);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String message = 'refused removal $i';
      final RepositoryChangePage page = await pumpRepositoryChangePage(
        tester,
        random,
        refusalMessage: message,
      );
      final List<String> before = _listStoredAddresses(page);
      if (before.isEmpty) {
        continue;
      }

      await tapButtonLabelled(tester, 'Remove');
      await tapButtonLabelled(tester, 'Remove repo');

      expect(tester.takeException(), isNull);
      expect(find.textContaining(message), findsOneWidget);
      expect(_listStoredAddresses(page), before);
    }
  });
}

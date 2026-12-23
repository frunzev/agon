import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/agon/agon_shown_page.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';

JsonObject _readShownPage(AppRoute route) {
  final AppDependencies dependencies = buildGalleryDependencies();
  final String message = addShownPage(
    message: 'explain this',
    route: route,
    dependencies: dependencies,
  );
  return decodeObject(jsonDecode(message.substring(message.indexOf('{'))));
}

void main() {
  test('test_read_user_words_property_gets_back_what_the_user_wrote', () {
    final Random random = seededRandom(90131);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (int i = 0; i < propertyIterations; i += 1) {
      final String words = randomText(random);
      final String message = addShownPage(
        message: words,
        route: SectionRoute(pickOne(random, AppSection.values)),
        dependencies: dependencies,
      );

      expect(readUserWords(message), words);
      expect(readUserWords(words), words);
    }
  });

  test('test_add_shown_page_property_every_section_is_named', () {
    for (final AppSection section in AppSection.values) {
      expect(_readShownPage(SectionRoute(section)), <String, Object?>{
        'section': section.label,
      });
      expect(_readShownPage(AgonWorkRoute(section)), <String, Object?>{
        'section': section.label,
        'page': 'your draft',
      });
    }
  });
}

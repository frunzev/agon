import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../../shared/content/markdown_view_inputs.dart';
import '../markdown_nesting_inputs.dart';

const int _largestDepthPastTheIndentCap = 8;

typedef RandomNestedList = ({int depth, String text});

List<String> randomListMarkersUpTo(Random random, int deepest) {
  final int depth = 1 + random.nextInt(deepest);
  return randomListMarkers(random, depth);
}

List<String> randomListMarkersPastTheIndentCap(Random random) {
  final int extraDepth = random.nextInt(_largestDepthPastTheIndentCap);
  return randomListMarkers(random, deepestIndentedLevel + 1 + extraDepth);
}

RandomNestedList randomNestedList(Random random) {
  final List<String> markers = randomListMarkersUpTo(random, deepestNesting);
  final String text = nestMarkdownList(markers, isLoose: random.nextBool());
  return (depth: markers.length, text: text);
}

Future<void> pumpTightMarkdownList(
  WidgetTester tester,
  Random random,
  List<String> markers,
) async {
  await pumpMarkdown(
    tester,
    random,
    nestMarkdownList(markers, isLoose: false),
  );
}

Future<void> pumpLooseMarkdownList(
  WidgetTester tester,
  Random random,
  List<String> markers,
) async {
  await pumpMarkdown(tester, random, nestMarkdownList(markers, isLoose: true));
}

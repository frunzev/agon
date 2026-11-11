import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/screens/task_run/run_facts_section.dart';
import 'package:agent_orchestration/widgets/fact_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';

import '../../support/random_inputs.dart';
import '../../support/sample_runners.dart';
import '../../support/widget_harness.dart';
import '../chat/support/random_chat_conversations.dart';

const String _panelTitle = 'This run';
const String _noSessionYet = 'Not started yet';
const int _largestFactCount = 12;
const String _sessionSymbols = '0123456789abcdef';
const int _longestSession = 40;
final RegExp _sentenceSpacing = RegExp(r'\s\s|^\s|\s$');

Runner _runnerReaching(List<String> hosts) {
  final Runner base = buildOnlineRunnerOn(GalleryDeviceIds.macStudio);
  return Runner(
    deviceId: base.deviceId,
    labels: base.labels,
    slotsTotal: base.slotsTotal,
    slotsBusy: base.slotsBusy,
    link: base.link,
    online: base.online,
    acceptingNewRuns: base.acceptingNewRuns,
    offers: base.offers,
    allowedHosts: hosts,
  );
}

List<String> _randomHosts(Random random) {
  return <String>[
    for (int i = 0; i < random.nextInt(5); i += 1)
      pickOne(random, <String>[
        'github.com',
        'api.anthropic.com',
        'gitlab.com',
        'pypi.org',
        'host$i.example.com',
      ]),
  ];
}

List<String> _readMonospaceTexts(List<TextSegment> segments) {
  return <String>[
    for (final TextSegment segment in segments)
      if (segment.face == TextFace.monospace) segment.text,
  ];
}

List<Fact> _randomFacts(Random random) {
  return <Fact>[
    for (int index = 0; index < random.nextInt(_largestFactCount); index += 1)
      Fact(
        term: 'term $index',
        description: <TextSegment>[TextSegment(randomChatText(random))],
      ),
  ];
}

String _randomSession(Random random) {
  final int length = random.nextInt(_longestSession);
  final StringBuffer session = StringBuffer();
  for (int i = 0; i < length; i += 1) {
    session.write(pickOne(random, _sessionSymbols.split('')));
  }
  return session.toString();
}

Future<void> _pumpSection(
  WidgetTester tester,
  Random random,
  RunFactsSection section,
) {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  return pumpScrollableAtWidth(tester, width: width, child: section);
}

void main() {
  test('test_describe_run_sandbox_property_reads_as_full_sentences', () {
    for (final AgentPlace place in AgentPlace.values) {
      final String description = describeRunSandbox(place);
      final String firstLetter = description.substring(0, 1);

      expect(description, endsWith('.'));
      expect(firstLetter, firstLetter.toUpperCase());
      expect(_sentenceSpacing.hasMatch(description), isFalse);
      expect(describeRunSandbox(place), description);
    }
  });

  test('test_describe_run_sandbox_property_names_where_the_agent_runs', () {
    final String container = describeRunSandbox(AgentPlace.container);
    final String onRunner = describeRunSandbox(AgentPlace.localProcess);

    expect(container.toLowerCase(), contains('container'));
    expect(onRunner.toLowerCase(), isNot(contains('container')));
    expect(onRunner.toLowerCase(), contains('runner'));
  });

  test('test_build_runner_facts_property_can_reach_lists_every_host_in_'
      'order', () {
    final Random random = seededRandom(97601);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> hosts = _randomHosts(random);

      final List<Fact> facts = buildRunnerFacts(
        runner: _runnerReaching(hosts),
        place: AgentPlace.container,
      );

      expect(facts.last.term, 'Can reach');
      expect(_readMonospaceTexts(facts.last.description), hosts);
    }
  });

  test('test_build_runner_facts_property_agents_on_the_runner_get_no_host_'
      'limits', () {
    final Random random = seededRandom(97602);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Runner runner = _runnerReaching(_randomHosts(random));

      final List<Fact> facts = buildRunnerFacts(
        runner: runner,
        place: AgentPlace.localProcess,
      );

      expect(facts, hasLength(1));
      expect(facts.single.term, 'Sandbox');
      expect(_readMonospaceTexts(facts.single.description), isEmpty);
    }
  });

  test('test_describe_session_fact_property_no_session_reads_not_started', () {
    final Fact fact = describeSessionFact(null);

    expect(fact.term, 'Session');
    expect(fact.description.single.text, _noSessionYet);
    expect(fact.description.single.face, isNot(TextFace.monospace));
  });

  test('test_describe_session_fact_property_session_shows_in_monospace', () {
    final Random random = seededRandom(97609);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String session = _randomSession(random);

      final Fact fact = describeSessionFact(session);

      expect(fact.term, 'Session');
      expect(fact.description, hasLength(1));
      expect(fact.description.single.face, TextFace.monospace);
    }
  });

  test('test_describe_session_fact_property_differs_from_no_session', () {
    final Random random = seededRandom(97610);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String session = '${_randomSession(random)}f';

      final Fact fact = describeSessionFact(session);

      expect(fact.description.single.text, isNot(_noSessionYet));
      expect(fact.description.single.text, isNotEmpty);
    }
  });

  testWidgets('test_run_facts_section_build_property_title_then_every_fact', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97611);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<Fact> facts = _randomFacts(random);

      await _pumpSection(tester, random, RunFactsSection(facts: facts));

      double previousTop = tester.getRect(find.text(_panelTitle)).top;
      for (final Fact fact in facts) {
        final double top = tester.getRect(find.text(fact.term)).top;
        expect(top, greaterThan(previousTop));
        previousTop = top;
      }
    }
  });

  testWidgets('test_run_facts_section_constructor_property_keeps_the_facts', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97612);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<Fact> facts = _randomFacts(random);

      final RunFactsSection section = RunFactsSection(facts: facts);
      await _pumpSection(tester, random, section);

      final FactList shown = tester.widget<FactList>(find.byType(FactList));
      expect(identical(section.facts, facts), isTrue);
      expect(identical(shown.facts, facts), isTrue);
    }
  });

  testWidgets('test_run_facts_section_build_property_never_overflows', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(97613);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      await _pumpSection(
        tester,
        random,
        RunFactsSection(facts: _randomFacts(random)),
      );

      expect(tester.takeException(), isNull);
    }
  });
}

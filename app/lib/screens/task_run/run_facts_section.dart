import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/presentation/host_text.dart';
import 'package:agent_orchestration/presentation/identifier_text.dart';
import 'package:agent_orchestration/widgets/fact_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_section.dart';

const String _noSessionYet = 'Not started yet';

String describeRunSandbox(AgentPlace place) {
  switch (place) {
    case AgentPlace.container:
      return 'New container for this run. Sees only its workspace.';
    case AgentPlace.localProcess:
      return 'Runs on the runner itself, inside its workspace folder.';
  }
}

List<Fact> buildRunnerFacts({
  required Runner? runner,
  required AgentPlace place,
}) {
  final Fact sandboxFact = Fact(
    term: 'Sandbox',
    description: <TextSegment>[TextSegment(describeRunSandbox(place))],
  );

  if (runner == null || place != AgentPlace.container) {
    return <Fact>[sandboxFact];
  }

  return <Fact>[
    sandboxFact,
    Fact(
      term: 'Can reach',
      description: describeContainerNetwork(runner.allowedHosts),
    ),
  ];
}

Fact describeSessionFact(String? session) {
  return Fact(
    term: 'Session',
    description: <TextSegment>[
      if (session == null)
        const TextSegment(_noSessionYet)
      else
        TextSegment.monospace(shortenIdentifier(session)),
    ],
  );
}

class RunFactsSection extends StatelessWidget {
  const RunFactsSection({required this.facts, super.key});

  final List<Fact> facts;

  @override
  Widget build(BuildContext context) {
    return PageSection(
      title: 'This run',
      children: <Widget>[FactList(facts: facts)],
    );
  }
}

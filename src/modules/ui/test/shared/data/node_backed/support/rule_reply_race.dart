import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    show encodeScope;
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../../support/random_inputs.dart';
import '../../fakes/support/rule_inputs.dart';
import '../../fakes/support/simulated_scoped_rules.dart';
import '../../fakes/support/workspace_scope_inputs.dart';
import 'announced_rule_repositories.dart';
import 'other_workspace_picks.dart';
import 'out_of_order_replies.dart';
import 'simulated_catalog_node.dart';
import 'simulated_workspace_nodes.dart';

const List<String> _workspaceNames = <String>['home', 'lab', 'studio'];
const int _largestSeededRuleCount = 6;
const node.AreaChanged _rulesChanged = node.AreaChanged(
  area: node.ChangeArea.rules,
);

typedef RuleReplyRace = ({
  SimulatedCatalogNode node,
  OutOfOrderReplyTransport transport,
  AnnouncingNodeAnswer announcements,
  NodeBackedWorkspaceRepository workspaces,
  NodeBackedRuleRepository rules,
  List<WorkspaceId> workspaceIds,
  PendingRaceWork pendingWork,
});

Future<RuleReplyRace> openRuleReplyRace(Random random) async {
  final SimulatedWorkspaceNode seeded = buildSimulatedWorkspaceNode(
    _workspaceNames,
  );
  seedSimulatedRules(
    random: random,
    simulated: seeded.node,
    workspaceIds: seeded.workspaceIds,
    count: random.nextInt(_largestSeededRuleCount),
  );
  final AnnouncedRuleRepositories held = await openHeldRuleRepositories(
    answer: seeded.node.answer,
    random: random,
  );
  return (
    node: seeded.node,
    transport: held.transport,
    announcements: held.announcements,
    workspaces: held.workspaces,
    rules: held.rules,
    workspaceIds: seeded.workspaceIds,
    pendingWork: PendingRaceWork(),
  );
}

RuleDraft randomRaceRuleDraft(Random random, RuleReplyRace race) {
  return RuleDraft(
    title: 'Rule ${randomWordPhrase(random)}x',
    details: randomText(random),
    scope: randomScopeOver(random, race.workspaceIds),
  );
}

RuleId? pickListedRuleId(Random random, RuleReplyRace race) {
  final List<Rule> listed = race.rules.listRules();
  if (listed.isEmpty) {
    return null;
  }
  return pickOne(random, listed).id;
}

void editRuleElsewhere(Random random, RuleReplyRace race) {
  if (race.node.rules.isEmpty) {
    return;
  }
  final Map<String, Object?> record = pickOne(random, race.node.rules);
  final RuleDraft draft = randomRaceRuleDraft(random, race);
  record['title'] = draft.title;
  record['details'] = draft.details;
  record['scope'] = encodeScope(draft.scope);
  record['enabled'] = random.nextBool();
  announceRuleChange(race);
}

void deleteRuleElsewhere(Random random, RuleReplyRace race) {
  if (race.node.rules.isEmpty) {
    return;
  }
  race.node.rules.remove(pickOne(random, race.node.rules));
  announceRuleChange(race);
}

void switchWorkspaceInRace(Random random, RuleReplyRace race) {
  final WorkspaceId otherWorkspaceId = pickAnotherWorkspaceId(
    random,
    race.workspaces,
  );
  race.pendingWork.start(race.workspaces.switchWorkspace(otherWorkspaceId));
}

void announceRuleChange(RuleReplyRace race) {
  race.pendingWork.start(race.rules.applyChange(_rulesChanged));
}

void deliverWaitingAnnouncement(RuleReplyRace race) {
  if (race.announcements.waitingAnnouncements == 0) {
    return;
  }
  race.announcements.takeAnnouncement();
  announceRuleChange(race);
}

Future<void> _releaseEverything(RuleReplyRace race) {
  return releaseRepliesAndAnnouncements(
    transport: race.transport,
    announcements: race.announcements,
    deliverAnnouncement: () => announceRuleChange(race),
  );
}

Future<List<String>> finishRuleReplyRace(RuleReplyRace race) async {
  await _releaseEverything(race);
  await race.pendingWork.finish();
  await _releaseEverything(race);
  return describeSortedRules(race.rules.listRules());
}

Future<List<String>> reloadRulesFrom(
  NodeCommandChannel channel,
  NodeBackedWorkspaceRepository workspaces,
) async {
  final NodeBackedRuleRepository reloaded = NodeBackedRuleRepository(
    channel: channel,
    workspaceRepository: workspaces,
  );
  await reloaded.load();
  final List<String> listing = describeSortedRules(reloaded.listRules());
  reloaded.dispose();
  return listing;
}

List<String> describeSortedRules(List<Rule> rules) {
  final List<String> described = <String>[
    for (final Rule rule in rules)
      '${rule.id.value} ${describeRuleContent(rule)}',
  ];
  described.sort();
  return described;
}

void closeRuleReplyRace(RuleReplyRace race) {
  race.rules.dispose();
  race.workspaces.dispose();
}

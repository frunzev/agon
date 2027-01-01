import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_session.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/agon_item_arguments.dart';
import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';
import '../../../../support/gallery/gallery_moments.dart';
import '../../../../support/scripted_agon.dart';
import 'agon_worker_rig.dart';

const Duration _typingStep = Duration(milliseconds: 500);
const int _typingSteps = 60;

final class SteppingClock implements Clock {
  int _steps = 0;

  @override
  DateTime now() {
    _steps += 1;
    return galleryNow.add(Duration(microseconds: _steps));
  }

  @override
  Duration utcOffsetAt(DateTime moment) => galleryNow.timeZoneOffset;
}

final class AgonPlace {
  AgonPlace(AppDependencies dependencies)
    : session = AgonSession(dependencies: dependencies);

  final AppNavigation navigation = AppNavigation(initialRoute: agonRigStart);
  final AgonSession session;

  bool get showsWork => navigation.currentRoute != agonRigStart;

  Future<void> write(String text) {
    return session.sendUserMessage(text, navigation: navigation);
  }
}

final class SharedAgonChat {
  SharedAgonChat() {
    _earlierRuleCount = dependencies.ruleRepository.listRules().length;
  }

  final ScriptedAgon agon = ScriptedAgon();
  late final AppDependencies dependencies = agon.joinTo(
    replaceRepositories(buildGalleryDependencies(), clock: SteppingClock()),
  );
  late final int _earlierRuleCount;

  FakeAgonRepository get chat {
    return dependencies.agonRepository as FakeAgonRepository;
  }

  FakeAgonProgressStore get progress {
    return dependencies.agonProgressStore as FakeAgonProgressStore;
  }

  int get newRuleCount => newRuleTitles.length;

  List<String> get newRuleTitles {
    final List<Rule> rules = dependencies.ruleRepository.listRules();
    return <String>[
      for (final Rule rule in rules.skip(_earlierRuleCount)) rule.title,
    ];
  }

  List<AgonResult> get heardResults {
    return <AgonResult>[
      for (final String message in agon.receivedMessages)
        if (readAgonNote(message) case final AgonResultsNote note)
          ...note.results,
    ];
  }

  List<String?> get heardTitles {
    return <String?>[
      for (final AgonResult result in heardResults) result.item?.title,
    ];
  }

  Future<void> writeWhileAgonWorks(AgonPlace place, String text) async {
    agon.keepWorking();
    await place.write(text);
  }

  Future<void> answerWithNewRules(WidgetTester tester, int ruleCount) async {
    expect(newRuleCount, 0);
    chat.answerNow(writeRuleAnswer(ruleCount, dependencies));
    await letAgonWork(tester);
  }
}

String writeRuleAnswer(int ruleCount, AppDependencies dependencies) {
  return writeRulesAnswer(<String>[
    for (int rule = 0; rule < ruleCount; rule += 1) 'Rule $rule',
  ], dependencies);
}

String writeRulesAnswer(List<String> titles, AppDependencies dependencies) {
  return writeAgonReply('On it.', <JsonObject>[
    for (final String title in titles)
      <String, Object?>{
        'command': 'create_rule',
        ...buildAgonItemArguments(
          kind: AgonItemKind.rule,
          title: title,
          dependencies: dependencies,
        ),
      },
  ]);
}

void leaveOpenChat(AgonRepository agon) {
  if (agon.chat != null) {
    agon.leaveChat();
  }
}

Future<void> letAgonWork(WidgetTester tester) async {
  for (int step = 0; step < _typingSteps; step += 1) {
    await tester.pump(_typingStep);
  }
}

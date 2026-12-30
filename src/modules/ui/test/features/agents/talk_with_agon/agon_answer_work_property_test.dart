import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_answer_work.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/agon_progress.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';

const int _mostCommands = 6;

final class _WatchedWork {
  _WatchedWork(this.store);

  final FakeAgonProgressStore store;
  final List<String> carriedOut = <String>[];

  Future<AgonResult> carryOut(AgonAction action) async {
    final AgonProgress? progress = await store.readProgress();
    expect(progress?.doneItemIds, hasLength(carriedOut.length));

    carriedOut.add(action.name);
    return AgonResult(
      command: action.name,
      item: null,
      reply: null,
      problem: null,
    );
  }
}

void main() {
  test('test_carry_out_answer_property_nothing_is_done_unnoted', () async {
    final Random random = seededRandom(2747901);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AppDependencies dependencies = ScriptedAgon().joinTo(
        buildGalleryDependencies(),
      );
      final ChatMessage? question = await dependencies.agonRepository
          .sendMessage(randomText(random));
      final FakeAgonProgressStore store =
          dependencies.agonProgressStore as FakeAgonProgressStore;
      final _WatchedWork work = _WatchedWork(store);
      final List<String> commandNames = <String>[
        for (
          int command = random.nextInt(_mostCommands);
          command >= 0;
          command -= 1
        )
          'command_$command',
      ];
      final int notedCount = random.nextInt(commandNames.length + 1);
      final bool isRefused = notedCount < commandNames.length;
      store.refuseAfterSaves(notedCount);

      final List<AgonResult> results = await carryOutAnswer(
        exchange: (
          question: question!,
          answers: <String>[
            for (final String name in commandNames)
              writeAgonReply('', <JsonObject>[
                <String, Object?>{'command': name},
              ]),
          ],
          turn: AgonTurn.answered,
        ),
        dependencies: dependencies,
        carryOut: work.carryOut,
      );

      expect(work.carriedOut, commandNames.take(notedCount));
      expect(<String>[
        for (final AgonResult result in results) result.command,
      ], commandNames.take(notedCount + 1));
      expect(results.last.problem, isRefused ? isNotEmpty : isNull);
      expect(dependencies.agonStage.isCarryingOut, isFalse);
    }
  });
}

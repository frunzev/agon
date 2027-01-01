import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_shown_page.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/folder_hiding.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/sandboxed_agon.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';

const int _mostParts = 4;
const String _secret = 'zq7secret';
const List<String> _commonRoots = <String>[
  '/Users/',
  '/home/',
  '/private/var/folders/',
  '/Volumes/Disk/',
  '/tmp/',
  '//home/',
  '~/',
  r'C:\Users\',
  'D:/work/',
  r'\\office\',
  'local:made-up-device:/Users/',
  'local:made-up-device:/data/',
  r'local:made-up-device:C:\',
  'file:///home/',
];
const List<String> _rareRoots = <String>['/data/', '/work/', '/x/', '//data/'];
const List<String> _harmlessTexts = <String>[
  'https://github.com/acme/app/pull/3',
  'github.com/acme/app',
  'git@github.com:acme/app.git',
  'src/main.rs and ./lib/a.dart',
  'either/or, 1/2 and a // b',
  'at 10:30, ratio 3:4',
  'feature/login-page',
  'HTTP 500: try again',
];
const List<String> _webRoutes = <String>[
  'GET /api/v1/users returns 500',
  'the page /login and /users/:id',
  'open /home please',
];

String _pick(Random random, List<String> choices) {
  return choices[random.nextInt(choices.length)];
}

String _randomFolder(Random random, List<String> roots) {
  final String root = _pick(random, roots);
  final String separator = root.contains(r'\') ? r'\' : '/';
  final List<String> parts = <String>[
    for (int part = random.nextInt(_mostParts); part >= 0; part -= 1)
      _pick(random, <String>[
        _secret,
        '$_secret-app',
        'Jane $_secret',
        '.$_secret',
        'Ünï$_secret',
      ]),
    _secret,
  ];
  return '$root${parts.join(separator)}';
}

String _describeFailure(Random random, String folder, String other) {
  return _pick(random, <String>[
    folder,
    'the folder "$folder" could not be read',
    "fatal: destination path '$folder' already exists",
    'git clone -- $folder $other failed: not found',
    'could not open $folder: No such file or directory (os error 2)',
    'HOME=$folder',
    'cc -I$folder -c main.c',
    'curl -d @$folder failed',
    'error in ($folder)',
    'first line\n$folder\nlast line of `$other`',
    '$folder: $other',
  ]);
}

void main() {
  test('test_hide_folders_property_no_message_of_a_computer_names_one', () {
    final Random random = seededRandom(310101);
    final List<String> roots = <String>[..._commonRoots, ..._rareRoots];
    for (int i = 0; i < propertyIterations * 10; i += 1) {
      final String failure = _describeFailure(
        random,
        _randomFolder(random, roots),
        _randomFolder(random, roots),
      );

      final String told = hideFolders(failure, TextOrigin.machine);

      expect(told, isNot(contains(_secret)), reason: failure);
      expect(told, contains(hiddenFolderText));
      expect(hideFolders(told, TextOrigin.machine), told);
    }
  });

  test('test_hide_folders_property_no_words_of_a_person_name_one', () {
    final Random random = seededRandom(310102);
    for (int i = 0; i < propertyIterations * 10; i += 1) {
      final String folder = _randomFolder(random, _commonRoots);
      final String words = _pick(random, <String>[
        'look at $folder please',
        'move "$folder" away',
        '$folder\nis too big',
        'see ($folder',
        'run cc -I$folder for me',
        'send @$folder along',
      ]);

      final String told = hideFolders(words, TextOrigin.person);

      expect(told, isNot(contains(_secret)), reason: words);
      expect(told, contains(hiddenFolderText));
    }
  });

  test('test_hide_folders_property_other_texts_stay_as_they_are', () {
    for (final String text in _harmlessTexts) {
      for (final TextOrigin origin in TextOrigin.values) {
        expect(hideFolders(text, origin), text);
      }
    }
    for (final String route in _webRoutes) {
      expect(hideFolders(route, TextOrigin.person), route);
    }
  });

  test('test_hide_computer_facts_property_no_field_names_a_folder', () {
    final Random random = seededRandom(310103);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String folder = _randomFolder(random, _commonRoots);
      final String failure = _describeFailure(random, folder, folder);
      final JsonObject facts = <String, Object?>{
        'title': 'see $folder',
        'address': folder,
        'machine_fingerprint': _secret,
        'failure': <String, Object?>{'reason': failure},
        'steps': <Object?>[
          <String, Object?>{'details': '"$folder"', 'count': i},
          failure,
          null,
        ],
      };

      final AgonResult told = hideResultFacts(
        AgonResult(
          command: 'show_run',
          item: null,
          reply: facts,
          problem: failure,
        ),
      );
      final TaskAnswerNote answer = hideAnswerFacts(
        TaskAnswerNote(taskTitle: 'in $folder', answer: 'done in "$folder"'),
      );

      for (final Object? text in <Object?>[
        told.reply,
        told.problem,
        answer.taskTitle,
        answer.answer,
      ]) {
        expect('$text', isNot(contains(_secret)));
      }
      final JsonObject reply = decodeObject(told.reply);
      expect(namesHiddenFolder(reply), isTrue);
      expect(namesHiddenFolder(facts), isFalse);
    }
  });

  test('test_add_shown_page_property_names_a_folder_only_without_sandbox', () {
    final Random random = seededRandom(310104);
    final AppDependencies gallery = buildGalleryDependencies();
    final WorkspaceId workspaceId = gallery.workspaceRepository
        .currentWorkspace()
        .id;
    final Project project = gallery.projectRepository
        .listProjects(workspaceId)
        .first;
    for (final List<AgentPlace>? places in <List<AgentPlace>?>[
      null,
      sandboxOnlyPlaces,
      everyPlace,
    ]) {
      final AppDependencies dependencies = replaceRepositories(
        gallery,
        runnerRepository: FakeRunnerRepository(
          runners: const <Runner>[],
          deviceRepository: gallery.deviceRepository,
          workspaceRepository: gallery.workspaceRepository,
          thisDeviceOffers: places
              ?.map(
                (AgentPlace place) => PlaceOffer(place: place, problem: null),
              )
              .toList(),
          thisRunnerProblem: null,
        ),
      );
      for (int i = 0; i < propertyIterations; i += 1) {
        final String message = addShownPage(
          message: 'what is this?',
          route: ProjectFilesRoute(
            projectId: project.id,
            repositoryAddress: _randomFolder(random, _commonRoots),
          ),
          dependencies: dependencies,
        );

        expect(
          message.contains(_secret),
          places == everyPlace,
          reason: message,
        );
      }
    }
  });
}

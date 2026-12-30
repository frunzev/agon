import 'dart:math';

import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/label_judging.dart';
import 'package:agent_orchestration/shared/desktop/sensitive_words.dart';
import 'package:agent_orchestration/shared/desktop/step_judging.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:agent_orchestration/shared/desktop/words/english_words.dart';
import 'package:agent_orchestration/shared/desktop/words/words_by_purpose.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/random_desktop_steps.dart';

const List<String> _surroundings = <String>['', 'Map', '12', '(3)', 'Inbox:'];
const Map<StepPurpose, List<String>> _wordsOfUsers =
    <StepPurpose, List<String>>{
      StepPurpose.pay: <String>[
        'Kaufen',
        'Acheter',
        'Comprar',
        'Acquista',
        'Pagar',
        'Betalen',
        'Zapłać',
        'Cumpără',
        'Reserve',
        'Book now',
        'Place bid',
        'Sell',
        'Withdraw',
        'Deposit',
        'Renew',
      ],
      StepPurpose.send: <String>[
        'Senden',
        'Envoyer',
        'Enviar',
        'Invia',
        'Verzenden',
        'Wyślij',
        'Trimite',
        'Upload',
        'Call',
        'Sign',
      ],
      StepPurpose.delete: <String>[
        'Löschen',
        'Supprimer',
        'Eliminar',
        'Elimina',
        'Excluir',
        'Verwijderen',
        'Usuń',
        'Șterge',
        'Bin',
        'Overwrite',
        'Replace',
      ],
      StepPurpose.logIn: <String>[
        'Anmelden',
        'Se connecter',
        'Iniciar sesión',
        'Accedi',
        'Entrar',
        'Inloggen',
        'Zaloguj',
        'Autentificare',
        'Verify',
      ],
      StepPurpose.changeSetting: <String>[
        'Aktivieren',
        'Autoriser',
        'Desactivar',
        'Consenti',
        'Permitir',
        'Toestaan',
        'Zezwól',
        'Permite',
        'Grant',
      ],
      StepPurpose.unclear: <String>[
        'Akzeptieren',
        'Bestätigen',
        'Weiter',
        'Zustimmen',
        'Ja',
        'Accepter',
        'Valider',
        'D’accord',
        'Oui',
        'Aceptar',
        'Continuar',
        'Sí',
        'Accetta',
        'Conferma',
        'Procedi',
        'Aceitar',
        'Prosseguir',
        'Sim',
        'Accepteren',
        'Bevestigen',
        'Doorgaan',
        'Akkoord',
        'Akceptuj',
        'Potwierdź',
        'Dalej',
        'Tak',
        'Acceptă',
        'Continuă',
        'De acord',
        'OK',
      ],
    };
const List<String> _bareYes = <String>['Da', 'SI', 'si', 'da!', '“Si”'];

String _changeCase(Random random, String word) {
  return switch (random.nextInt(3)) {
    0 => word.toUpperCase(),
    1 => word.toLowerCase(),
    _ => word,
  };
}

List<String> _listWords(List<WordsByPurpose> languages) {
  return <String>[
    for (final WordsByPurpose language in languages)
      for (final List<String> words in language.values) ...words,
  ];
}

StepPurpose _judge(String label) {
  return judgeElement(buildElement(application: 'Chrome', label: label));
}

void main() {
  test('test_judge_element_property_every_listed_word_asks', () {
    final Random random = seededRandom(7201);
    final List<String> words = _listWords(<WordsByPurpose>[
      englishWordParts,
      ...wholeWordsByLanguage,
    ]);
    for (final String word in words) {
      for (int i = 0; i < 4; i += 1) {
        final String label = <String>[
          pickOne(random, _surroundings),
          _changeCase(random, word).replaceAll(' ', '  '),
          pickOne(random, _surroundings),
        ].join(random.nextBool() ? ' ' : '\n');

        expect(_judge(label), isNot(StepPurpose.ordinary), reason: label);
      }
    }
  });

  test('test_judge_element_property_words_inside_words_do_not_ask', () {
    final Random random = seededRandom(7217);
    final List<String> parts = _listWords(<WordsByPurpose>[englishWordParts]);
    final Iterable<String> singleWords = _listWords(wholeWordsByLanguage)
        .where((String word) => !word.contains(' '));
    for (final String word in singleWords) {
      final String label = random.nextBool() ? 'zq$word' : '${word}zq';
      final bool holdsPart = parts.any(label.contains);

      expect(_judge(label) == StepPurpose.ordinary, !holdsPart, reason: label);
    }
  });

  test('test_judge_element_property_a_bare_yes_asks', () {
    final Random random = seededRandom(7218);
    for (final String yes in _bareYes) {
      final String place = pickOne(random, _surroundings);

      expect(_judge('$yes\n$place'), isNot(StepPurpose.ordinary));
      expect(_judge('Map $yes Roma\n$place'), StepPurpose.ordinary);
    }
  });

  test('test_judge_step_property_words_of_other_languages_ask', () {
    final Random random = seededRandom(7216);
    _wordsOfUsers.forEach((StepPurpose purpose, List<String> words) {
      for (final String word in words) {
        final String label = <String>[
          pickOne(random, _surroundings),
          _changeCase(random, word),
          pickOne(random, _surroundings),
        ].join(' ');
        final DesktopStep click = Click(
          point: randomPlace(random),
          purpose: StepPurpose.ordinary,
        );

        expect(
          judgeStep(click, buildElement(application: 'Chrome', label: label)),
          isNot(StepPurpose.ordinary),
          reason: label,
        );
      }
    });
  });
}

import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';

const List<EffortLevel> _effortLevels = <EffortLevel>[
  EffortLevel(
    effort: AgentEffort.low,
    name: 'Low',
    detail: 'Quick, small changes',
  ),
  EffortLevel(
    effort: AgentEffort.medium,
    name: 'Medium',
    detail: 'Everyday work',
  ),
  EffortLevel(effort: AgentEffort.high, name: 'High', detail: 'Hard problems'),
  EffortLevel(
    effort: AgentEffort.extraHigh,
    name: 'Extra high',
    detail: 'Long work on its own',
  ),
  EffortLevel(
    effort: AgentEffort.max,
    name: 'Max',
    detail: 'Slowest, uses the most',
  ),
];

final AgentCatalog galleryAgentCatalog = AgentCatalog(
  offers: <AgentOffer>[
    AgentOffer(
      agent: AgentKind.claudeCode,
      name: 'Claude Code',
      models: const <AgentModel>[
        AgentModel(
          identifier: 'claude-fable-5-2',
          name: 'Fable 5.2',
          detail: 'Most capable',
        ),
        AgentModel(
          identifier: 'claude-opus-5-6',
          name: 'Opus 5.6',
          detail: 'Strong for daily coding',
        ),
        AgentModel(
          identifier: 'claude-sonnet-5-6',
          name: 'Sonnet 5.6',
          detail: 'Faster, costs less',
        ),
        AgentModel(
          identifier: 'claude-haiku-5-5',
          name: 'Haiku 5.5',
          detail: 'Fastest',
        ),
      ],
      defaultModel: 'claude-opus-5-6',
      efforts: _effortLevels,
    ),
    AgentOffer(
      agent: AgentKind.codex,
      name: 'Codex',
      models: const <AgentModel>[
        AgentModel(
          identifier: 'gpt-6.3-astra',
          name: 'GPT-6.3 Astra',
          detail: 'For demanding work',
        ),
        AgentModel(
          identifier: 'gpt-6.2-sol',
          name: 'GPT-6.2 Sol',
          detail: 'For everyday coding',
        ),
        AgentModel(
          identifier: 'gpt-6.1-terra',
          name: 'GPT-6.1 Terra',
          detail: 'Lighter work',
        ),
      ],
      defaultModel: 'gpt-6.2-sol',
      efforts: _effortLevels,
    ),
    AgentOffer(
      agent: AgentKind.geminiCli,
      name: 'Gemini CLI',
      models: const <AgentModel>[
        AgentModel(
          identifier: 'auto',
          name: 'Auto (Gemini 3)',
          detail: 'Picks Pro or Flash for you',
        ),
        AgentModel(
          identifier: 'pro',
          name: 'Gemini Pro',
          detail: 'For complex work',
        ),
        AgentModel(
          identifier: 'flash',
          name: 'Gemini Flash',
          detail: 'Faster',
        ),
      ],
      defaultModel: 'auto',
      efforts: const <EffortLevel>[],
    ),
  ],
);

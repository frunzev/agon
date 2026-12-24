import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/requirement_review_repository.dart';
import 'package:agent_orchestration/presentation/problem_text.dart';
import 'package:agent_orchestration/screens/requirements/requirement_filter_bar.dart';
import 'package:agent_orchestration/screens/requirements/requirement_filters.dart';
import 'package:agent_orchestration/screens/requirements/requirement_list.dart';
import 'package:agent_orchestration/screens/requirements/requirement_row.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/screens/requirements/requirements_chat.dart';
import 'package:agent_orchestration/screens/requirements/requirements_source.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

const String _refreshLabel = 'Refresh';
const String _loadingText = 'Reading the requirements…';
const String _noRunnerTitle = 'No runner has this repo';
const String _noRunnerMessage =
    'Requirements are read from the repo through a runner. Start a runner '
    'that holds this repo, then refresh.';
const String _noRepositoryTitle = 'No repos yet';
const String _noRepositoryMessage =
    'Add a repo to this project to see its requirements.';

typedef AgentMessageSending = Future<void> Function(String text);

class RequirementsBoard extends StatefulWidget {
  const RequirementsBoard({
    required this.project,
    required this.fileRepository,
    required this.requirementReviewRepository,
    required this.onSendToAgent,
    super.key,
  });

  final Project project;
  final FileRepository fileRepository;
  final RequirementReviewRepository requirementReviewRepository;
  final AgentMessageSending onSendToAgent;

  @override
  State<RequirementsBoard> createState() => _RequirementsBoardState();
}

class _RequirementsBoardState extends State<RequirementsBoard> {
  String? _repositoryAddress;
  RequirementsLoad? _load;
  List<RequirementReview> _reviews = const <RequirementReview>[];
  String? _problem;
  RequirementFilters _filters = const RequirementFilters();
  final Set<RequirementKey> _openKeys = <RequirementKey>{};
  int _latestRefresh = 0;

  @override
  void initState() {
    super.initState();
    _openFirstRepository();
  }

  @override
  void didUpdateWidget(RequirementsBoard oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (_findRepository() == null) {
      _openFirstRepository();
    }
  }

  void _openFirstRepository() {
    final List<Repository> repositories = widget.project.repositories;
    _repositoryAddress = repositories.isEmpty
        ? null
        : repositories.first.address;
    unawaited(_refresh());
  }

  Repository? _findRepository() {
    for (final Repository repository in widget.project.repositories) {
      if (repository.address == _repositoryAddress) {
        return repository;
      }
    }
    return null;
  }

  Future<void> _refresh() async {
    final Repository? repository = _findRepository();
    if (repository == null) {
      return;
    }
    _latestRefresh += 1;
    final int refresh = _latestRefresh;
    setState(() => _load = null);
    await _attempt(isAwaited: () => _isLatestRefresh(refresh), () async {
      final RequirementsLoad load = await loadRequirements(
        fileRepository: widget.fileRepository,
        projectId: widget.project.id,
        repository: repository,
      );
      final List<RequirementReview> reviews = await widget
          .requirementReviewRepository
          .listReviews(widget.project.id);
      if (_isLatestRefresh(refresh)) {
        setState(() => _showLoad(load, reviews));
      }
    });
  }

  bool _isLatestRefresh(int refresh) => mounted && refresh == _latestRefresh;

  void _showLoad(RequirementsLoad load, List<RequirementReview> reviews) {
    _load = load;
    _reviews = reviews;
    final bool isFilteredFeatureGone =
        load is LoadedRequirements &&
        !load.features.contains(_filters.feature);
    if (isFilteredFeatureGone) {
      _filters = _filters.withFeature(null);
    }
  }

  Future<void> _attempt(
    PersonAction action, {
    required ValueGetter<bool> isAwaited,
  }) async {
    setState(() => _problem = null);
    try {
      await action();
    } on Object catch (problem) {
      final String? explanation = describeProblemForPeople(problem);
      if (explanation == null) {
        rethrow;
      }
      if (isAwaited()) {
        setState(() => _problem = explanation);
      }
    }
  }

  Future<void> _changeReview(RequirementReviewChoice choice) {
    return _attempt(isAwaited: () => mounted, () async {
      final List<RequirementReview> reviews = await widget
          .requirementReviewRepository
          .saveReview(projectId: widget.project.id, choice: choice);
      if (mounted) {
        setState(() => _reviews = reviews);
      }
    });
  }

  Future<void> _sendToAgent(String text) {
    return _attempt(
      isAwaited: () => mounted,
      () => widget.onSendToAgent(text),
    );
  }

  void _toggle(RequirementKey key) {
    setState(() {
      if (!_openKeys.remove(key)) {
        _openKeys.add(key);
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final String? problem = _problem;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          children: <Widget>[
            if (widget.project.repositories.length > 1)
              Expanded(child: _buildRepositoryChoice())
            else
              const Spacer(),
            const SizedBox(width: AppSpacing.space2),
            AppButton.secondary(
              label: _refreshLabel,
              onPressed: () => unawaited(_refresh()),
            ),
          ],
        ),
        const SizedBox(height: AppSpacing.space3),
        if (problem != null)
          Padding(
            padding: const EdgeInsets.only(bottom: AppSpacing.space3),
            child: Text(problem, style: context.textStyles.bodyMuted),
          ),
        _buildRequirements(),
      ],
    );
  }

  Widget _buildRepositoryChoice() {
    return SelectField<String?>(
      value: _repositoryAddress,
      entries: <SelectEntry<String?>>[
        for (final Repository repository in widget.project.repositories)
          SelectOption<String?>(
            value: repository.address,
            label: repository.address,
          ),
      ],
      onChanged: (String? address) {
        setState(() => _repositoryAddress = address);
        unawaited(_refresh());
      },
    );
  }

  Widget _buildRequirements() {
    if (widget.project.repositories.isEmpty) {
      return const EmptyState(
        title: _noRepositoryTitle,
        message: _noRepositoryMessage,
        action: null,
      );
    }
    final RequirementsLoad? load = _load;
    switch (load) {
      case null when _problem != null:
        return const SizedBox.shrink();
      case null:
        return Text(_loadingText, style: context.textStyles.bodyMuted);
      case RequirementsWithoutRunner():
        return const EmptyState(
          title: _noRunnerTitle,
          message: _noRunnerMessage,
          action: null,
        );
      case LoadedRequirements():
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            RequirementFilterBar(
              features: load.features,
              filters: _filters,
              onChanged: (RequirementFilters filters) =>
                  setState(() => _filters = filters),
            ),
            const SizedBox(height: AppSpacing.space3),
            RequirementList(
              load: load,
              reviews: _reviews,
              filters: _filters,
              openKeys: _openKeys,
              onToggle: _toggle,
              actions: RequirementRowActions(
                onReviewChanged: _changeReview,
                onAskAgent: (RequirementScenario scenario) =>
                    _sendToAgent(buildAskAgentMessage(scenario)),
                onDelete: (RequirementScenario scenario) =>
                    _sendToAgent(buildDeleteRequestMessage(scenario)),
              ),
            ),
          ],
        );
    }
  }
}

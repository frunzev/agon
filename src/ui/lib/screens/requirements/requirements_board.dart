import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/requirement_review.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/requirement_review_repository.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/identifier_text.dart';
import 'package:agent_orchestration/presentation/problem_text.dart';
import 'package:agent_orchestration/screens/agon/ask_agon_button.dart';
import 'package:agent_orchestration/screens/files/files_page_parts.dart';
import 'package:agent_orchestration/screens/requirements/requirement_detail.dart';
import 'package:agent_orchestration/screens/requirements/requirement_filter_bar.dart';
import 'package:agent_orchestration/screens/requirements/requirement_filters.dart';
import 'package:agent_orchestration/screens/requirements/requirement_groups.dart';
import 'package:agent_orchestration/screens/requirements/requirement_list.dart';
import 'package:agent_orchestration/screens/requirements/requirement_messages.dart';
import 'package:agent_orchestration/screens/requirements/requirement_text.dart';
import 'package:agent_orchestration/screens/requirements/requirements_source.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

const String _pageTitle = 'Requirements';
const String _refreshLabel = 'Refresh';
const String _loadingText = 'Reading the requirements…';
const String noRequirementsTitle = 'No requirements yet';
const String _noRequirementsMessage = 'Tell Agon what this project should do.';
const String _noRunnerTitle = 'No runner has this repo';
const String _noRunnerMessage =
    'Requirements are read from the repo through a runner. Start a runner '
    'that holds this repo, then refresh.';
const String _noRepositoryTitle = 'No repos yet';
const String _noRepositoryMessage =
    'Add a repo to this project to see its requirements.';

class RequirementsBoard extends StatefulWidget {
  const RequirementsBoard({
    required this.project,
    required this.fileRepository,
    required this.requirementReviewRepository,
    required this.onAskAgon,
    required this.onBack,
    super.key,
  });

  final Project project;
  final FileRepository fileRepository;
  final RequirementReviewRepository requirementReviewRepository;
  final ValueChanged<String> onAskAgon;
  final VoidCallback onBack;

  @override
  State<RequirementsBoard> createState() => _RequirementsBoardState();
}

class _RequirementsBoardState extends State<RequirementsBoard> {
  String? _repositoryAddress;
  RequirementsLoad? _load;
  ReviewsByRequirement _reviews = const <RequirementKey, RequirementReview>{};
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
    _reviews = indexReviews(reviews);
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
        setState(() => _reviews = indexReviews(reviews));
      }
    });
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
    return AppPage(
      children: <Widget>[
        PageHeader(
          title: _pageTitle,
          summary: <TextSegment>[TextSegment(_describeSummary())],
          backLink: BackLink(
            label: widget.project.name,
            onPressed: widget.onBack,
          ),
          actions: <Widget>[
            AppButton.secondary(
              label: _refreshLabel,
              onPressed: () => unawaited(_refresh()),
            ),
          ],
        ),
        if (problem != null) FilesProblem(text: problem),
        ..._buildRequirements(context),
      ],
    );
  }

  String _describeSummary() {
    final RequirementsLoad? load = _load;
    if (load is! LoadedRequirements) {
      return widget.project.name;
    }
    return describeScenarioCounts(
      scenarioCount: load.scenarios.length,
      notApprovedCount: countNotApproved(load: load, reviews: _reviews),
    );
  }

  Widget? _buildRepositoryChoice() {
    final List<Repository> repositories = widget.project.repositories;
    if (repositories.length < 2) {
      return null;
    }
    return SelectField<String?>.filter(
      value: _repositoryAddress,
      entries: <SelectEntry<String?>>[
        for (final Repository repository in repositories)
          SelectOption<String?>(
            value: repository.address,
            label: describeRepositoryPath(repository.address),
          ),
      ],
      onChanged: (String? address) {
        setState(() => _repositoryAddress = address);
        unawaited(_refresh());
      },
    );
  }

  List<Widget> _buildRequirements(BuildContext context) {
    if (widget.project.repositories.isEmpty) {
      return const <Widget>[
        EmptyState(
          title: _noRepositoryTitle,
          message: _noRepositoryMessage,
          action: null,
        ),
      ];
    }

    final Widget? repositoryChoice = _buildRepositoryChoice();
    final RequirementsLoad? load = _load;
    if (load is LoadedRequirements && load.scenarios.isNotEmpty) {
      return <Widget>[
        RequirementFilterBar(
          repositoryChoice: repositoryChoice,
          features: load.features,
          filters: _filters,
          onChanged: (RequirementFilters filters) =>
              setState(() => _filters = filters),
        ),
        RequirementList(
          load: load,
          reviews: _reviews,
          filters: _filters,
          openKeys: _openKeys,
          onToggle: _toggle,
          actions: RequirementRowActions(
            onReviewChanged: _changeReview,
            onAskAgon: widget.onAskAgon,
          ),
        ),
      ];
    }

    return <Widget>[
      if (repositoryChoice != null)
        Align(alignment: Alignment.centerLeft, child: repositoryChoice),
      if (load is LoadedRequirements)
        EmptyState(
          title: noRequirementsTitle,
          message: _noRequirementsMessage,
          action: AppButton.primary(
            label: askAgonLabel,
            icon: AppIconKind.send,
            onPressed: () => widget.onAskAgon(firstRequirementsMessage),
          ),
        )
      else if (load is RequirementsWithoutRunner)
        const EmptyState(
          title: _noRunnerTitle,
          message: _noRunnerMessage,
          action: null,
        )
      else if (_problem == null)
        Text(_loadingText, style: context.textStyles.bodyMuted),
    ];
  }
}

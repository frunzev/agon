Feature: Rules

  Rule: A user turns each rule on and off

    @ui
    Scenario: A rule is turned off in the list
      Given the rule "Never push to main" is on
      When the user opens the section "Rules"
      And the user switches the rule "Never push to main"
      Then agents no longer follow "Never push to main"

    @ui
    Scenario: A rule is turned on in the list
      Given the rule "Ask before adding a dependency" is off
      When the user opens the section "Rules"
      And the user switches the rule "Ask before adding a dependency"
      Then agents follow "Ask before adding a dependency"

  Rule: An agent is told the rules and the project's AGENTS.md stays its own

    @runner
    Scenario: An agent is told the rules that are on
      Given the project has its own AGENTS.md
      And the rule "Never push to main" is on
      And the rule "Delete old branches" is off
      When an agent works on a task of the project
      Then the agent is told "Never push to main"
      And the agent is not told "Delete old branches"
      And the AGENTS.md of the project is as it was

    @runner
    Scenario: What an agent writes into AGENTS.md is kept
      Given the project has its own AGENTS.md
      And the rule "Never push to main" is on
      When an agent of a task writes a new AGENTS.md
      Then the work of the task holds the new AGENTS.md
      And no rule of Agon stands in the work of the task

    @runner
    Scenario: An agent that goes on hears that a rule was turned off
      Given an agent was told the rule "Never push to main" in a task
      When the user turns "Never push to main" off and writes to the agent
      Then the agent is not told "Never push to main"
      And the agent hears that no rules are set now

  Rule: Nothing but Agon stands beside the rules on their pages

    @ui
    Scenario: The list of all rules fills the page
      When the user opens the section "Rules"
      Then the list of rules fills the page

    @ui
    Scenario: The rules of one project fill the page
      When the user opens the rules of the project "api"
      Then the list of rules fills the page

  Rule: A project has its own page of rules

    @ui
    Scenario: The rules of a project open from the project
      Given the project "api" follows 3 rules
      When the user opens the rules from the project "api"
      Then the app shows only rules that agents follow in "api"
      And the section "Projects" stays open

    @ui
    Scenario: Rules of one project are apart from rules of all projects
      Given the rule "Use the style guide" is only for the project "api"
      And the rule "Never push to main" is for all projects
      When the user opens the rules from the project "api"
      Then "Use the style guide" is listed under "Only api"
      And "Never push to main" is listed under "From all projects"

    @ui
    Scenario: A project's own rule is turned off from its page
      Given the rule "Use the style guide" is only for the project "api"
      When the user turns "Use the style guide" off on that page
      Then agents of "api" no longer follow "Use the style guide"

    @ui
    Scenario: The project page names its rules in one row
      Given the project "api" has 3 rules on and 1 rule off
      When the user opens the project "api"
      Then the page shows one row "Rules" with "3 on, 1 off"

  Rule: A rule leads back to the list it was opened from

    @ui
    Scenario: A rule opened from a project leads back to that project
      Given the rule "Never push to main" is for all projects
      And the user opens the rules from the project "api"
      When the user presses "Never push to main"
      Then the section "Projects" stays open
      And the way back leads to the rules of the project "api"

    @ui
    Scenario: A rule opened from all rules leads back to all rules
      Given the rule "Use the style guide" is only for the project "api"
      And the user opens the page of all rules
      When the user presses "Use the style guide"
      Then the section "Rules" stays open
      And the way back leads to all rules

  Rule: A project shows only the rules it uses

    @ui
    Scenario: A rule that is off stays out of sight
      Given the rule "Use the style guide" is only for the project "api"
      And the rule "Ask before a new package" is off in the project "api"
      When the user opens the rules from the project "api"
      Then "Use the style guide" is listed under "Only api"
      And the page does not show "Ask before a new package"

    @ui
    Scenario: The user asks for the rules that are off
      Given the rule "Ask before a new package" is off in the project "api"
      When the user opens the rules from the project "api"
      And the user presses "Show 1 rule that is off"
      Then "Ask before a new package" is listed under "Only api"

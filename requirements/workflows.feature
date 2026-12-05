Feature: Workflows

  Rule: A user can create workflows

    @server
    Scenario: A created workflow is saved with its steps in order
      When the user creates the workflow "Release" with the steps:
        | step  |
        | Build |
        | Test  |
        | Ship  |
      Then the workflow "Release" is saved with the steps in that order

    @server
    Scenario: A created workflow is available in every workspace
      Given the user has the workspaces "acme" and "personal"
      When the user creates the workflow "Release"
      Then the workflow "Release" is available in "acme" and "personal"

    @server
    Scenario: A workflow limited to one workspace is only available there
      Given the user has the workspaces "acme" and "personal"
      When the user creates the workflow "Release" limited to "acme"
      Then the workflow "Release" is available in "acme"
      And the workflow "Release" is not available in "personal"

    @server
    Scenario: A workflow whose steps loop back is refused
      When the user creates a workflow where "Test" leads back to "Build"
      Then the workflow is refused
      And no workflow is saved

    @ui
    Scenario: A created workflow appears in the workflow list
      When the user creates the workflow "Release" in the workflow builder
      Then the workflow list shows "Release"

  Rule: A workflow's agents can run on different runners

    @server @runner
    Scenario: Agents of different kinds run on different runners
      Given the workflow "Review" has the agents:
        | agent    | kind        | runner    |
        | writer   | Claude Code | office-pc |
        | reviewer | Codex       | home-pc   |
      When the user starts a task with the workflow "Review"
      Then "writer" runs Claude Code on "office-pc"
      And "reviewer" runs Codex on "home-pc"

    @server @runner
    Scenario: An agent that needs a label runs only on a runner with it
      Given the agent "trainer" of the workflow "Train" needs "gpu"
      And only the runner "gpu-box" offers "gpu"
      When the user starts a task with the workflow "Train"
      Then "trainer" runs on "gpu-box"

    @server @runner
    Scenario: The next agent gets the result made on another runner
      Given "planner" runs on "office-pc" and "ios-builder" on "mac-mini"
      And "ios-builder" comes after "planner" in the workflow "Release"
      When "planner" finishes with the plan "ship 2.1"
      Then "ios-builder" starts on "mac-mini" with the plan "ship 2.1"

    @ui
    Scenario: The workflow builder sets a runner for each agent
      Given the runners "office-pc" and "mac-mini" are paired
      When the user opens the agent "ios-builder" in the workflow builder
      Then the user can choose "office-pc" or "mac-mini" for it

    @ui
    Scenario: A running workflow shows each agent's runner
      Given "planner" runs on "office-pc" and "ios-builder" on "mac-mini"
      When the user opens the run of "Release"
      Then "planner" shows "office-pc" and "ios-builder" shows "mac-mini"

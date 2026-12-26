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
    Scenario: A running workflow shows each agent's runner
      Given "planner" runs on "office-pc" and "ios-builder" on "mac-mini"
      When the user opens the run of "Release"
      Then "planner" shows "office-pc" and "ios-builder" shows "mac-mini"

  Rule: The user reads in plain words what changed in a workflow

    @ui
    Scenario: A changed setting shows its old and new value
      Given the model of "review" changed from "sonnet" to "opus"
      When the user opens the change of "Release"
      Then the change says "Model for review" is "sonnet, now opus"

    @ui
    Scenario: A new step shows as added
      Given the step "test" was added to "Release"
      When the user opens the change of "Release"
      Then the change says "Step test" is "Added"

    @ui
    Scenario: A new time limit shows in hours
      Given the time limit of "train" changed from "2h" to "6h"
      When the user opens the change of "Release"
      Then the change says "Time limit for train" is "2 h, now 6 h"

    @ui
    Scenario: A new site shows as a site the step can reach
      Given the step "train" may now reach "huggingface.co"
      When the user opens the change of "Release"
      Then the change says "Network for train" is "Can now reach huggingface.co"

  Rule: A changed workflow runs as it was last signed

    @server
    Scenario: A task started after a change runs the signed version
      Given the signed workflow "Release" has the step "Build"
      And the step "Ship" was added to "Release" without a signature
      When the user starts a task with the workflow "Release"
      Then the run of "Release" has only the step "Build"

    @server
    Scenario: A task started after signing the change runs the new version
      Given the signed workflow "Release" has the step "Build"
      And the step "Ship" was added to "Release" without a signature
      When the user signs the workflow "Release"
      And the user starts a task with the workflow "Release"
      Then the run of "Release" has the steps "Build" and "Ship"

    @ui
    Scenario: The change says which version runs until it is signed
      Given "Release" was signed 2 days ago and changed after that
      When the user opens the change of "Release"
      Then the page says "Until then, runners keep using the version signed 2 days ago."

  Rule: A changed workflow waits on Approvals until the user signs it

    @server
    Scenario: Changing a signed workflow asks for the user's signature
      Given the signed workflow "Release" has the step "Build"
      When the step "Ship" was added to "Release" without a signature
      Then Approvals asks to sign "Release"

    @server
    Scenario: Signing the change ends the request
      Given the signed workflow "Release" has the step "Build"
      And the step "Ship" was added to "Release" without a signature
      When the user signs the workflow "Release"
      Then Approvals no longer asks to sign "Release"

    @server
    Scenario: Discarding the change ends the request
      Given the signed workflow "Release" has the step "Build"
      And the step "Ship" was added to "Release" without a signature
      When the user discards the change of "Release"
      Then Approvals no longer asks to sign "Release"

    @ui
    Scenario: The request says what the change adds
      Given the step "train" may now reach "huggingface.co"
      And the change of "Release" waits for a signature
      When the user opens Approvals
      Then the page says "Sign workflow Release"
      And the page says "Adds huggingface.co to its network allowlist"

  Rule: A step can have a time limit and sites it can reach

    @server @runner
    Scenario: A step that takes longer than its time limit is stopped
      Given the step "train" of the workflow "Rank" may take 1 second
      When the user starts a task with the workflow "Rank"
      And the agent of "train" does not finish in time
      Then "train" fails because of "its time limit of 1s"

    @server @runner
    Scenario: A step that ends within its time limit is finished
      Given the step "train" of the workflow "Rank" may take 3600 seconds
      When the user starts a task with the workflow "Rank"
      And the agent of "train" finishes
      Then "train" is done

    @server
    Scenario: A new site for a step waits for the user's signature
      Given the signed workflow "Rank" has the step "train"
      When the step "train" of "Rank" gets the site "huggingface.co"
      Then the workflow "Rank" waits for a signature
      And the change of "Rank" adds the site "huggingface.co"

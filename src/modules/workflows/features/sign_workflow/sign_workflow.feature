Feature: Sign workflow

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

  Rule: A user signs, discards and starts a workflow on its page

    @ui
    Scenario: A signed change runs from now on
      Given the workflow "train-ranker" has a change nobody signed
      When the user opens the page of the workflow "train-ranker"
      And the user presses "Review the change"
      And the user presses "Sign change"
      Then the changed version of "train-ranker" runs from now on

    @ui
    Scenario: A discarded change never runs
      Given the workflow "train-ranker" has a change nobody signed
      When the user opens the page of the workflow "train-ranker"
      And the user presses "Review the change"
      And the user presses "Discard change"
      Then the last signed version of "train-ranker" stays

    @ui
    Scenario: A signed workflow starts at once
      Given only the project "docs" exists
      And the workflow "docs-sync" is signed
      When the user opens the page of the workflow "docs-sync"
      And the user presses "Start now"
      Then a task runs the workflow "docs-sync"

    @ui
    Scenario: A workflow with an unsigned change starts as it was last signed
      Given only the project "docs" exists
      And the workflow "train-ranker" has a change nobody signed
      When the user opens the page of the workflow "train-ranker"
      And the user presses "Start now"
      Then a task runs the workflow "train-ranker"
      And the workflow "train-ranker" waits for a signature

    @ui
    Scenario Outline: A setting changed on the page waits for a signature
      Given the workflow "docs-sync" is signed
      When the user opens the page of the workflow "docs-sync"
      And the user picks "<choice>" under "<setting>"
      Then the page shows "<choice>" under "<setting>"
      And the workflow "docs-sync" waits for a signature
      And the page shows "Review the change"

      Examples:
        | setting             | choice     |
        | Agent               | Codex      |
        | Model               | Sonnet 5.6 |
        | Effort              | Low        |
        | Runs on             | mac-studio |
        | Commands and pushes | Ask me     |

    @ui
    Scenario: A workflow nobody signed yet is signed on its page
      Given nobody has signed the workflow "feature-pipeline" yet
      When the user opens the page of the workflow "feature-pipeline"
      And the user presses "Sign"
      Then the workflow "feature-pipeline" is signed
      And the page shows "Start now"

  Rule: A workflow is signed and started as its page shows it

    @server
    Scenario: A workflow that changed after it was shown is not signed
      Given the signed workflow "Rank" has the step "train"
      And the step "train" of "Rank" gets the site "huggingface.co"
      And the user looks at the workflow "Rank"
      When the step "train" of "Rank" gets the site "uploads.example.com"
      And the user signs the workflow as it was shown
      Then the user is told to look at the workflow again
      And the workflow "Rank" waits for a signature

    @ui
    Scenario: The workflow is signed once the setting is saved
      Given nobody has signed the workflow "feature-pipeline" yet
      When the user opens the page of the workflow "feature-pipeline"
      And the server starts to answer slowly
      And the user picks "Low" under "Effort"
      And the user presses "Sign"
      And the server saves the setting
      Then the workflow "feature-pipeline" is signed

    @ui
    Scenario: A refused setting signs nothing
      Given nobody has signed the workflow "feature-pipeline" yet
      When the user opens the page of the workflow "feature-pipeline"
      And the server starts to answer slowly
      And the user picks "Low" under "Effort"
      And the user presses "Sign"
      And the server refuses the setting with "Nobody may change this step"
      Then nobody has signed the workflow "feature-pipeline" yet
      And the page shows "Sign did not work"
      And the page shows "Nobody may change this step"

    @ui
    Scenario: A workflow does not start while its change is being saved
      Given only the project "docs" exists
      And the workflow "docs-sync" is signed
      When the user opens the page of the workflow "docs-sync"
      And the server starts to answer slowly
      And the user picks "Low" under "Effort"
      And the user presses "Start now"
      Then no task runs the workflow "docs-sync"

Feature: Push changes

  Rule: Agents push only to the repos they may push to

    @runner
    Scenario: Nothing is pushed to a repo that agents may only read
      Given agents may only read the repo of "Fix login"
      When the agent of "Fix login" finishes with one commit
      Then nothing is pushed
      And no approval is asked for

    @ui
    Scenario: The project says what agents can do in each repo
      Given agents may push to "acme/app" and only read "acme/api"
      When the user opens the project of these repos
      Then the page says "Read and push" beside "acme/app"
      And the page says "Read only" beside "acme/api"

  Rule: A push takes only the commits the user saw

    @runner
    Scenario: A commit made while the push waits is not pushed
      Given the push of the agent of "Fix login" waits for the user
      When the commit "Too late" is made in its folder
      And the user approves it
      Then the push goes out without the commit "Too late"
      And the log says "Left for the next push: 1 commit"

    @runner
    Scenario: The next push shows the commit that was left
      Given the push of the agent of "Fix login" waits for the user
      And the commit "Too late" is made in its folder
      And the user approves it
      When the user writes "Go on" and the agent finishes again
      Then the user is asked to push only the commit "Too late"

    @runner
    Scenario Outline: The request shows every commit that would go out
      Given the agent of "Fix login" works in its folder
      And the commit "Open a door" is made in its folder
      And <trace>
      When the agent changes one more file and finishes
      Then the user is asked to push "Open a door" and this change
      And both commits are shown with their ids

      Examples:
        | trace                                            |
        | a made-up branch of the server holds this commit |
        | a made-up commit stands in its place             |

  Rule: A push reaches the branch that the user has open

    @runner
    Scenario: The open branch of a project folder follows the next push
      Given the task "Fix login" works in "a folder ~/projects/api"
      And the push of its one commit to "fix-login" is approved
      And the user opens the branch of the task in this folder
      When the user writes "Go on" and the next push of the agent is approved
      Then the folder shows the new work

    @runner
    Scenario: A push never overwrites the open edits of the user
      Given the task "Fix login" works in "a folder ~/projects/api"
      And the push of its one commit to "fix-login" is approved
      And the user opens the branch of the task in this folder
      And the user edits a file there
      When the user writes "Go on" and the next push of the agent is approved
      Then the edits of the user are still in the folder
      And the task asks the user to commit them or to switch the branch

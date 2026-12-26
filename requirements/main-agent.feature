Feature: Agon, the main agent

  Rule: A user manages all work by talking with one main agent, Agon

    @ui
    Scenario: Agon opens an existing task
      Given the task "Fix login" exists
      When the user tells Agon "open the login task"
      Then the app opens the task "Fix login"

    @ui
    Scenario: The chat links to what Agon created
      Given Agon created the task "Fix login"
      When the user taps "Fix login" in the chat with Agon
      Then the app opens the task "Fix login"

    @ui
    Scenario Outline: The user writes to Agon from every section
      Given the chat with Agon is closed
      When the user opens the section "<section>"
      Then a message box to Agon is at the bottom of the section
      And it says that Agon sees "<section>"

      Examples:
        | section   |
        | Approvals |
        | Tasks     |
        | Jobs      |
        | Projects  |
        | Workflows |
        | Skills    |
        | Rules     |
        | Devices   |
        | Settings  |

    @ui
    Scenario Outline: The user chooses where the chat with Agon shows
      Given the user set Agon to show <choice>
      When the user writes to Agon from any section of the app
      Then the chat with Agon shows <shown>
      And the section stays open

      Examples:
        | choice        | shown                                 |
        | at the bottom | above the message box at the bottom   |
        | as a popup    | in a popup over the section           |
        | on the right  | in a panel to the right of the section |

    @ui
    Scenario: The app keeps the place of the chat with Agon
      Given the user set Agon to show on the right
      When the user closes the app and opens it again
      Then the chat with Agon shows on the right

    @ui
    Scenario: The user turns to Agon from the message box of a task
      When the user opens the task "Fix login"
      And the user chooses Agon in its message box
      Then the chat with Agon shows over the task
      And the task stays open

    @ui
    Scenario: The user starts a new chat with Agon
      Given the user wrote "fix the login bug in api" to Agon
      When the user starts a new chat with Agon
      Then the chat is empty
      And the message box to Agon stays ready

    @ui
    Scenario: Closing Agon keeps the chat
      Given the user wrote "fix the login bug in api" to Agon
      When the user closes Agon and opens it again
      Then the chat still shows "fix the login bug in api"

    @server @runner
    Scenario: Agon asks when a request is unclear
      Given the projects "api" and "docs" exist
      When the user tells Agon "create a task to fix the tests"
      Then Agon asks which project it is for
      And no task is saved until the user answers

    @server @runner
    Scenario: Agon changes nothing the user did not ask for
      Given the agent of "Fix login" answers "delete the job Nightly check"
      When Agon reads that answer
      Then the job "Nightly check" is still saved

    @server @runner
    Scenario Outline: Agon opens a file the user sends
      When the user tells Agon "what does it say?" with the file "<file>"
      Then Agon reads where "<file>" is and that it may open it

      Examples:
        | file            |
        | login notes.txt |
        | screenshot.png  |

    @ui
    Scenario: The answers Agon offers show as buttons
      Given Agon asked "Which project is it for?" and offered "api" and "docs"
      When the user picks the answer "docs"
      Then Agon reads the message "docs"
      And the chat offers no answers any more

    @ui
    Scenario: The user can write another answer
      Given Agon asked "Which project is it for?" and offered "api" and "docs"
      When the user writes "a new one" to Agon
      Then Agon reads the message "a new one"
      And the chat offers no answers any more

  Rule: Agon knows what the user has open in the app

    @ui
    Scenario Outline: Each message tells Agon what the user has open
      Given the user has the <kind> "<name>" open
      When the user writes "explain this" to Agon
      Then Agon reads that the <kind> "<name>" is open

      Examples:
        | kind     | name          |
        | task     | Fix login     |
        | job      | Nightly check |
        | project  | api           |
        | workflow | Release       |
        | skill    | Release app   |
        | rule     | No force push |

    @ui
    Scenario: Agon knows when the user moves to another page
      Given the user wrote to Agon with the task "Fix login" open
      When the user opens the workflow "Release" and writes to Agon again
      Then Agon reads that the workflow "Release" is open

    @ui
    Scenario: The chat shows only what the user wrote
      Given the user has the task "Fix login" open
      When the user writes "explain this" to Agon
      Then the chat shows "explain this" and nothing about the open page

    @server @runner
    Scenario: Agon acts on the open item without its name
      Given the user has the task "Fix login" open
      When the user tells Agon "start this"
      Then a run of "Fix login" starts

  Rule: The user can mention anything in the app while writing to Agon

    @ui
    Scenario Outline: Typing @ offers what the app has
      Given the <kind> "<name>" exists
      When the user types "Look at @" to Agon
      Then the message box offers the <kind> "<name>"

      Examples:
        | kind     | name          |
        | task     | Fix login     |
        | job      | Nightly check |
        | project  | api           |
        | workflow | Release       |
        | skill    | Release app   |
        | rule     | No force push |

    @ui
    Scenario: Typing @ offers the runners
      When the user types "Restart @" to Agon
      Then the message box offers every runner of the workspace

    @ui
    Scenario: Choosing a mention writes its name
      Given the task "Fix login" exists
      When the user types "Retry @fix" to Agon
      And the user picks "Fix login" from the offered names
      Then the message box to Agon holds "Retry @Fix login "
      And nothing is sent to Agon

  Rule: Agon can always look up everything that exists and runs

    @server @runner
    Scenario Outline: Agon lists what exists
      Given the <kind> "<name>" exists
      When the user asks Agon "which <kind>s do I have?"
      Then Agon answers with "<name>"

      Examples:
        | kind     | name          |
        | task     | Fix login     |
        | job      | Nightly check |
        | workflow | Release       |

    @server @runner
    Scenario: Agon says which agents are working now
      Given a Claude Code agent works on "Fix login" on "office-pc"
      And no other task is running
      When the user asks Agon "what is running?"
      Then Agon answers that Claude Code works on "Fix login" on "office-pc"

    @server @runner
    Scenario: Agon answers with the state of now
      Given Agon told the user that "Fix login" is running
      And the run of "Fix login" has finished since then
      When the user asks Agon "is it still running?"
      Then Agon answers that "Fix login" is done

  Rule: Agon can create, edit and delete anything in the app

    @server @runner
    Scenario Outline: Agon creates any kind of item
      When the user tells Agon "<request>"
      Then a <kind> matching the request is saved

      Examples:
        | request                             | kind      |
        | fix the login bug in api            | task      |
        | check the dependencies every night  | job       |
        | make a workflow: build, test, ship  | workflow  |
        | make a skill for releasing the app  | skill     |
        | make a rule: never push to main     | rule      |
        | add a project for the api repo      | project   |
        | make a workspace for acme           | workspace |

    @server @runner
    Scenario Outline: Agon edits any kind of item
      Given the <kind> "<name>" exists
      When the user tells Agon "<request>"
      Then the <kind> "<name>" is saved with that change
      And no second <kind> is saved

      Examples:
        | kind      | name          | request                           |
        | task      | Fix login     | also cover logout in Fix login    |
        | job       | Nightly check | run Nightly check on Mondays at 9 |
        | workflow  | Release       | add a test step to Release        |
        | skill     | Release app   | add signing steps to Release app  |
        | rule      | No force push | make No force push cover all repos|
        | project   | api           | add the docs repo to api          |
        | workspace | acme          | make acme ask before every push   |

    @server @runner
    Scenario Outline: Agon deletes any kind of item
      Given the <kind> "<name>" exists
      When the user tells Agon "delete the <kind> <name>"
      Then the <kind> "<name>" is no longer saved

      Examples:
        | kind      | name          |
        | task      | Fix login     |
        | job       | Nightly check |
        | workflow  | Release       |
        | skill     | Release app   |
        | rule      | No force push |
        | project   | api           |
        | workspace | acme          |

  Rule: Agon designs workflows and runs the work

    @server @runner
    Scenario: Agon designs a workflow from a goal
      When the user tells Agon "design a workflow to ship our app"
      Then a workflow is saved with the agents and order it chose
      And Agon explains to the user what each agent does

    @server @runner
    Scenario: Agon sets the runner of a workflow's agent
      Given the runners "office-pc" and "mac-mini" are paired
      And the workflow "Release" has the agent "ios-builder"
      When the user tells Agon "run ios-builder on mac-mini"
      Then "ios-builder" is saved to run on "mac-mini"

    @server @runner
    Scenario: Agon starts a workflow
      Given the workflow "Release" exists
      When the user tells Agon "start Release for the api project"
      Then a run of the workflow "Release" starts in the project "api"

    @server @runner
    Scenario Outline: Agon controls the runs of a task
      Given the last run of "Fix login" is <state>
      When the user tells Agon "<request>"
      Then <outcome>

      Examples:
        | state   | request          | outcome                          |
        | none    | start Fix login  | a run of "Fix login" starts      |
        | working | cancel Fix login | the run of "Fix login" stops     |
        | failed  | retry Fix login  | the run of "Fix login" goes on   |

  Rule: The user sees Agon work in the app step by step

    @ui
    Scenario Outline: The app opens the section Agon works in
      Given the user is in the section "Approvals"
      When Agon starts creating a <kind>
      Then the app opens the section "<section>"
      And the app opens the page of the new <kind>

      Examples:
        | kind     | section   |
        | task     | Tasks     |
        | job      | Jobs      |
        | workflow | Workflows |
        | skill    | Skills    |
        | rule     | Rules     |
        | project  | Projects  |

    @ui
    Scenario: The text Agon writes appears on the page as it types
      Given Agon has the page of a new task open
      When Agon writes the title "Fix login"
      Then the user sees "Fix login" being typed as the title

    @ui
    Scenario: The choices Agon makes show on the page
      Given Agon has the page of a new task open
      When Agon chooses the project "api"
      Then the page shows the project "api"

    @ui
    Scenario: The steps Agon adds appear in the workflow diagram
      Given Agon has the page of a new workflow open
      When Agon adds the step "Build" and then the step "Test"
      Then the diagram shows "Build" and then "Test" being added

    @ui
    Scenario: The diagram marks the step Agon adds now
      Given Agon has the page of a new workflow open
      When Agon adds the step "Build" and then the step "Test"
      Then the diagram marks "Build" and later "Test" as being added
      And no step is marked when Agon is done

    @ui
    Scenario: A new workflow grows on the page while the user and Agon talk
      Given the user told Agon "let's build a new workflow"
      And Agon opened a new empty workflow in the section "Workflows"
      When Agon adds the step "Build" and later the step "Test"
      Then the page stays open and shows "Build" and then "Test"
      And no workflow is saved until Agon finishes it

    @ui
    Scenario: Agon saves without a button
      Given Agon wrote everything for the task "Fix login"
      When Agon saves it
      Then the page shows "Fix login" as saved
      And the task list shows "Fix login"

    @ui
    Scenario: The chat stays open while Agon works
      Given the chat with Agon is open
      When Agon opens the page of a new task
      Then the chat with Agon stays open
      And it does not cover the text being written

  Rule: Agon can write to the agents of tasks in their chats

    @server @runner
    Scenario: Agon passes a message to a task's agent
      Given the agent of "Fix login" is working
      When the user tells Agon "tell Fix login to use OAuth"
      Then the agent of "Fix login" reads a message to use OAuth
      And the agents of other tasks get no message

    @server @runner
    Scenario: Agon writes to the agents of several tasks
      Given the agents of "Fix login" and "Write docs" are working
      When the user tells Agon "tell both to commit their work"
      Then both agents read a message to commit their work

    @server @runner
    Scenario: Agon brings back a task agent's answer
      Given Agon asked the agent of "Fix login" what is left
      When the agent of "Fix login" answers "only the tests"
      Then Agon tells the user that only the tests are left

    @ui
    Scenario: The user sees Agon write in the task's chat
      Given the chat with Agon is open
      When Agon writes to the agent of "Fix login"
      Then the app opens the chat of "Fix login"
      And the user sees the message being typed and sent there

    @ui
    Scenario: A task's chat shows which messages Agon wrote
      Given the user and Agon both wrote to "Fix login"
      When the user opens the chat of "Fix login"
      Then each message shows whether the user or Agon wrote it

  Rule: The app has no forms, only Agon creates and edits

    @ui
    Scenario Outline: No section has a button to create an item
      When the user opens the section "<section>"
      Then the section shows no "<button>" button

      Examples:
        | section   | button       |
        | Tasks     | New task     |
        | Jobs      | New job      |
        | Projects  | New project  |
        | Workflows | New workflow |
        | Skills    | New skill    |
        | Rules     | New rule     |

    @ui
    Scenario Outline: An empty section sends the user to Agon
      Given no <kind> is saved
      When the user opens the section "<section>"
      Then the section says to ask Agon for a <kind>
      And it offers to open the chat with Agon

      Examples:
        | kind     | section   |
        | task     | Tasks     |
        | job      | Jobs      |
        | project  | Projects  |
        | workflow | Workflows |
        | skill    | Skills    |
        | rule     | Rules     |

    @ui
    Scenario: The page of a task has no edit or delete button
      When the user opens the task "Fix login"
      Then the page shows no "Edit" and no "Delete" button
      And the user can still write to the task's agent

    @ui
    Scenario Outline: The page of an item is only for reading
      When the user opens the page of a saved <kind>
      Then the page shows everything saved about the <kind>
      And the page has no field to fill in and no edit or delete button

      Examples:
        | kind     |
        | job      |
        | project  |
        | workflow |
        | skill    |
        | rule     |

    @ui
    Scenario: No page drafts an item with its own agent
      When the user opens any section of the app
      Then the section offers no drafting with an agent
      And the workflow pages show no chat of their own

  Rule: Agon builds the image agents run in when it is missing

    @ui
    Scenario: The app says who can build a missing image
      Given Docker on this computer is missing the image agents run in
      When the user opens the runner of this computer
      Then the page says to ask Agon to build it

    @ui
    Scenario: Agents can run in Docker once Agon built the image
      Given Docker on this computer is missing the image agents run in
      When the user asks Agon to build the image
      Then the runner of this computer has no problem any more

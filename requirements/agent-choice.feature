Feature: Agent choice

  Rule: A user chooses the agent, its model and its effort

    @ui
    Scenario Outline: The choices of a message box fit the chosen agent
      Given "<agent>" is added to this workspace
      When the user chooses "<agent>" in the message box
      Then the box offers only models of "<agent>"
      And the box offers only effort levels "<agent>" knows

      Examples:
        | agent       |
        | Claude Code |
        | Codex       |
        | Gemini CLI  |

    @ui
    Scenario: A chosen model and effort go with the message to Agon
      Given the user chose "Sonnet 5.6" and "Low" in Agon's message box
      When the user writes "what is running?" to Agon
      Then Agon answers with the model "Sonnet 5.6" and the effort "Low"

    @ui
    Scenario: The app remembers the last choice
      Given the user chose "Codex" with "High" in Agon's message box
      When the user closes the app and opens it again
      Then Agon's message box shows "Codex" with "High"

    @runner
    Scenario Outline: The agent runs with the chosen model and effort
      Given a task for "<agent>" with the model "<model>" and effort "<effort>"
      When a runner starts the task
      Then "<agent>" is started with the model "<model>"
      And "<agent>" is started with the effort "<effort>"

      Examples:
        | agent       | model      | effort |
        | Claude Code | Opus 5.6   | High   |
        | Codex       | GPT-6.2 Sol | Medium |

    @runner
    Scenario: A task without a choice uses the agent's own default
      Given a task for "Claude Code" without a model or an effort
      When a runner starts the task
      Then "Claude Code" is started without naming a model or an effort

    @server
    Scenario: A model of another agent is refused
      Given a task for "Claude Code"
      When a client saves it with the model "GPT-6.2 Sol"
      Then the server refuses the task
      And no task is saved

  Rule: The choices of a message box stay on one line

    @ui
    Scenario: A narrow message box keeps its choices on one line
      Given Agon is to the right of the page
      When the message box offers an agent, a model, an effort and a runner
      Then all of them are on the line of the send button

    @ui
    Scenario: Choices that do not fit can be scrolled to
      Given the chosen model has a name wider than the message box
      When the user scrolls the choices sideways
      Then the user can open the runner choice

  Rule: A user chooses which runner does the work

    @ui
    Scenario: The message box offers the runners of the workspace
      Given the runners "office-pc" and "mac-mini" are paired
      When the user opens the runner choice of Agon's message box
      Then it offers "Any runner", "office-pc" and "mac-mini"

    @ui
    Scenario: The chosen runner goes with the message
      Given the user chose the runner "mac-mini" in Agon's message box
      When the user starts a new chat with Agon
      Then the chat runs on "mac-mini"

  Rule: A user sees which agents are added and adds the others

    @ui
    Scenario: Settings lists added agents apart from the others
      Given "Claude Code" is logged in on "office-pc"
      And "Gemini CLI" is logged in nowhere
      When the user opens the agents in Settings
      Then "Claude Code" is listed as added on "office-pc"
      And "Gemini CLI" is listed as not added

    @ui
    Scenario: An agent that is not added cannot be chosen
      Given "Gemini CLI" is logged in nowhere
      When the user opens the agent choice of a message box
      Then "Gemini CLI" shows as not added
      And the user cannot choose "Gemini CLI"

    @ui @runner
    Scenario: The user adds an agent by logging in once
      Given "Gemini CLI" is logged in nowhere
      When the user adds "Gemini CLI" on this computer and logs in
      Then "Gemini CLI" is listed as added on this computer

    @runner
    Scenario Outline: Each runner reports the agents it can run
      Given "<agent>" is <state> on "office-pc"
      When "office-pc" reports to the app server
      Then the app server knows "<agent>" as <known> on "office-pc"

      Examples:
        | agent       | state         | known     |
        | Claude Code | logged in     | added     |
        | Codex       | not logged in | not added |
        | Gemini CLI  | not installed | not added |

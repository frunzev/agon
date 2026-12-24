Feature: Notifications

  Rule: The app shows what needs the user on every page

    @ui
    Scenario: A task that starts to wait shows a notice
      Given the user has the section "Jobs" open
      When the agent of "Fix login" starts to wait for an answer
      Then the app shows a notice that "Fix login" waits for an answer
      And the notice opens the task "Fix login"

    @ui
    Scenario: A runner that goes out shows a notice
      Given the user has the section "Jobs" open
      When the runner "office-pc" stops answering
      Then the app shows a notice that "office-pc" is out

    @ui
    Scenario: A closed notice does not come back
      Given the app shows a notice that "office-pc" is out
      When the user closes the notice
      Then the app does not show it again while "office-pc" stays out

    @ui
    Scenario: A notice leaves when it is no longer true
      Given the app shows a notice that "Fix login" waits for an answer
      When the user answers "Fix login"
      Then the notice is gone

  Rule: The user is notified when a machine is out

    @server
    Scenario: A runner that stops answering is reported to every client
      Given the clients "laptop" and "phone" are paired
      And the runner "office-pc" is paired
      When "office-pc" stops answering
      Then "laptop" and "phone" are notified "office-pc is offline"

    @server
    Scenario: A backup that stops answering is reported to every client
      Given the clients "laptop" and "phone" are paired
      And "desktop" keeps a backup of the app server
      When "desktop" stops answering
      Then "laptop" and "phone" are notified "desktop is offline"

    @ui
    Scenario: A client is notified when the app server is out
      Given the client "laptop" is paired
      When the app server stops answering
      Then "laptop" is notified "the app server is down"

    @ui
    Scenario: The notification shows while the app is in the background
      Given the app on "laptop" is in the background
      When the runner "office-pc" stops answering
      Then "laptop" shows a system notification "office-pc is offline"

    @server
    Scenario: One outage is notified only once
      Given the runner "office-pc" stopped answering
      And the user was notified "office-pc is offline"
      When "office-pc" stays silent for another hour
      Then the user gets no other notification about "office-pc"

    @server
    Scenario: A machine that comes back is reported as back online
      Given the runner "office-pc" stopped answering
      When "office-pc" answers again
      Then the user is notified "office-pc is back online"

  Rule: The user is notified when a task pauses

    @server
    Scenario: A task waiting for the user's answer is notified
      Given the clients "laptop" and "phone" are paired
      When the task "Release" reaches the person step "Pick version"
      Then "laptop" and "phone" are notified "Release waits for your answer"

    @server
    Scenario: A task waiting for a runner is notified
      Given no runner is online
      When the user starts the task "Fix login"
      Then the user is notified "Fix login waits for a runner"

    @ui
    Scenario: Opening the notification shows the paused task
      Given the user was notified "Release waits for your answer"
      When the user opens the notification
      Then the app shows the task "Release" at the step "Pick version"

  Rule: The user is notified when an approval is needed

    @server
    Scenario: A push waiting for approval is notified to every client
      Given the clients "laptop" and "phone" are paired
      When the agent of "Fix login" asks to push to "main"
      Then "laptop" and "phone" are notified "Fix login needs your approval"

    @server
    Scenario: A risky command waiting for approval is notified
      Given the task "Fix login" asks before risky actions
      When its agent asks to run "rm -rf build"
      Then the user is notified "Fix login needs your approval"

    @ui
    Scenario: Opening the notification shows the approval
      Given the user was notified "Fix login needs your approval"
      When the user opens the notification
      Then the app shows the approval of "Fix login"

    @ui
    Scenario: Deciding on one client clears the notification on the others
      Given "laptop" and "phone" show "Fix login needs your approval"
      When the user approves it on "laptop"
      Then "phone" no longer shows the notification

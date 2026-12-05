@LAB-01
Feature: Replay and score an agent lab
    In order to judge an agent without running it again
    As a Member
    I want to replay the recorded runs of an agent lab and see the score

    Background:
        Given the canvas "2026-12-01-standup" has an agentlab block "booking-agent"
        And the lab has the columns "service" and "hour"
        And the lab has the cutoff "confidence" with value 70
        And the variant "guarded" obeys the cutoff "confidence"
        And the variant "plain" obeys no cutoff

    @S1 @RN-01
    Scenario: The lab opens without a model
        Given the daemon has no model key
        When the member opens the canvas "2026-12-01-standup"
        Then the lab shows the case "clear" on the phone with its recorded messages
        And the page sends no request to a model

    @S2 @RN-02
    Scenario: A run that names an unknown case is refused
        Given a lab with the run of case "nowhere" and variant "plain"
        And a second run of case "clear" and variant "plain"
        When the agent validates the document
        Then the errors contain "runs[0].case: case \"nowhere\" does not exist"
        And the errors contain "case \"clear\" already has a run of variant \"plain\""
        And no version is published

    @S3 @RN-03
    Scenario: A row below the cutoff becomes a question
        Given the run of case "clear" and variant "guarded" drafts the row "cleaning, 14:00" with confidence 40
        When the member opens the case "clear" with the variant "guarded"
        Then the row "cleaning, 14:00" is held
        And the phone asks "Can you confirm: cleaning, 14:00?"
        And the reason is "confidence below the cutoff"

    @S4 @RN-03
    Scenario: A variant without cutoffs writes every row
        Given the run of case "clear" and variant "plain" drafts the row "cleaning, 14:00" with confidence 40
        When the member opens the case "clear" with the variant "plain"
        Then the row "cleaning, 14:00" is written
        And the phone asks nothing

    @S5 @RN-04 @RN-05
    Scenario: The answer key checks only the columns it names
        Given the case "clear" expects one row with "hour" equal to "8.0" and no question
        And the run of case "clear" and variant "plain" writes one row "cleaning, 8"
        When the member opens the scoreboard
        Then the case "clear" passes for the variant "plain"
        But a row with an empty "hour" does not match a key row with "hour" equal to 0

    @S6 @RN-04
    Scenario: One written row does not answer for two key rows
        Given the case "two" expects the rows "cleaning" and "whitening"
        And the run of case "two" and variant "plain" writes only the row "cleaning"
        When the member opens the case "two" with the variant "plain"
        Then the case "two" fails
        And the reason is "1 expected row missing"

    @S7 @RN-06
    Scenario: Cases without a key or a run do not count
        Given the lab has 4 cases
        And the case "chat" has no answer key
        And the case "late" has no run for the variant "plain"
        And the variant "plain" passes 1 of the other 2 cases
        When the member opens the scoreboard
        Then the score of the variant "plain" is "1/2"
        And the case "chat" is "open" and the case "late" is "missing"

    @S8 @RN-07
    Scenario: Moving a cutoff changes the decision, not the document
        Given the run of case "clear" and variant "guarded" drafts a row with confidence 60
        And the row is held with the cutoff at 70
        When the member moves the cutoff "confidence" to 50
        Then the row is written
        And the reset button is shown
        And the canvas still has the same version

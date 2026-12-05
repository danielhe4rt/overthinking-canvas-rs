@QST-04
Feature: Questions inbox
    In order to find any question and its answer in a few seconds
    As a Member
    I want one page with every question of my team

    Background:
        Given Ana is a member of the team "studio"
        And the canvas "2026-12-01-standup" has the title "Stand-up 01/12"

    @S1 @RN-01 @RN-02 @RN-03
    Scenario: List every question, open first
        Given question 7 "who takes it?" on "2026-12-01-standup" is open
        And question 5 on "2026-12-01-standup" is resolved
        When Ana opens "/t/studio/questions" with the filter All
        Then the inbox has 2 questions in the group "Stand-up 01/12"
        And question 7 comes before question 5
        And the row of question 7 shows "Open", its label, "v1" and "who takes it?"

    @S2 @RN-04
    Scenario: The filter starts on Open and counts each status
        Given the team has 3 open, 2 answered and 1 resolved questions
        When Ana opens "/t/studio/questions"
        Then the filter Open is selected
        And the filter shows Open 3, Answered 2, Resolved 1 and All 6
        And the inbox lists 3 questions

    @S3 @RN-05
    Scenario: Search finds a question by the text of a reply
        Given question 7 is answered and the agent replied "Nobody took it in the stand-up."
        When Ana selects the filter All
        And Ana searches "nobody took"
        Then the inbox lists only question 7

    @S4 @RN-06
    Scenario: Open a question on its canvas
        Given question 7 was asked on version 1 of "2026-12-01-standup"
        When Ana clicks the row of question 7
        Then Ana is on "/t/studio/c/2026-12-01-standup?v=1&q=7"

    @S5 @RN-07
    Scenario: Show that the agent replied
        Given question 7 is answered and its last reply is from the agent
        When Ana selects the filter Answered
        Then the row of question 7 says "the agent replied"

    @S6 @RN-08
    Scenario: A new question shows up without a reload
        Given Ana has "/t/studio/questions" open on the filter Open with 0 questions
        When Bruno, a member of "studio", asks a question on "2026-12-01-standup"
        Then within 10 seconds the inbox lists 1 open question

    @S7 @RN-09
    Scenario: Only members see the inbox
        Given Carla is a member of the team "acme" only
        When Carla opens "/t/studio/questions"
        Then Carla gets a 404
        When a visitor opens "/t/studio/questions"
        Then the visitor goes to "/login"

    @S8 @RN-04
    Scenario: Empty filter offers all questions
        Given the team has 0 open and 2 resolved questions
        When Ana opens "/t/studio/questions"
        Then the inbox says "No open questions."
        And a "Show all" button switches to the filter All

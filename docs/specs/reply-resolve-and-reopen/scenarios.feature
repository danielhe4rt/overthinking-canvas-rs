@QST-03
Feature: Reply, resolve and reopen a question
    In order to know who must act next on a question
    As a Member
    I want replies and resolutions to move the question between open, answered and resolved

    Background:
        Given Ana is a member of the team "studio"
        And the canvas "2026-12-01-standup" has versions 1 and 2

    @S1 @RN-04 @RN-08
    Scenario: My reply on an answered question opens it again
        Given question 7 of "2026-12-01-standup" is answered
        When Ana replies "I did not get the reply" to question 7
        Then question 7 is open
        And the last reply of question 7 has the author "me" and the body "I did not get the reply"

    @S2 @RN-04
    Scenario: My reply keeps an open or a resolved question as it is
        Given question 7 is open
        And question 8 is resolved
        When Ana replies "one more detail" to question 7
        And Ana replies "thanks" to question 8
        Then question 7 is open
        And question 8 is resolved

    @S3 @RN-02 @RN-03 @RN-08
    Scenario: The agent reply marks the question answered
        Given question 7 is open
        When the agent replies "Ana took it at minute 14." to question 7 about version 2
        Then question 7 is answered
        And the last reply of question 7 has the author "agent" and the version 2

    @S4 @RN-01 @RN-02
    Scenario: Refuse an empty reply or a version that does not exist
        Given question 7 is open
        When Ana replies "see v7" to question 7 about version 7
        Then the reply is refused on "version"
        When Ana replies "" to question 7
        Then the reply is refused on "body"
        When the agent replies "   " to question 7
        Then the reply is refused on "body"
        And question 7 has 0 replies and is open

    @S5 @RN-05 @RN-06
    Scenario: Resolve an answered question and reopen it
        Given question 7 is answered
        When Ana resolves question 7
        Then question 7 is resolved
        When Ana reopens question 7
        Then question 7 is open

    @S6 @RN-05
    Scenario: Resolve a question straight from open
        Given question 7 is open and has no replies
        When Ana resolves question 7
        Then question 7 is resolved

    @S7 @RN-07
    Scenario: A question that does not exist gives a 404
        When Ana resolves question 999999 of "2026-12-01-standup"
        Then Ana gets a 404

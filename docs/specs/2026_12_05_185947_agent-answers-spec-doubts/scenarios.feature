@SPC-04
Feature: The agent answers spec doubts
    In order to decide a doubt with the facts of the code
    As an Agent
    I want to read the doubts of a product and answer each one

    Background:
        Given the product "overthinking-canvas" of the team "studio" has a check of the repo "canvas"
        And "ENG-07/S3" is a Doubt with the note "tooltip under zoom?"

    @S1 @RN-01 @RN-02
    Scenario: List the doubts
        Given "CNV-01/S1" is In
        And "OLD-01/S1" is a Doubt and the latest check has no spec "OLD-01"
        When the agent calls spec_doubts for "overthinking-canvas"
        Then the result lists "ENG-07/S3" and "OLD-01/S1" only
        And "ENG-07/S3" has its spec title, its scenario title, the note "tooltip under zoom?" and the answer null
        And "OLD-01/S1" has null titles

    @S2 @RN-03 @RN-06
    Scenario: Answer a doubt
        When the agent calls spec_answer for "ENG-07/S3" with "yes, it scales with the zoom"
        Then the decision of "ENG-07/S3" has that answer and an answered_at
        And its verdict is still "doubt"
        And the review page shows the answer on "ENG-07/S3"
        When the agent answers "ENG-07/S3" again with "no, it keeps its size"
        Then the answer is "no, it keeps its size"

    @S3 @RN-04
    Scenario: An anchor without a doubt is refused
        Given "CNV-01/S1" is In
        When the agent calls spec_answer for "CNV-01/S1" with "it is done"
        Then the result has isError true
        And the error says "CNV-01/S1" has no doubt
        And the decision of "CNV-01/S1" has no answer

    @S4 @RN-05
    Scenario: An unknown product is refused
        When the agent calls spec_doubts for "nope"
        Then the result has isError true
        And the error is "the product \"nope\" does not exist. Send a spec_check first."

    @S5 @RN-03
    Scenario: An answered doubt still blocks the freeze
        Given the agent answered "ENG-07/S3"
        When a member freezes the scope "v1"
        Then the freeze is refused

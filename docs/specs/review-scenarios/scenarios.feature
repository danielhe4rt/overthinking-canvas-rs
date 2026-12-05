@SPC-02
Feature: Review scenarios with In, Out or Doubt
    In order to decide the scope of a product one scenario at a time
    As a Member
    I want to mark each scenario In, Out or Doubt

    Background:
        Given Ana is a member of the team "studio"
        And the team "studio" has the spec product "overthinking-canvas" with a check of the repo "canvas"

    @S1 @RN-01 @RN-02
    Scenario: Mark a scenario In
        When Ana posts the verdict "in" for the anchor "CNV-01/S1"
        Then Ana goes back to the review page
        And the product has one decision for "CNV-01/S1" with the verdict "in"
        When Ana posts the verdict "out" for "CNV-01/S1"
        Then the product still has one decision for "CNV-01/S1" and its verdict is "out"

    @S2 @RN-03
    Scenario: An Out without a reason is backlog
        When Ana posts the verdict "out" for "CNV-07/S8" without a reason
        Then the decision of "CNV-07/S8" has the reason "backlog"
        When Ana posts the verdict "in" for "CNV-07/S8" with the reason "discard"
        Then the decision of "CNV-07/S8" has no reason

    @S3 @RN-04
    Scenario: A doubt carries the question for the agent
        When Ana posts the verdict "doubt" for "ENG-07/S3" with the note "tooltip under zoom?"
        Then the decision of "ENG-07/S3" is a doubt with the note "tooltip under zoom?"

    @S4 @RN-05
    Scenario: A change of verdict clears the answer
        Given "ENG-07/S3" is a doubt that the agent answered "yes, it scales with the zoom"
        When Ana posts the verdict "doubt" for "ENG-07/S3" again
        Then the answer is still "yes, it scales with the zoom"
        When Ana posts the verdict "in" for "ENG-07/S3"
        Then the decision of "ENG-07/S3" has no answer and no answered_at

    @S5 @RN-06
    Scenario: Clear a verdict
        Given "CNV-01/S1" is In
        When Ana posts a null verdict for "CNV-01/S1"
        Then the product has no decision for "CNV-01/S1"

    @S6 @RN-07
    Scenario Outline: A wrong field is refused
        When Ana posts the anchor "<anchor>" with the verdict "<verdict>" and the reason "<reason>" as JSON
        Then the response is 422 with an error on "<field>"
        And the product has no decision

        Examples:
            | anchor       | verdict | reason  | field   |
            | CNV-01       | in      |         | anchor  |
            | CNV-01/RN-01 | in      |         | anchor  |
            | CNV-01/S1    | maybe   |         | verdict |
            | CNV-01/S1    | out     | someday | reason  |

    @S7 @RN-08
    Scenario: Only members of the team decide
        Given Carla is a member of the team "acme" only
        When Carla posts the verdict "in" for "CNV-01/S1" on "/t/studio/specs/overthinking-canvas/decisions"
        Then Carla gets a 404
        When a visitor posts the same verdict
        Then the visitor goes to "/login"
        And the product has no decision

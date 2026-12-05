@ACC-05
Feature: Keep each team behind its members
    In order to keep client canvases inside one team
    As a Member
    I want only members of a team to reach its pages

    @S1 @RN-01
    Scenario: A visitor is sent to log in
        Given the team "studio" has the canvas "2026-12-01-standup"
        When a visitor opens "/t/studio/c/2026-12-01-standup"
        Then the visitor goes to "/login"

    @S2 @RN-02
    Scenario: An outsider gets a 404 on every page of another team
        Given "owner@acme.test" is not a member of "studio"
        When "owner@acme.test" opens "/t/studio", "/t/studio/questions" or "/t/studio/settings/agent"
        Then each page answers 404
        And "/t/does-not-exist" also answers 404

    @S3 @RN-02
    Scenario: An outsider cannot post a question in another team
        Given "owner@acme.test" is not a member of "studio"
        When "owner@acme.test" posts the question "can I see this?" on "/t/studio/c/2026-12-01-standup"
        Then the request answers 404
        And no question is saved

    @S4 @RN-03
    Scenario: A canvas of another team is not found inside my team
        Given the team "acme" has the canvas "2026-12-01-standup"
        And "owner@acme.test" is a member of "acme" and "studio"
        When "owner@acme.test" opens "/t/studio/c/2026-12-01-standup"
        Then the page answers 404

    @S5 @RN-04
    Scenario: A signed link opens the view without a session
        Given a signed link to "/t/studio/c/2026-12-01-standup/view?v=1" valid for 5 minutes
        When a visitor opens the link
        Then the canvas view answers 200
        When a visitor opens the same link with "v=2"
        Then the visitor goes to "/login"

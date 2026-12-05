@ACC-04
Feature: Create, rename and delete teams
    In order to share canvases with a group
    As a Member
    I want to create teams and manage them

    @S1 @RN-01 @RN-02
    Scenario: Create a team
        Given I am logged in as "ana@example.com"
        When I create the team "Acme Research"
        Then the team "acme-research" exists with me as its owner
        And I go to "/t/acme-research"

    @S2 @RN-02 @RN-03
    Scenario: Two teams with the same name get different slugs
        Given the team "ana-lima" exists
        When "two@example.com" creates the personal team "Ana Lima"
        And "two@example.com" creates the team "Settings"
        Then the new teams have the slugs "ana-lima-2" and "settings-2"

    @S3 @RN-02
    Scenario: Accents fold into the slug
        When I create the team "Pesquisa Ação"
        Then the team has the slug "pesquisa-acao"

    @S4 @RN-04
    Scenario: An admin renames the team and the slug stays
        Given I am an admin of the team "acme"
        When I rename it to "Acme Labs"
        Then the team name is "Acme Labs"
        And the team slug is still "acme"
        And I see "Team renamed."

    @S5 @RN-04
    Scenario: A member cannot rename the team
        Given I am a member of the team "studio"
        When I rename it to "Mine now"
        Then I get a 403
        And the team name does not change

    @S6 @RN-05
    Scenario: A personal team cannot be deleted
        Given I own the personal team "just-me"
        When I delete the team "just-me"
        Then I get a 403 with "A personal team cannot be deleted."

    @S7 @RN-05 @RN-06
    Scenario: The owner deletes a shared team with its canvases
        Given I own the shared team "studio" with the canvas "2026-12-01-standup"
        When I delete the team "studio"
        Then I go to "/"
        And the team "studio" does not exist
        And the canvas "2026-12-01-standup" does not exist

    @S8 @RN-07
    Scenario: The pages list my teams and the current one
        Given I own "studio" and I am an admin of "acme"
        When I open "/t/acme"
        Then the shared teams are "acme" as admin and "studio" as owner
        And the current team is "acme"

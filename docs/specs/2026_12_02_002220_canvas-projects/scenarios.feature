@CNV-04
Feature: File canvases under projects
    In order to keep canvases of each initiative together
    As an Agent
    I want meta.project to file the canvas under a project of my team

    @S1 @RN-01
    Scenario: The first canvas of a project creates it
        Given the team "studio" has no project
        When the agent publishes a canvas with meta.project "Onboarding Rework"
        Then the team "studio" has 1 project with the slug "onboarding-rework"
        And the canvas is filed under it
        When the agent publishes another canvas with meta.project "onboarding rework"
        Then the team still has 1 project

    @S2 @RN-02
    Scenario: Two teams with the same project name
        Given the team "studio" has the project "Onboarding Rework"
        When an agent of the team "acme" publishes a canvas with meta.project "Onboarding Rework"
        Then the team "acme" has its own project "onboarding-rework"
        And the canvas of "acme" is not filed under the project of "studio"

    @S3 @RN-03 @RN-07
    Scenario: A rename keeps the slug the agent uses
        Given the team "studio" has the project "Onboarding" with the slug "onboarding"
        When the owner renames it to "Onboarding 2027"
        Then the slug is still "onboarding"
        When the agent publishes a canvas with meta.project "Onboarding"
        Then the canvas is filed under "Onboarding 2027"
        And its card shows the project "Onboarding 2027"

    @S4 @RN-04 @RN-06
    Scenario: Deleting a project keeps its canvases
        Given the project "Onboarding" has the canvas "2026-12-05-kickoff"
        When the owner deletes the project
        Then the canvas "2026-12-05-kickoff" stays in the team "studio"
        And the canvas has no project
        And the projects page counts 1 canvas without a project

    @S5 @RN-05
    Scenario: A member cannot rename or delete a project
        Given "plain@example.com" is a member of "studio"
        When they rename the project "Onboarding" to "Mine"
        Then the request is refused with 403
        And the project name is still "Onboarding"

    @S6 @RN-02
    Scenario: A project of another team is not found
        Given the team "acme" has the project "Secret"
        When the owner of "studio" deletes it through "/t/studio/settings/projects"
        Then the answer is 404
        And the project "Secret" still exists

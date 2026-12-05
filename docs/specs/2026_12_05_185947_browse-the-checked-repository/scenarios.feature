@SPC-05
Feature: Browse the checked repository and switch repos
    In order to compare the specs of a product with each repo that holds it
    As a Member
    I want to list the products and open the review of any repo

    Background:
        Given Ana is a member of the team "studio"
        And the product "overthinking-canvas" has a check of the repo "canvas-laravel" at commit "aaa1111"
        And then a check of the repo "canvas" at commit "234d646"

    @S1 @RN-01
    Scenario: List the products of the team
        Given "CNV-01/S1" is In and "ENG-07/S3" is a Doubt
        When Ana opens "/t/studio/specs"
        Then the page "Specs/Index" lists "overthinking-canvas" with the repos "canvas" and "canvas-laravel"
        And the product shows decided 1 and doubts 1

    @S2 @RN-02 @RN-06
    Scenario: Open the review on the most recent repo
        When Ana opens "/t/studio/specs/overthinking-canvas"
        Then the page "Specs/Show" has the repo "canvas" and the commit "234d646"
        And each spec has the raw text of its spec.md and scenarios.feature
        And the check has the raw roles.md

    @S3 @RN-03 @RN-04 @RN-05
    Scenario: Switch to another repo
        Given "CNV-01/S1" is In
        And only the check of "canvas-laravel" has coverage for "CNV-01/S1"
        When Ana opens "/t/studio/specs/overthinking-canvas?repo=canvas-laravel"
        Then the page has the repo "canvas-laravel" and the commit "aaa1111"
        And the coverage has "CNV-01/S1"
        And the decision of "CNV-01/S1" is "in", as on the repo "canvas"

    @S4 @RN-03
    Scenario: A repo without a check is not found
        When Ana opens "/t/studio/specs/overthinking-canvas?repo=other"
        Then Ana gets a 404

    @S5 @RN-07
    Scenario: Only members of the team see the review
        Given Carla is a member of the team "acme" only
        When Carla opens "/t/studio/specs" and "/t/studio/specs/overthinking-canvas"
        Then Carla gets a 404 on both
        When a visitor opens "/t/studio/specs"
        Then the visitor goes to "/login"

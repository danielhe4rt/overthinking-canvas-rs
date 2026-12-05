@ACC-01
Feature: Sign up and sign in
    In order to keep my canvases behind my own account
    As a Visitor
    I want to create an account and log in

    @S1 @RN-01 @RN-02 @RN-03
    Scenario: Sign up creates the account and its personal team
        Given no account uses "ana@example.com"
        When a visitor signs up with name "Ana Lima", email "Ana@Example.com" and password "a-long-password" twice
        Then the account "ana@example.com" exists
        And the personal team "ana-lima" exists with "ana@example.com" as its owner
        And the visitor is logged in

    @S2 @RN-01
    Scenario: Sign up refuses an email in use
        Given an account uses "ana@example.com"
        When a visitor signs up with email "ana@example.com"
        Then the form shows an error on "email"
        And no new account exists

    @S3 @RN-02 @RN-04
    Scenario: Login checks the password
        Given an account "owner@studio.test" with password "password"
        When a visitor logs in with "owner@studio.test" and password "wrong"
        Then the visitor is still a visitor
        When the visitor logs in with "OWNER@studio.test" and password "password"
        Then the visitor is logged in as "owner@studio.test"

    @S4 @RN-04
    Scenario: Too many failed logins are refused for a minute
        Given an account "owner@studio.test"
        And 5 failed logins for "owner@studio.test" from one address in the last minute
        When a visitor logs in with the right password from the same address
        Then the login is refused
        And the visitor is still a visitor

    @S5 @RN-05 @RN-06
    Scenario: The home page opens the home team
        Given "ana@example.com" owns the personal team "ana-lima"
        And "ana@example.com" is a member of the team "acme"
        When she opens "/"
        Then she goes to "/t/ana-lima"

    @S6 @RN-06
    Scenario: An account without a team gets a personal team
        Given the account "bia@example.com" belongs to no team
        When she opens "/"
        Then a personal team named after her exists
        And she goes to that team

    @S7 @RN-07
    Scenario: A visitor is sent to the login page
        When a visitor opens "/t/studio/questions"
        Then the visitor goes to "/login"

@ENG-04
Feature: Read a canvas in another language
    In order to read or share a canvas in my language
    As a Member
    I want the same canvas with its texts translated

    @S1 @RN-01 @RN-02 @RN-05
    Scenario: Switch to English
        Given a document with meta.lang "pt" and translations.en {"/frames/4/title": "Push order"}
        And the frame 4 title is "Ordem do push"
        When the member opens the canvas
        Then the language bar shows "PT" and "EN" with PT pressed
        When the member clicks "EN"
        Then the frame 4 title is "Push order"
        And html has lang "en" and oc.lang is "en"

    @S2 @RN-02
    Scenario: A missing translation falls back
        Given translations.en has no entry for "/frames/2/body/0/text"
        When the member reads the canvas in English
        Then that text shows in Portuguese
        And the other texts show in English

    @S3 @RN-03
    Scenario: Questions stay on the same item
        Given a question pinned to "/frames/4/body/0/nodes/0" in Portuguese
        When the member switches to English
        Then the badge "1" still shows on that node

    @S4 @RN-04
    Scenario: The address wins over the saved choice
        Given oc.lang is "en"
        When the member opens "/c/2026-12-01-standup?lang=pt"
        Then the iframe opens "/view?v=1&embed=1&lang=pt"
        And the canvas shows in Portuguese

    @S5 @RN-04
    Scenario: An unknown language is ignored
        Given the document has only pt and en
        When the member opens the engine with "?lang=fr"
        Then the canvas shows in the saved or the document language

    @S6 @RN-05
    Scenario: A single language has no bar
        Given a document with meta.lang "en" and no translations
        When the member opens the canvas
        Then the language bar is hidden

    @S7 @RN-06
    Scenario: Bad translations are refused
        Given a document with meta.lang "pt"
        And translations.en has "/frames/4/body/0/nodes/0/id" and "/frames/4/body/0/nodes/9/label" for a node that does not exist
        And translations.pt has one entry
        When the agent validates the document
        Then the errors include "translations.pt: pt is already the language of the document (meta.lang)"
        And the errors name "/frames/4/body/0/nodes/0/id" and "/frames/4/body/0/nodes/9/label"

    @S8 @RN-07
    Scenario: Partial coverage is a warning
        Given translations.en covers every text except "/frames/4/body/0/nodes/0/label"
        And it also translates "/people/daniel/full"
        When the agent validates the document
        Then there is no error
        And the only warning says the texts of en minus one are translated and they show in pt

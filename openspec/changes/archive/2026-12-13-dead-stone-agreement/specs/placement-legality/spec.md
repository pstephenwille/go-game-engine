## ADDED Requirements

### Requirement: Reject a Placement while an agreement Move is due

A Placement SHALL be reported as `dead-stone-proposal-due` while a Dead Stone Proposal is due, and as `answer-due` while one awaits an answer.

#### Scenario: Black places instead of proposing

- **WHEN** both Players have just passed and Black places a Stone on an empty Point
- **THEN** it is reported as `dead-stone-proposal-due`

#### Scenario: White places instead of answering

- **WHEN** a Dead Stone Proposal awaits an answer and White places a Stone
- **THEN** it is reported as `answer-due`

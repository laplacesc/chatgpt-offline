# Spec Delta

## MODIFIED Requirements

### Requirement: Strict official identity and Authenticode signature pinning
The system SHALL verify both a valid Authenticode digital signature and exact official identity (`Name = OpenAI.Codex`, `Publisher = CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B`, and a signer certificate whose subject `CN` equals that publisher `CN` exactly after X.500 RDN parsing), and MUST NOT allow any force option to bypass identity, signature, or architecture checks.

#### Scenario: Valid signature from a non-OpenAI publisher
- **WHEN** an MSIX archive carries a valid Authenticode signature whose signer subject or manifest publisher differs from `CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B`
- **THEN** trust verification rejects the package even when the force flag is enabled

#### Scenario: Unsigned or tampered MSIX package
- **WHEN** the package signature is missing, invalid, or broken by file modification
- **THEN** trust verification fails with a signature error and halts installation

#### Scenario: Signer subject that merely contains the publisher string
- **WHEN** the signer subject is `CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B-evil, O=Attacker` or lists the publisher only inside another RDN value
- **THEN** trust verification rejects the package because the `CN` is not an exact match

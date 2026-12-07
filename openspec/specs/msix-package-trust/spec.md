# msix-package-trust Specification

## Purpose

定义官方 MSIX 安装包自动发现、内部清单解析、数字签名验证与官方发布者身份固定校验规则，保证仅受信任且与本机兼容的官方 ChatGPT 桌面版安装包可以通过检查。

## Requirements

### Requirement: Automatic local MSIX package discovery
When no explicit package path is supplied, the system SHALL search `pkg/` by preferring `ChatGPT-<arch>.msix` matching the host CPU architecture and otherwise selecting the most recently modified `.msix` file.

#### Scenario: Architecture-matched file exists in pkg directory
- **WHEN** `pkg/` contains `ChatGPT-x64.msix` alongside another `.msix` file on an `x64` host
- **THEN** package resolution selects `ChatGPT-x64.msix`

#### Scenario: Only custom-named MSIX files exist in pkg directory
- **WHEN** `pkg/` contains custom-named `.msix` files without `ChatGPT-<arch>.msix`
- **THEN** package resolution selects the most recently modified `.msix` file

### Requirement: Package size and manifest validation
The system SHALL reject packages smaller than 100 MiB as incomplete and SHALL parse `AppxManifest.xml` inside the MSIX archive to extract identity name, version, processor architecture, publisher, display name, and whether a `windows.service` extension requires administrator privileges.

#### Scenario: Truncated or undersized package file
- **WHEN** the selected MSIX file size is below 100 MiB
- **THEN** validation fails with an incomplete-package error before deployment begins

#### Scenario: Host architecture mismatch
- **WHEN** the manifest `ProcessorArchitecture` does not match the host architecture (`x64` or `arm64`)
- **THEN** validation fails with an explicit architecture mismatch error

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

### Requirement: Offline license XML validation
When resolving `ChatGPT-License.xml` for machine-wide provisioning, the system SHALL parse the XML and confirm its root element is `License`, ignoring invalid or malformed license files with a warning rather than aborting installation.

#### Scenario: Malformed license XML file
- **WHEN** `pkg/ChatGPT-License.xml` is corrupted or lacks a `License` root element
- **THEN** the system logs a warning, skips the license file, and proceeds with license-less provisioning fallback

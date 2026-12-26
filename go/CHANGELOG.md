# Changelog

All notable changes to this module are in this file. The form follows https://keepachangelog.com/en/1.1.0/.

Each release is the git tag `go/v<version>`.

## Unreleased

- Bulk call: `CallBatch`, `BulkFind`, `BulkFunctions` and `BulkStatus` run `convert`, `convert_u` or `factor_value` on a whole column with one call. A bad row is NaN with a status code.

## [0.1.2]

First Go release. It holds:

- Unit algebra: `Product`, `Quotient`, `Power`, `Root`, `FactorValue`, `NewConversion`.
- Lookup: `FindUnit`, `FindPrefix`.
- Conversion: `Convert`, `ConvertExact`, `ConvertText`.
- Text: `FormatBase`, `SymbolOf`, `ParseUnit`.
- Signatures: `Arguments`, `FindArgument`, `CheckArgument`.

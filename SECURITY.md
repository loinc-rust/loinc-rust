# Security

Please report vulnerabilities privately through GitHub:
<https://github.com/loinc-rust/loinc-rust/security/advisories/new>.
Do not open a public issue for a security problem.

Releases after 0.5.1 have build provenance attestations. To check that a
downloaded archive was built by this repository's release workflow:

```sh
gh attestation verify loinc-VERSION-TARGET.tar.gz -R loinc-rust/loinc-rust
```

For any release, `SHA256SUMS` lists the archives' checksums.

Supported: the latest published release of the `loinc-rust`, `loinc-core`, `loinc-fake`, and `loinc-cli` crates.

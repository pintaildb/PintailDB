# pintail-aws

`pintail-aws` finds AWS credentials and the region the way the AWS SDKs do, for the `credential_chain` secret
provider: SQL users can write `CREATE SECRET (TYPE s3, PROVIDER credential_chain, CHAIN '...', PROFILE '...')` and
have keys read from the environment, `~/.aws` profiles, `credential_process`, SSO, STS AssumeRole, web identity, the
container endpoint or instance metadata. It also registers the `load_aws_credentials` stubs, which point users to
that secret. The crate returns credentials and a region; `pintail-main` builds the secret from them, and the S3 file
system of `pintail-httpfs` signs requests with it.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `Credentials`, `Environment` (`system`, `fixed`, `set_system_environment`), `DEFAULT_CREDENTIALS_SETTING`, `LOAD_AWS_CREDENTIALS_REMOVED`; ISO 8601 times, hex and URL encoding for SigV4 |
| `src/chain.rs` | `ChainRequest`, `Resolved`, `resolve`: checks the secret's options, resolves the region (`resolve_region`) and runs the default or a custom chain (`default_chain`, `config_profile`) |
| `src/providers.rs` | `Provider` and its `credentials`: environment, profile keys, `credential_process`, SSO, STS AssumeRole and AssumeRoleWithWebIdentity, IMDSv2, `ContainerEndpoint`; SigV4 signing of STS calls |
| `src/profile.rs` | `ProfileFile`: parses `~/.aws/config` and `~/.aws/credentials` (`[default]`, `[profile x]`, `[sso-session x]`); `profile_name`, `merged_profile` and the file paths |
| `src/functions.rs` | `register`: adds `load_aws_credentials()`, which fails with a message pointing to a `credential_chain` secret |
| `tests/chain.rs` | each provider against a fixed `Environment`, files in a temporary home and local mock endpoints |

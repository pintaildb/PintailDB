# pintail-aws

`pintail-aws` finds AWS credentials and the region the way the AWS SDKs do, for the `credential_chain` secret
provider (`CREATE SECRET (TYPE s3, PROVIDER credential_chain)`). It is a port of the C++ baseline's aws extension
(the commit `cpp-baseline/.github/config/extensions/aws.cmake` pins), which links the AWS SDK for C++. This crate has
its own providers instead of the Rust SDK's `aws-config`, which would add about 190 crates to the build (among them
`aws-lc-sys`, a C library built with CMake, and the generated STS, SSO and SSO-OIDC clients): the providers make a
few HTTP requests, which go through the client of [`pintail-httpfs`](../pintail-httpfs/README.md), and STS requests
are signed here with SigV4. It uses `pintail-common` (errors, values) and `pintail-core` (to register the table
function `load_aws_credentials`). The crate returns credentials and a region; [`pintail-main`](../pintail-main/README.md)
makes the secret of them (`src/secret/aws_secrets.rs`), behind its default cargo feature `aws` (which turns on
`httpfs` too). The S3 file system in `pintail-httpfs` then signs requests with that secret. The work is "Done,
phase 375" in [`docs/OBJECT_STORAGE_DESIGN.md`](../../docs/OBJECT_STORAGE_DESIGN.md).

## At a glance

| | |
|---|---|
| Lines of Rust | 1,385 (`find src -name '*.rs' \| xargs cat \| wc -l`); the integration tests in `tests/chain.rs` add 608 |
| Entry points | `resolve(env, &ChainRequest) -> Result<Resolved>`, `Environment` (`system`, `fixed`, `set_system_environment`), `functions::register`, `DEFAULT_CREDENTIALS_SETTING` |
| C++ ported | the aws extension: `src/aws_secret.cpp` (its custom provider chain, `CreateAWSSecretFromCredentialChain`, `ConstructErrorMessage`, `GetAwsProfile`), `src/utils/utils.cpp` (`ResolveAwsRegion`), `src/create_aws_legacy_function_stubs.cpp`; and the AWS SDK for C++ providers it uses (`DefaultAWSCredentialsProviderChain`, the environment, profile, process, SSO, STS, instance and container providers, the profile file loader) |

## Using it

The provider is built in. `LOAD aws` (or `INSTALL aws`) succeeds; `LOAD aws` also adds the `aws_default_credentials`
setting and the `aws_default` secret storage (below).

```sql
-- the default chain: environment, profile keys, credential_process, web identity, SSO, container or instance
CREATE SECRET a (TYPE s3, PROVIDER credential_chain);
SELECT count(*) FROM 's3://bucket/data/*.parquet';

-- a chosen chain and profile, refreshed when S3 refuses the credentials
CREATE SECRET d (TYPE s3, PROVIDER credential_chain, CHAIN 'config', PROFILE 'dev', REFRESH 'auto');

-- assume a role (STS); the 'sts' and 'web_identity' chains refresh unless told otherwise
CREATE SECRET r (TYPE s3, PROVIDER credential_chain, CHAIN 'sts', ASSUME_ROLE_ARN 'arn:aws:iam::123:role/reader');

-- explicit options override what the chain found
CREATE SECRET o (TYPE s3, PROVIDER credential_chain, CHAIN 'env', REGION 'us-east-2');

-- no credentials at all: requests go unsigned
CREATE SECRET n (TYPE s3, PROVIDER none, SCOPE 's3://public-bucket');
```

`credential_chain` is registered for the types `s3`, `r2`, `gcs`, `aws` and `rds`. Its options are those of the
`config` provider (`KEY_ID`, `SECRET`, `REGION`, `SESSION_TOKEN`, `ENDPOINT`, `URL_STYLE`, `USE_SSL`,
`URL_COMPATIBILITY_MODE`, the `HTTP_PROXY*` options, `REFRESH`, `ACCOUNT_ID` for `r2`) plus:

| Option | Meaning |
|---|---|
| `CHAIN` | providers to try in order, separated by `;`: `env`, `config`, `process`, `sso`, `sts`, `web_identity`, `instance`, `container` |
| `PROFILE` | the profile of `~/.aws/config` and `~/.aws/credentials` (default: `AWS_PROFILE`, `AWS_DEFAULT_PROFILE`, `default`) |
| `ASSUME_ROLE_ARN`, `EXTERNAL_ID` | the role for `sts` (needs `CHAIN`) |
| `WEB_IDENTITY_TOKEN_FILE`, `SESSION_NAME` | for `web_identity` |
| `VALIDATION` | `exists` (default: no credentials is an error) or `none` |

The region is `REGION`, else `s3_region`, `AWS_REGION`, `AWS_DEFAULT_REGION`, then the profile's `region`. The
provider needs `enable_external_access`.

**Default secrets.** After `LOAD aws`, the `aws_default` storage holds `__aws_default` (type `aws`) and
`__aws_default_s3` (type `s3`), shown with provider `lazy` until the first lookup resolves the default chain. Any
explicit secret that matches wins over them. They are skipped when `aws_default_credentials` is false, when external
access is off, and (for S3) when an `s3_access_key_id`, `s3_secret_access_key`, `s3_session_token` or `s3_endpoint`
setting is set.

`load_aws_credentials()` and `load_aws_credentials(profile)` exist only to give the C++ error that they are no
longer supported and that a `credential_chain` secret is the way.

## Layout

| File | What it holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `Credentials`, `Environment` (the process's variables and home, or a fixed set for tests), `set_system_environment`, `DEFAULT_CREDENTIALS_SETTING`, `LOAD_AWS_CREDENTIALS_REMOVED`; ISO 8601 times, hex and URL encoding for SigV4 |
| [`src/chain.rs`](src/chain.rs) | `ChainRequest`, `Resolved`, `resolve`; the default chain, custom chains from `CHAIN`, `resolve_region`, `config_profile`, the C++ error messages |
| [`src/providers.rs`](src/providers.rs) | `Provider` and each provider's `credentials`: environment, profile keys, `credential_process`, SSO, STS AssumeRole, AssumeRoleWithWebIdentity, instance metadata (IMDSv2), container endpoint; the SigV4 signing of STS calls |
| [`src/profile.rs`](src/profile.rs) | `ProfileFile`: the shared config and credentials files (`[default]`, `[profile x]`, `[sso-session x]`), file paths, `merged_profile` |
| [`src/functions.rs`](src/functions.rs) | `register`: the `load_aws_credentials` stubs |
| [`tests/chain.rs`](tests/chain.rs) | each provider against fake files and local mock endpoints |

## Key types and APIs

- `ChainRequest`: what `CREATE SECRET` gave (type, `PROFILE`, `CHAIN`, `ASSUME_ROLE_ARN`, `EXTERNAL_ID`,
  `WEB_IDENTITY_TOKEN_FILE`, `SESSION_NAME`, `VALIDATION`, `REGION`) and what the connection says
  (`enable_external_access`, `s3_region`).
- `resolve(&Environment, &ChainRequest) -> Result<Resolved>`: `Resolved` has the `Credentials` (key, secret, session
  token, expiry) or none, the region, the chain used and the profile, and whether no region was found.
- `Environment`: everything the providers read of the process. `Environment::system()` is the real one unless
  `set_system_environment` put a fixed one in its place, so that tests never read the machine's own credentials.
- `providers::Provider`: one enum variant per provider; `credentials(&env)` returns `Some` or `None`.

## How it works

`resolve` checks the options first (external access, `ASSUME_ROLE_ARN` without `CHAIN`, `VALIDATION`), then
resolves the region and builds the chain: the providers `CHAIN` names, or the profile's keys when only `PROFILE` is
given, or the SDK's default chain. A custom chain is checked as it is built (`sts` without a role and `container`
without the `AWS_CONTAINER_*` variables are errors; an unknown name too). The first provider that gives credentials
wins; a provider that fails (no file, no answer, an STS error) gives nothing and the chain goes on. When the default
chain finds nothing, the `config` chain is tried, so a profile that assumes a role still works. No credentials is an
error unless `VALIDATION 'none'`.

The providers:

- **env**: `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`.
- **config**: the profile's static keys (the credentials file winning over the config file), or AssumeRole when the
  profile or `ASSUME_ROLE_ARN` names a role, with source credentials from `source_profile`.
- **process**: the JSON the profile's `credential_process` prints.
- **sso**: role credentials from the SSO portal, for the token `aws sso login` cached under `~/.aws/sso/cache`.
- **sts** and **web_identity**: STS `AssumeRole` (signed with the source credentials, a session of 900 seconds) and
  `AssumeRoleWithWebIdentity` (unsigned, with the token of the token file).
- **instance**: IMDSv2 (a session token, the role, its credentials), off when `AWS_EC2_METADATA_DISABLED` is true.
- **container**: the ECS or EKS Pod Identity endpoint named by `AWS_CONTAINER_CREDENTIALS_RELATIVE_URI` or
  `AWS_CONTAINER_CREDENTIALS_FULL_URI`.

Endpoints can be moved, which the tests use: `AWS_EC2_METADATA_SERVICE_ENDPOINT`, `AWS_CONTAINER_CREDENTIALS_FULL_URI`,
`AWS_ENDPOINT_URL_STS`, `AWS_ENDPOINT_URL_SSO` and `AWS_ENDPOINT_URL`.

**Refresh.** A secret with `REFRESH 'auto'` keeps its `refresh_info`. When S3 answers 401 or 403, the S3 file system
asks the opener's secret refresher to rebuild the secret once and retries, unless `httpfs_enable_credential_refresh`
is off.

## Status and gaps

From [`docs/OBJECT_STORAGE_DESIGN.md`](../../docs/OBJECT_STORAGE_DESIGN.md) ("Done, phase 375") and the module
comments. Differences from the C++ baseline:

- RDS tokens are not generated: an `rds` secret is checked and made, but not usable. The Redshift, RDS and ARN
  storages, the `cloudformation_*` functions and the session id are not ported.
- SSO tokens are read from the cache and not refreshed through SSO-OIDC.
- AssumeRole from a profile: the expiry is STS's real one (C++ gives a placeholder), source credentials come from
  `source_profile` (C++ uses the default chain), and the session name is `pintaildb-<ms>`.
- The `config` provider still refuses `REFRESH`.
- The `aws_default` storage is listed after the other storages.

## Testing

```
cargo test -p pintail-aws -j 2
```

- Unit tests (6): config and credentials file parsing, full container URIs, STS answers, ISO 8601 times, the SigV4
  signature (against the AWS documentation's example) and URL encoding.
- [`tests/chain.rs`](tests/chain.rs) (9): the environment, profiles of both files, option errors, IMDSv2, container
  credentials, STS AssumeRole, web identity, SSO role credentials and `credential_process`, each with a fixed
  `Environment`, files in a temporary home and a local mock of the endpoints.

[`../pintail/tests/aws.rs`](../pintail/tests/aws.rs) checks the SQL side (secret strings, errors,
`load_aws_credentials`, the default secrets after `LOAD aws`, and a refresh after S3 refuses the credentials) against
`pintail_httpfs::test_server`:

```
cargo test -p pintail --test aws -j 2
```

The extension's own SQL tests were run once through the sqllogictest runner with a fake home; the results are in
"Done, phase 375" of the design document.

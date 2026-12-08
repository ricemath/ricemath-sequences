# Releasing pyrmathsequences to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them when a
`py-v*` tag is pushed. It uses PyPI trusted publishing, so no token or secret is stored.

## Trusted publisher (once, before the first release)

On PyPI, add a trusted publisher to the project `pyrmathsequences` with these fields:

- PyPI project: `pyrmathsequences`
- Owner: `ricemath`
- Repository: `ricemath-sequences`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.
4. The `publish` job checks that the version equals the tag and that every file in `dist`
   starts with `pyrmathsequences-`, then uploads the wheels to PyPI.

A `v*` tag (the Rust release) does not start this workflow.

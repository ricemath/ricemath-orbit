# Releasing pyrmathorbit to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI
when a `py-v*` tag is pushed. Nothing is uploaded by any other event. The publish job uses
PyPI trusted publishing, so no API token or secret is stored in the repository.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI before the first tag. It needs these fields:

- PyPI project: `pyrmathorbit`
- Owner: `ricemath`
- Repository: `ricemath-orbit`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.0` for version `0.1.0`.
4. The `wheels` jobs build the wheels. The `publish` job checks that the version in
   `python/pyproject.toml` equals the tag, checks that every file in `dist` starts with
   `pyrmathorbit-`, and then uploads them to PyPI.

A tag whose version does not match `python/pyproject.toml` fails in the `publish` job and
uploads nothing. A `v*` tag (the Rust release) does not start this workflow.

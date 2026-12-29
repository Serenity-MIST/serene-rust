#!/usr/bin/env bash
# What the build on GitHub has to do with this commit, as lines for $GITHUB_OUTPUT:
#   version=v0.1.2   from the root Cargo.toml, the one place that has it
#   release=true     on `main`, when that version is not published yet
#   tested=123       a run that built the very same files and passed everything: its installer is published, nothing is built twice
# Needs GH_TOKEN, GITHUB_REPOSITORY and GITHUB_REF; run it in a checkout of the commit.
set -euo pipefail
version=v$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1)
[[ $version =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "no version in Cargo.toml: $version" >&2; exit 1; }
echo "version=$version"
[[ $GITHUB_REF == refs/heads/main ]] || { echo release=false; echo tested=; exit 0; }
if [[ -n $(git ls-remote --tags origin "refs/tags/$version") ]]; then echo release=false; else echo release=true; fi
tested=
# only runs of this repository's own branches: a fork's run cannot be published
runs=$(gh api "repos/$GITHUB_REPOSITORY/actions/workflows/build.yml/runs?status=success&event=push&per_page=20" \
  --jq '.workflow_runs[] | select(.head_repository.id == .repository.id) | "\(.id) \(.head_sha)"')
while read -r id sha; do
  [[ -n $id ]] || continue
  git fetch -q --depth 1 origin "$sha" || continue
  # docs/ is in no program; everything else has to be the same to the last byte
  git diff --quiet "$sha" HEAD -- . ':(exclude)docs' || continue
  live=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/artifacts?name=Serene" --jq '[.artifacts[] | select(.expired | not)] | length')
  if [[ $live -gt 0 ]]; then tested=$id; echo "the same files passed in run $id ($sha)" >&2; break; fi
done <<< "$runs"
echo "tested=$tested"

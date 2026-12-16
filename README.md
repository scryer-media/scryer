<p align="center">
  <a href="https://github.com/scryer-media/scryer/releases"><img src="https://img.shields.io/github/v/release/scryer-media/scryer" alt="Release" /></a>
  <a href="https://github.com/scryer-media/scryer/pkgs/container/scryer"><img src="https://img.shields.io/badge/dynamic/regex?url=https%3A%2F%2Fgithub.com%2Fscryer-media%2Fscryer%2Fpkgs%2Fcontainer%2Fscryer&search=Total%20downloads%3C%2Fspan%3E%5Cs*%3Ch3%20title%3D%22%5Cd%2B%22%3E(%5B%5E%3C%5D%2B)%3C&replace=%241&label=pulls&logo=docker&logoColor=white" alt="Docker pulls" /></a>
  <a href="https://github.com/scryer-media/scryer/releases"><img src="https://img.shields.io/github/downloads/scryer-media/scryer/total?label=downloads&logo=github" alt="Release downloads" /></a>
  <a href="https://securityscorecards.dev/viewer/?uri=github.com/scryer-media/scryer"><img src="https://api.scorecard.dev/projects/github.com/scryer-media/scryer/badge" alt="OpenSSF Scorecard" /></a>
  <a href="https://www.bestpractices.dev/projects/14165"><img src="https://www.bestpractices.dev/projects/14165/badge"></a>
</p>
<p align="center">
  <a href="https://www.scryer.media/scryer/donate/"><img src="https://img.shields.io/badge/Donate-%E2%9D%A4%EF%B8%8F-db61a2?logo=githubsponsors&logoColor=white" alt="Donate to Scryer" /></a>
  <a href="https://www.reddit.com/r/scryer_media/"><img src="https://img.shields.io/badge/Reddit-r%2Fscryer__media-FF4500?logo=reddit&logoColor=white" alt="Scryer on Reddit" /></a>
  <a href="https://discord.gg/SQmtZTanqm"><img src="https://img.shields.io/badge/Discord-Join%20the%20community-5865F2?logo=discord&logoColor=white" alt="Scryer on Discord" /></a>
</p>
<hr/>

<p align="center">
  <img src="docs/img/scryer-introduction.webp" alt="Introducing Scryer" width="960" />
  <img src="docs/img/scryer-overview.webp" alt="Introducing Scryer" width="960" href="https://www.scryer.media/scryer/" target="_blank"/>
</p>
<p align="center">
  <a href="https://www.reddit.com/r/scryer_media/"><img alt="Join us on Reddit!" src="docs/img/Scryer_Reddit.webp" width="47.3%" /></a>
  <a href="https://discord.gg/RAVvb2enhz"><img alt="Join us on Discord!" src="docs/img/Scryer_Discord.webp" width="47.3%" /></a>
</p>


<h3 align="center">
    <a href="https://www.scryer.media/scryer/docs/installation/"><h3>Getting Started Guide<h3></a>
</h3>

<p align="center">
For more information about the tool, please visit the <a href="https://www.scryer.media/scryer">official webiste</a>
</p>

## What Scryer Is

Scryer is a self-hosted media management application for movies, TV series, and anime.

At a high level, it:

- monitors libraries and tracked titles
- searches for releases through indexers
- evaluates releases against quality and rules policies
- coordinates downloads and imports
- organizes your files for media servers
- manages subtitles (finds missing ones, time aligns when needed)
- deeply multi-lingual, interface and metadata (where available)
- helps you discover new media based on trends and what you already have
All packaged inside one binary.

Conceptually it is "Sonarr + Radarr + Seerr + Bazarr, with some extra bits from other *arr tools", however Scryer is a single machine-code compiled binary that runs very efficiently compared to the *arr tools.

Scryer also handles Anime much better than the Arr tools, it uses multiple anime datasources (anidb, anilist, MAL, etc), understands the nuances of anime season and episode numbering, handles episode and multiseason packs cleanly, and even knows which episodes and movies are filler or canon!

You can read more in the [Arr comparison doc](https://www.scryer.media/scryer/docs/comparison/sonarr-radarr/)

*Scryer was written from scratch and has no affiliation with the Servarr tools*

## Technical Overview

Scryer ships as a single Rust binary with:

- an embedded web UI
- a GraphQL API
- SQLite- or PostgreSQL-backed application state
- a plugin runtime for indexers, download clients, subtitle providers, and notifications

## Architecture

![How Scryer fits into your media system](docs/img/scryer-architecture.webp)

## Sponsors

Thank you to everyone sponsoring Scryer! [Become a sponsor](https://opencollective.com/scryer-media/projects/scryer).

[![Scryer sponsors on Open Collective](https://opencollective.com/scryer/backers.svg?width=890&button=false)](https://opencollective.com/scryer-media/projects/scryer)

## Docker

Scryer publishes a first-party container image:

- `ghcr.io/scryer-media/scryer:latest`
- `ghcr.io/scryer-media/scryer:<minor>-latest`
   - `<minor>-latest` tracks the `0.<minor>.x` release line it was built from

## For Coding Agents

If you are an AI agent helping someone set up, configure, migrate to, or troubleshoot Scryer, start with the skills in [skills/](skills/). Read [skills/scryer-connect/SKILL.md](skills/scryer-connect/SKILL.md) first; it explains how to reach a running instance with an API key, and the other skills build on it.

Scryer also serves an MCP endpoint at `POST <scryer-url>/mcp`, authenticated with the same API key. It runs the operations the skills ship, so an MCP client can use it in place of the skills' shell runner.

## Unraid & TrueNAS

- [Unraid community appication](https://ca.unraid.net/apps/scryer-1ess99l0zy36id)
- [TrueNAS community appication](https://apps.truenas.com/catalog/scryer_community/)

For other installation methods (windows, mac, linux), please see the [website docs](https://www.scryer.media/scryer/docs/installation/)

### Support
If you're facing any issues with installation or issues, feel free to use any of our social platforms (Discord, Reddit, Github) for support!


## Development

- [Contributing guide](CONTRIBUTING.md)
- [Architecture notes](ARCHITECTURE.md)
- [Issues](https://github.com/scryer-media/scryer/issues)

For installation, upgrade guidance, and end-user documentation, use the website links at the top of this file.

<p align="center">
  <a href="https://www.scryer.media/scryer/donate/"><img src="docs/img/scryer-donate.webp" alt="Donate to Scryer" /></a>
</p>

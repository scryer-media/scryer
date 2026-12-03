package rules
import rego.v1

# Scope: one series library, e.g. Amber Coast Shows. Deletes an episode's
# files 30 days after someone last watched it, on a show that is still
# monitored. An episode head reads input.episode; the title's own facts stay
# under input.facts. Save with maxTitlesPerRun 20.

delete_episode_files if {
	input.facts.monitored
	input.episode.facts.has_file
	input.episode.facts.watched_by_anyone
	days_since(input.episode.facts.last_watched_by_anyone_at) > 30
}

reasons contains "episode_watched_over_30_days_ago" if {
	input.episode.facts.watched_by_anyone
	days_since(input.episode.facts.last_watched_by_anyone_at) > 30
}

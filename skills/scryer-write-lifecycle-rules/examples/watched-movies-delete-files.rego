package rules
import rego.v1

# Scope: one movie library, e.g. Quiet Harbor Films. Deletes the files of a
# movie someone watched more than 60 days ago that nobody requested, and
# stops monitoring it. Save with graceDays 14 and maxTitlesPerRun 10.
# A movie whose watch history Scryer could not read is held, never matched.

watched_long_ago if {
	input.facts.watched_by_anyone
	days_since(input.facts.last_watched_by_anyone_at) > 60
}

delete_files if {
	watched_long_ago
	input.facts.has_file
	not input.facts.requested
}

reasons contains "watched_over_60_days_ago" if {
	watched_long_ago
}

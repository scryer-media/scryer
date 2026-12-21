package rules
import rego.v1

# Scope: one movie library, e.g. Amber Coast Films, that adds an "Ultra-HD"
# quality profile beside each title's main one. When a root the Ultra-HD files
# sit on is under 10% free, deletes those files and switches the Ultra-HD
# quality profile off for the title. The main quality profile's files, and
# the title's monitoring, are left alone. Save with maxTitlesPerRun 5.

ultra_hd_evaluation if {
	not input.quality_profile.main
	input.quality_profile.name == "Ultra-HD"
}

root_nearly_full if {
	some root in input.facts.storage_roots
	root.available_percent < 10
}

delete_files if {
	ultra_hd_evaluation
	input.facts.has_file
	root_nearly_full
}

reasons contains "root_under_10_percent_free" if {
	ultra_hd_evaluation
	root_nearly_full
}

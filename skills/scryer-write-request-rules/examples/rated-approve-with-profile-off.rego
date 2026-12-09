package rules
import rego.v1

# Scope: one movie library, e.g. Quiet Harbor Films (save with its id in
# libraryIds). Approves family-rated requests; everything else waits for a
# person. Approvals switch off the library's added "Ultra-HD" quality profile,
# which must be a quality profile that library adds.

family_rated if {
	input.facts.certification_rank <= 2
}

approve if {
	family_rated
	not input.facts.is_adult
}

reasons contains "family_rated" if {
	family_rated
}

disable_quality_profiles := ["Ultra-HD"] if {
	family_rated
}

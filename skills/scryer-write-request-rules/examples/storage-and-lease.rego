package rules
import rego.v1

# Scope: one series library, e.g. Amber Coast Shows. Refuses new requests
# while the library's root is nearly full, and gives approvals there a
# 90-day lease. If the free space cannot be read, Scryer holds this rule and
# the request waits for a person.

low_storage if {
	input.facts.storage_available_percent < 5
}

deny if {
	low_storage
}

reasons contains "storage_low" if {
	low_storage
}

set_lease_days := 90 if {
	not low_storage
}

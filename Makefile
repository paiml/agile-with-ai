# `make gate` is the Definition of Done for this repository. Run it before a
# change is merged or a lab tag is cut.

PV_OUT := target/pv
CONTRACTS = $(LAB)/contracts

.PHONY: gate fmt clippy test coverage lab-proof pv

gate: fmt clippy test coverage lab-proof pv

LAB := labs/agile-with-ai/lab-5-split-and-five-whys

fmt:
	cargo fmt --all -- --check
	cargo fmt --manifest-path $(LAB)/starter/Cargo.toml -- --check
	cargo fmt --manifest-path $(LAB)/solution/Cargo.toml -- --check

clippy:
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

# Every line, function and region of the checker is run by a test.
coverage:
	cargo llvm-cov --workspace --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100

# The starter fails every test and the solution passes every test.
lab-proof:
	bash scripts/lab-proof.sh

pv:
	@mkdir -p $(PV_OUT)
	pv validate -q $(CONTRACTS)/lab-check-v1.yaml
	pv lint $(CONTRACTS) --binding $(CONTRACTS)/lab-check/binding.yaml --crate-dir $(LAB)/check \
	  --strict-test-binding --strict -f json > $(PV_OUT)/lint-lab-check.json
	jq -e '[.gates[] | select(.verdict == "Fail")] | length == 0' $(PV_OUT)/lint-lab-check.json > /dev/null
	pv ontology export --owl $(CONTRACTS)/ontology.yaml > $(PV_OUT)/ontology.owl
	pv ontology tbox $(CONTRACTS)/ontology.yaml > $(PV_OUT)/tbox.json
	jq -e '.consistent == true' $(PV_OUT)/tbox.json > /dev/null
	@echo "pv: validate, lint and ontology OK"

"""Project synchronous Rust decisions from the locked crates.io archive.

Every slice is taken from one reviewed release function. Replacements describe
the boundary with code outside the extraction, including async effects and
opaque digests. Rust typechecks the resulting code before Charon extracts MIR.
"""

import argparse
import hashlib
import io
import os
from pathlib import Path
import re
import tarfile
import textwrap


ROOT = Path(__file__).resolve().parents[2]
PACKAGE = "commonware-consensus-2026.11.0"
RELEASE = "14831a17fec0a5925d4c607c34aeb8d9963e17ae151abb858bd12b29cf745c5a"
UTILS_RELEASE = "4b180204ea5e160c02ddea982d470881c686d12f849c6dcc27e151031fc98f17"
CONSENSUS = ROOT / "crates/consensus/src/consensus"


def locked_archive(crate="commonware-consensus", checksum=RELEASE):
    package_name = f"{crate}-2026.11.0"
    lock = (ROOT / "Cargo.lock").read_text()
    package = [
        entry for entry in lock.split("[[package]]")
        if re.search(rf'^name = "{crate}"$', entry, re.M)
    ]
    assert len(package) == 1
    for field in ['version = "2026.11.0"',
                  'source = "registry+https://github.com/rust-lang/crates.io-index"',
                  f'checksum = "{checksum}"']:
        assert field in package[0].splitlines(), f"Unexpected Commonware lock: {field}"
    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    for path in sorted(cargo.glob(f"registry/cache/*/{package_name}.crate")):
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() == checksum:
            # Cargo build-script dependencies, including the archive itself.
            print(f"cargo:rerun-if-changed={path}")
            return tarfile.open(fileobj=io.BytesIO(data), mode="r:gz")
    raise SystemExit(f"Missing verified {package_name}.crate. Run cargo fetch --locked at the Tempo root.")


def source(archive, path):
    with archive.extractfile(f"{PACKAGE}/src/{path}") as file:
        return file.read().decode()


def replace(code, old, new):
    assert code.count(old) == 1, f"Expected one occurrence of {old!r}"
    return code.replace(old, new)


def section(code, start, stop):
    index = code.index(start)
    return code[index:code.index(stop, index + len(start))]


def body(code, function):
    start = re.search(rf"^( *)[^\n]*fn {function}(?:<|\()", code, re.M)
    assert start, f"Missing function {function}"
    opening = re.search(r"\{\n", code[start.end():])
    assert opening
    lines = code[start.end() + opening.end():]
    end = lines.index(f"\n{start[1]}}}")
    return textwrap.dedent(lines[:end])


def function(signature, statements):
    return f"{signature} {{\n{textwrap.indent(statements, '    ')}\n}}\n"


def proposal(archive):
    validation = source(archive, "marshal/coding/validation.rs")
    marshaled = source(archive, "marshal/coding/marshaled.rs")
    validate = replace(body(validation, "validate_proposal"),
                       "hash_context::<H, _>(context)", "context")
    route = textwrap.dedent(section(
        body(marshaled, "verify"),
        "let is_reproposal = payload == consensus_context.parent.1;",
        "if let Err(err) = validate_proposal",
    )).strip()
    route = replace(route, "consensus_context.parent.1", "parent")
    route = replace(
        route, "(!is_reproposal).then_some(&consensus_context)",
        "if !is_reproposal { Some(context_tag) } else { None }",
    )
    block = body(validation, "validate_block")
    for old, new in [
        ("block.commitment() != commitment", "!block_commitment.eq(commitment)"),
        ("parent.commitment() != parent_commitment", "!fetched_parent.eq(parent_commitment)"),
        ("is_block_in_expected_epoch(epocher, block.height(), context.epoch())", "matches!(mapped_epoch, Some(epoch) if epoch == context.epoch)"),
        ("block.parent() != parent.digest()", "execution_parent != fetched_parent.block"),
        ("has_contiguous_height(parent.height(), block.height())", "matches!(child_height.checked_sub(1), Some(previous) if previous == parent_height)"),
        ("let block_context = block.context();\n", ""),
        ("hash_context::<H, _>(&block_context)", "block_context_hash"),
        ("block_context != *context", "!block_context.eq(context)"),
    ]:
        block = replace(block, old, new)
    epoch_checks = source(archive, "marshal/application/validation.rs")
    boundary = replace(
        body(epoch_checks, "is_at_epoch_boundary"),
        "epocher.last(epoch).is_some_and(|last| last == block_height)",
        "matches!(last, Some(last) if last == block_height)",
    )
    reproposal = replace(
        body(epoch_checks, "is_valid_reproposal_at_verify"),
        "is_at_epoch_boundary(epocher, block_height, epoch)",
        "is_at_epoch_boundary(block_height, last)",
    )
    inferred = body(epoch_checks, "is_inferred_reproposal_at_certify")
    for old, new in [
        ("is_at_epoch_boundary(epocher, block_height, embedded_round.epoch())",
         "is_at_epoch_boundary(block_height, last_in_embedded_epoch)"),
        ("certify_round.view() > embedded_round.view()", "certify_view > embedded_view"),
        ("certify_round.epoch() == embedded_round.epoch()", "certify_epoch == embedded_epoch"),
    ]:
        inferred = replace(inferred, old, new)
    return (
        function("""pub(crate) fn validate_proposal(
    payload: &Commitment,
    expected_config: u64,
    context: Option<u64>,
) -> Result<(), ProposalError>""", validate)
        + "\n"
        + function("""pub(crate) fn verify_proposal(
    payload: &Commitment,
    parent: &Commitment,
    coding_config: u64,
    context_tag: u64,
) -> Result<bool, ProposalError>""",
                   route + """
if let Err(err) = validate_proposal(payload, coding_config, proposal_context) {
    return Err(err);
}
Ok(is_reproposal)""")
        + "\n"
        + function("""pub(crate) fn validate_block(
    block_commitment: &Commitment,
    fetched_parent: &Commitment,
    context: &Context,
    commitment: &Commitment,
    parent_commitment: &Commitment,
    execution_parent: u64,
    parent_height: u64,
    child_height: u64,
    mapped_epoch: Option<u64>,
    block_context: &Context,
    block_context_hash: u64,
) -> Result<(), BlockError>""", block)
        + "\n"
        + function("fn is_at_epoch_boundary(block_height: u64, last: Option<u64>) -> bool", boundary)
        + "\n"
        + function("""pub(crate) fn is_valid_reproposal_at_verify(
    block_height: u64,
    last: Option<u64>,
) -> bool""", reproposal)
        + "\n"
        + function("""pub(crate) fn is_inferred_reproposal_at_certify(
    block_height: u64,
    last_in_embedded_epoch: Option<u64>,
    embedded_epoch: u64,
    embedded_view: u64,
    certify_epoch: u64,
    certify_view: u64,
) -> bool""", inferred)
    )


def recovery(archive):
    types = source(archive, "marshal/coding/types.rs")
    actor = source(archive, "marshal/core/actor.rs")
    choose = textwrap.dedent(section(
        actor, "                let expected = if annotations.iter().any(",
        "\n                let Ok(block)",
    ))
    scan = section(choose, "annotations.iter().any(", ") {") + ")"
    # Translate this closure's exact test to an indexed, short-circuit scan.
    trust = textwrap.dedent(section(scan, "    matches!(\n        annotation,", "\n})"))
    choose = replace(choose, scan, "authenticates_commitment(annotations)")
    admission = textwrap.dedent(section(
        body(types, "from_decoded"),
        "    // Erasure coding is bounded",
        "    Ok(Self {",
    )).strip()
    encode = section(admission, "{\n        let encoding = inner.clone();", "\n};")
    for old, new in [
        ('commonware_codec::Error::Invalid(\n        "CodedBlock",\n        "config mismatch",\n    )', "DecodeError::Config"),
        ("let inner = Digested::compute(inner, &strategy).await;", "let digest = identity.digest(inner.execution);"),
        ("if inner.digest() != commitment.block()", "if digest != commitment.block"),
        ('commonware_codec::Error::Invalid(\n        "CodedBlock",\n        "block digest mismatch",\n    )', "DecodeError::Digest"),
        ("commitment.config()", "commitment.config"),
        ("// A certified commitment already fixes the coding root of these bytes,\n"
         "// so recomputing it would only re-derive the root already in `expected`.",
         "// Reuse the expected root for a trusted commitment."),
        ("let (root, shards) = match expected", "let root = match expected"),
        ("(commitment.root(), None)", "commitment.root"),
        (encode, "identity.root(config, inner.wire),"),
        ("let computed = Self::commit(&inner, root, config);", "let computed = Commitment {\n    block: digest,\n    root,\n    context: inner.context,\n    config,\n};"),
        ('commonware_codec::Error::Invalid(\n        "CodedBlock",\n        "commitment mismatch",\n    )', "DecodeError::Commitment"),
    ]:
        admission = replace(admission, old, new)

    expected = section(body(types, "from_decoded"), "let (ExpectedCommitment", "let strategy").strip()
    return (
        function("pub(crate) fn authenticates_commitment(annotations: &[Annotation]) -> bool",
                 """let mut index = 0;
while index < annotations.len() {
    let annotation = &annotations[index];
    if """ + trust.replace("\n", "\n    ") + """ {
        return true;
    }
    index += 1;
}
false""")
        + "\n"
        + function("""pub(crate) fn expected_commitment(
    annotations: &[Annotation],
    commitment: Commitment,
) -> ExpectedCommitment""", choose + "\nexpected")
        + "\n"
        + function("""pub(crate) fn from_decoded<T: Identity>(
    identity: &T,
    inner: &Response,
    config: u64,
    expected: ExpectedCommitment,
) -> Result<(), DecodeError>""",
                   expected + "\n" + admission + "\nOk(())")
    )


def shard_thresholds(archive):
    with locked_archive("commonware-utils", UTILS_RELEASE) as utils:
        with utils.extractfile("commonware-utils-2026.11.0/src/faults.rs") as file:
            faults = file.read().decode()
    # The caller has already checked Tempo's supported committee range. The
    # conversions and nonzero checks in these release bodies succeed in that range.
    n3f1 = section(faults, "impl Faults for N3f1 {", "/// Fault model requiring")

    def bounded_arithmetic(code):
        guard = 'assert!(n > 0, "n must not be zero");'
        assert code.count(guard) == 1, "Missing released nonzero guard"
        return code.split(guard, 1)[1].strip()

    maximum = bounded_arithmetic(body(n3f1, "max_faults"))
    quorum = bounded_arithmetic(body(faults, "quorum"))
    quorum = replace(quorum, "Self::max_faults(n)", "max_faults(n)")
    config = body(source(archive, "marshal/coding/types.rs"), "coding_config_for_participants")
    # Keep the exact minimum expression inside the release's NonZeroU16 constructor.
    minimum = re.search(r"^let minimum_shards = NZU16!\(([^\n]+)\);$", config, re.M)
    assert minimum, "Missing released minimum-shards expression"
    assert "let max_faults = N3f1::max_faults(n_participants);" in config
    return (
        function("pub(crate) fn max_faults(n: usize) -> usize", maximum)
        + "\n"
        + function("pub(crate) fn quorum(n: usize) -> usize", quorum)
        + "\n"
        + function("pub(crate) fn minimum_shards(max_faults: usize) -> usize",
                   minimum.group(1))
    )


def shards(archive):
    engine = source(archive, "marshal/coding/shards/engine.rs")
    network = body(engine, "on_network_shard")
    assigned = section(network, "let is_assigned_shard", "\nlet is_gossip_shard")
    assigned = replace(assigned, "assigned_index == Some(indexed.index)",
                       "matches!(assigned_index, Some(assigned) if assigned == index)")
    # The typed result stands for the actual C::check invocation, retaining
    # its early return and the subsequent verified-state update.
    verify = body(engine, "verify_assigned_shard")
    call = section(verify, "let Ok(checked) = C::check(", "\n\nlet common")
    check = section(call, "C::check(", " else")
    call = replace(call, check, "checked")
    call = replace(call, "Ok(checked)", "Ok(())")
    call = replace(call, '    commonware_p2p::block!(blocker, sender, "invalid assigned shard received");\n', "")
    marked = section(verify, "common.assigned_shard_verified = true;", "\ncommon.pending_relay")
    ready = replace(body(engine, "is_assigned_shard_ready"), "self.proposed", "proposed")
    ready = replace(ready, "|| self\n        .reconstruction()\n        .is_some_and(ReconstructionState::is_assigned_shard_verified)", "|| matches!(assigned_shard_verified, Some(true))")
    ready = ready.replace("\n    || ", " || ")
    mark = replace(body(engine, "mark_proposed"), "self.proposed", "*proposed")
    disperse = section(body(engine, "disperse_shards"), "if let Some(record) = self.records.get_mut(&commitment)", "\n\n// Local proposals")
    disperse = replace(disperse, "Some(record) = self.records.get_mut(&commitment)", "Some(ref mut record) = record")
    disperse = replace(disperse, "record.mark_proposed();", "mark_proposed(record);")
    marshaled = source(archive, "marshal/coding/marshaled.rs")
    verify = body(marshaled, "verify")
    fresh = verify[verify.index("match scheme.me().and_then(|m| m.signer())"):]
    callback = section(fresh, "|()| ", ").await").removeprefix("|()| ")
    assert "self.shards.subscribe_assigned_shard_verified(payload)" in fresh
    fresh = replace(fresh, "scheme.me().and_then(|m| m.signer())", "local_signer")
    some = section(fresh, "{\n        // Subscribe", "\n    None")
    fresh = replace(fresh, some, "forward_shard_verification(result),")
    none = section(fresh, "        let (tx, rx)", "\n    }")
    verdict = section(none, "tx.send_lossy(", ");").removeprefix("tx.send_lossy(")
    fresh = replace(fresh, none, f"        Some({verdict})")
    # gates::forward's select races the subscriber with the consensus receiver
    # closing. We project the branch in which that receiver remains open.
    gates = source(archive, "marshal/application/gates.rs")
    forward = body(gates, "forward")
    forward = section(forward, "if let Ok(value)", "\n    output.send_lossy")
    forward = replace(forward, "Ok(value)", "Ok(())")
    forward = replace(forward, "map(value)", callback)
    forward += "\n    Some(value)\n} else {\n    None\n}"
    return (
        shard_thresholds(archive)
        + "\n"
        + function("pub(crate) fn is_assigned_shard(assigned_index: Option<usize>, index: usize) -> bool", assigned + "\nis_assigned_shard")
        + "\n"
        + function("pub(crate) fn verify_assigned_shard(checked: Result<(), ()>) -> bool",
                   call.strip() + "\nlet mut common = CommonState {\n    assigned_shard_verified: false,\n};\n"
                   + marked + "\ncommon.assigned_shard_verified")
        + "\n"
        + function("pub(crate) fn is_assigned_shard_ready(proposed: bool, assigned_shard_verified: Option<bool>) -> bool", ready)
        + "\n"
        + function("fn mark_proposed(proposed: &mut bool)", mark)
        + "\n"
        + function("pub(crate) fn mark_dispersed(mut record: Option<bool>) -> Option<bool>",
                   disperse + "\nrecord")
        + "\n"
        + function("fn forward_shard_verification(result: Result<(), ()>) -> Option<bool>", forward)
        + "\n"
        + function("""pub(crate) fn fresh_verification(
    local_signer: Option<()>,
    result: Result<(), ()>,
) -> Option<bool>""", fresh)
    )


TARGETS = {
    "tempo-parent-binding": ("coded", proposal),
    "tempo-verification-recovery": ("block", recovery),
    "tempo-verification-notarization": ("coded/notarization", shards),
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=TARGETS)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    path, project = TARGETS[args.target]
    output = CONSENSUS / path / "formal/environment/commonware/decisions.rs"
    with locked_archive() as archive:
        code = "// @generated by verification/commonware-marshal/project.py\n\nuse super::*;\n\n" + project(archive)
    if args.check:
        for dependency in [__file__, output, ROOT / "Cargo.lock"]:
            print(f"cargo:rerun-if-changed={dependency}")
        if output.read_text() != code:
            raise SystemExit(f"Source projection differs: {output}. Run {__file__} {args.target}.")
    else:
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(code)


if __name__ == "__main__":
    main()

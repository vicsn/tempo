//! Drive the same claim entry points on arbitrary owned inputs.

use super::claims::{self, inputs};
use super::environment::model;

#[derive(arbitrary::Arbitrary)]
pub enum Claim {
    DecodedParentDigestMatches(inputs::DecodedParentDigestMatches),
    AcceptedParentIsSelected(inputs::AcceptedParentIsSelected),
    QuorumsIncludeHonestVotes(inputs::QuorumsIncludeHonestVotes),
    FreshFinalityBindsParent(inputs::FreshFinalityBindsParent),
    ReproposalRouting(inputs::ReproposalRouting),
}

impl Claim {
    /// Assert the selected claim against the verification environment.
    pub fn check(&self) {
        assert!(match self {
            Self::DecodedParentDigestMatches(input) => claims::decoded_parent_digest_matches(input),
            Self::AcceptedParentIsSelected(input) => claims::accepted_parent_is_selected(input),
            Self::QuorumsIncludeHonestVotes(input) => claims::quorums_include_honest_votes(input),
            Self::FreshFinalityBindsParent(input) =>
                claims::fresh_finality_binds_parent(&Environment, input),
            Self::ReproposalRouting(input) => claims::reproposal_routing(input),
        });
    }
}

struct Environment;

impl model::ContextHash for Environment {
    fn hash(&self, context: &model::Context) -> u64 {
        context.slot ^ context.parent.0.rotate_left(7) ^ context.parent.1.block.rotate_left(19)
    }
}

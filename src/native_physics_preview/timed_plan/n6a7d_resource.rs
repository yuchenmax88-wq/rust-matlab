use super::*;
// Append as a child test of timed_plan.rs. This independently calculates the exact
// named callback/query maximum from actual N6a7d types. No measured stack claims.
#[test]
fn n6a7d_r_exact_general_callback_query_roles() {
    let envelope = size_of::<GeneralPreview>();
    let refs = size_of::<&mut GeneralPreview>() + size_of::<&[u8]>() + size_of::<&AtomicBool>();
    let scratch = [
        size_of::<Group<GeneralPoint>>(),
        size_of::<Samples<GeneralPoint>>(),
        3 * size_of::<GeneralPoint>(),
        size_of::<DecodedPoint>(),
        size_of::<GeneralProof>(),
        size_of::<Point>(),
        size_of::<Before>(),
        size_of::<GeneralBefore>(),
        size_of::<Option<GeneralBefore>>(),
        size_of::<Option<GeneralProof>>(),
        size_of::<[GeneralPoint; 4]>(),
        3 * size_of::<[u32; 2]>(),
        4 * size_of::<usize>(),
        4 * size_of::<u64>(),
    ]
    .iter()
    .sum::<usize>();
    let query = size_of::<&GeneralPreview>()
        + [
            size_of::<Option<GeneralPoint>>(),
            size_of::<Option<GeneralFailure>>(),
            size_of::<GeneralProgress>()
                + size_of::<GeneralDecoderProgress>()
                + size_of::<StreamProgress>(),
            size_of::<Option<(u64, &GeneralProof)>>(),
            size_of::<Option<(Option<u64>, &GeneralPrefix)>>(),
            size_of::<Option<(Option<u64>, &GeneralActive)>>(),
            size_of::<Option<&GeneralDetail>>(),
            size_of::<Option<&GeneralPolicy>>(),
        ]
        .into_iter()
        .max()
        .unwrap();
    let decoder = size_of::<GeneralDecoder>();
    let stream = GENERAL_DECODER_ROLES[1] - decoder;
    let delivery = GENERAL_DECODER_ROLES[2] - decoder;
    assert_eq!(GENERAL_CALLBACK, scratch);
    assert_eq!(GENERAL_QUERY, query);
    let roles = [
        envelope + size_of::<Options>() + decoder + size_of::<Error>(),
        envelope + stream + refs + size_of::<DecoderError>() + size_of::<GeneralDecoderProgress>(),
        envelope
            + delivery
            + refs
            + size_of::<Vec<GeneralPoint>>()
            + size_of::<Header>()
            + 3 * size_of::<usize>()
            + size_of::<u64>(),
        (envelope + delivery + refs + scratch).max(envelope + query),
    ];
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_METADATA_ROLES_V1,
        roles
    );
    assert_eq!(
        NATIVE_PHYSICS_GENERAL_TIMED_PLAN_PREVIEW_METADATA_BYTES_V1,
        *roles.iter().max().unwrap() as u64
    );
}

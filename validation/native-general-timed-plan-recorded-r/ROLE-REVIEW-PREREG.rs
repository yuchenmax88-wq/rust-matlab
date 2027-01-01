// Append to private general/n6a7c_resource.rs after product uses reviewed phase terms.
// Independent role identity by sums of actual concrete types rather than product constants.
#[test]
fn n6a7c_r_exact_general_role_phases() {
    // Common parser envelope is separately asserted exactly for legacy in public R.
    let shared_owner_scope = [
        3 * size_of::<Option<State>>(), // scope arguments
        2 * size_of::<Option<GeneralProof>>(), // prior proof passed to nested scope, matched prior
        size_of::<[Option<State>; 3]>(), // live_owner scans three states
        size_of::<[Option<State>; 2]>(), // direction_scope predictor scan
        size_of::<[Option<Owner>; 8]>(), // direction_ids
        size_of::<[Owner; 5]>(), // history owner_scope prior identities
        2 * size_of::<[Owner; 3]>(), // canonical ids, source ids
        size_of::<[Option<Owner>; 3]>(), // canonical uniqueness
        size_of::<[Option<Owner>; 7]>(), // static owner scan
    ].iter().sum::<usize>();
    let ratio_compare = 2 * size_of::<u128>() + 2 * size_of::<i64>() + 2 * size_of::<u32>();
    let receipt_parse = [
        size_of::<DirectionFields>(), // parsed direction result
        2 * size_of::<FactorFields>(), // terminal/direction F
        size_of::<SolveFields>(),
        size_of::<OriginalAuditFields>(),
        2 * size_of::<Canonical>(),
        size_of::<Gauge>(),
        size_of::<AuditFields>(),
        2 * size_of::<Ratio>(), // lower/upper and tolerance compare
        ratio_compare,
    ].iter().sum::<usize>();
    let need_cap = size_of::<(Option<u128>,Option<u128>)>();
    let lu_error = [
        size_of::<LuStage>() + size_of::<Site>(),
        size_of::<LuCode>() + need_cap,
        size_of::<Option<[u64;2]>>(),
        size_of::<AuditFields>() + 2 * size_of::<Ratio>() + ratio_compare,
    ].iter().sum::<usize>();
    let original_error = [
        size_of::<&[u8]>(),
        9 * size_of::<Option<u64>>(), // 4 site, 4 bounds, actual capacity
        size_of::<Option<u128>>(), // requested bytes
        size_of::<Option<CorrectionRole>>(),
        size_of::<Option<Phase>>(),
        size_of::<Option<Unit>>(),
        4 * size_of::<f64>(),
    ].iter().sum::<usize>();
    let diagnostic = [lu_error,original_error, size_of::<Site>()+need_cap+7*size_of::<&[u8]>()].into_iter().max().unwrap();
    let phases = [
        // header/allow-kind preflight/explicit progress role
        size_of::<Policy>() + 2*size_of::<FactorPolicy>() + size_of::<GeneralProgress>() + size_of::<Pending>(),
        // success proof frame: Active copied, previous and newly committed proof,
        // policy, actual direction aggregate and scope.
        size_of::<Active<General>>() + 2*size_of::<GeneralProof>()
            + size_of::<Policy>() + size_of::<Directions>() + receipt_parse + shared_owner_scope,
        // failure prefix: pending copy and result, optional nested receipt presence,
        // actual direction aggregate and owner-scope validation.
        2*size_of::<Pending>() + size_of::<Prefix>() + size_of::<Policy>()
            + size_of::<Option<Directions>>() + size_of::<Option<Gauge>>()
            + size_of::<Option<Canonical>>() + size_of::<Option<FactorFields>>()
            + receipt_parse + shared_owner_scope,
        // active failure: pending copy/result + parsed optional K and actual error phase
        2*size_of::<Pending>() + size_of::<Prefix>() + size_of::<ActiveSummary>() + size_of::<Policy>()
            + size_of::<Option<DirectionFields>>() + size_of::<Option<(DetailCause,u128)>>()
            + size_of::<Option<DetailCause>>() + receipt_parse + shared_owner_scope + diagnostic,
        // base failure: shared fields, actual projected failure, pending right selection
        2*size_of::<GeneralFailure>() + size_of::<FailureFields<General>>() + size_of::<Pending>()
            + size_of::<ActiveSummary>() + size_of::<RosterSelection>()
            + size_of::<Option<(GeneralCause, GeneralStage)>>() + size_of::<GeneralProgress>(),
        // before_end/point proof result and last proof move
        size_of::<Option<GeneralProof>>() + size_of::<GeneralProof>()
            + size_of::<GeneralProgress>(),
    ];
    let data = PARSE_DATA + phases.into_iter().max().unwrap();
    assert_eq!(GENERAL_PARSE_DATA,data);
    let frame = 2*size_of::<GeneralFrame>() + size_of::<Option<GeneralEvent>>()
        + size_of::<Parser>() + size_of::<&mut GeneralFrame>() + size_of::<&[u8]>()
        + size_of::<Error>() + 2*size_of::<u64>();
    let stream = size_of::<GeneralStream>() + size_of::<GeneralFrame>() + size_of::<Option<GeneralEvent>>()
        + size_of::<Parser>() + size_of::<&mut GeneralStream>() + size_of::<&mut GeneralFrame>()
        + 2*size_of::<&[u8]>() + size_of::<&mut dyn GeneralConsumer>()
        + size_of::<&AtomicBool>() + size_of::<GeneralStreamProgress>()
        + size_of::<Error>() + 4*size_of::<u64>();
    let delivery = size_of::<GeneralStream>() + size_of::<GeneralEvent>() + size_of::<&mut GeneralStream>()
        + size_of::<&mut dyn GeneralConsumer>() + size_of::<&AtomicBool>() + size_of::<&[u8]>()
        + size_of::<Result<(),ConsumerStop>>() + size_of::<Error>() + 2*size_of::<u64>();
    assert_eq!(NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_METADATA_ROLES_V1,[frame+data,stream+data,delivery]);
    assert_eq!(NATIVE_PHYSICS_GENERAL_TIMED_PLAN_RECORDED_METADATA_BYTES_V1,(frame+data).max(stream+data).max(delivery) as u64);
}

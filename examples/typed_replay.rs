use ruat::runtime_experimental::host::*;
use std::sync::atomic::AtomicBool;
const PRODUCER: &str = "S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n";
const CONSUMER: &str = "Alias=B;\nif lt(P,0)\nC=cow_set_f64(B,1,1,-0);\nelse\nC=cow_set_f64(B,2,1,7);\nend\nD=gemm_f64(C,P);\n";
fn case(t: Vec<[u64; 3]>, x: Vec<f64>, p: f64) -> Result<PairCase, HostError> {
    Ok(PairCase {
        producer: vec![
            ("T".into(), Handle::coo([3, 3], t)?),
            ("X".into(), Handle::dense([3, 1], x)?),
        ],
        consumer: vec![("P".into(), Handle::dense([1, 1], vec![p])?)],
    })
}
fn run() -> Result<String, HostError> {
    let p = HostPlan::compile(
        PlanKind::Sparse,
        PRODUCER,
        &[
            InputSpec::coo("T", [3, 3], 5),
            InputSpec::dense("X", [3, 1], 24, false),
        ],
    )?;
    let c = HostPlan::compile(
        PlanKind::Branch,
        CONSUMER,
        &[
            InputSpec::dense("B", [3, 1], 24, false),
            InputSpec::dense("P", [1, 1], 8, false),
        ],
    )?;
    let a = case(
        vec![
            [1, 1, 2f64.to_bits()],
            [1, 2, (-1f64).to_bits()],
            [2, 3, 4f64.to_bits()],
            [3, 1, 1f64.to_bits()],
            [3, 1, (-1f64).to_bits()],
        ],
        vec![3., 5., 7.],
        -2.,
    )?;
    let b = case(
        vec![
            [1, 3, 3f64.to_bits()],
            [2, 1, (-2f64).to_bits()],
            [3, 2, 5f64.to_bits()],
            [3, 2, (-1f64).to_bits()],
            [1, 1, 1f64.to_bits()],
        ],
        vec![2., -1., 4.],
        3.,
    )?;
    let request = EvidenceRequest {
        names: EvidenceNames {
            sparse: "S".into(),
            scalar: "P".into(),
            alias: "Alias".into(),
            cow: "C".into(),
            gemm: "D".into(),
        },
        limits: JobLimits::default(),
    };
    run_pair_evidence(
        &p,
        &c,
        &Edge {
            from: "Y".into(),
            to: "B".into(),
        },
        &[a, b],
        &[],
        &request,
        &AtomicBool::new(false),
    )
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(record) => {
            println!("{record}");
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            println!("{}", e.json());
            std::process::ExitCode::from(2)
        }
    }
}

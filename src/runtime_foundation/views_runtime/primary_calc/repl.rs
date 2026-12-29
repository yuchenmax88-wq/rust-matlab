//! Stateful primary typed calculation. Shallow immutable binding staging
//! only; the same primary compiler, verified execution and response writer.
// Keep the shared bounded diagnostic inline, including on allocation refusal.
#![allow(clippy::result_large_err)]
use super::*;

const RESPONSE_MAX: usize = 2 * 1024 * 1024;
const SOURCE_MAX: usize = 128 * 1024;

/// One recoverable session response, an ignored blank or explicit exit.
#[derive(Debug, PartialEq, Eq)]
pub enum TypedReplReply {
    Ignore,
    Quit,
    Record(String),
}
/// Durable in-memory typed Session values and explicit bounded policy.
/// The old Workspace/parser are not entered by this API.
pub struct TypedReplSession {
    session: Session,
    limits: ViewLimits,
    response_bytes: usize,
}
fn zero_receipt() -> ViewReceipt {
    let estimate = Estimate {
        work: 0,
        payload: 0,
    };
    ViewReceipt {
        legacy: Receipt {
            estimate,
            kernels: 0,
            constructors: 0,
            csr_adapter_builds: 0,
            products: 0,
        },
        estimate: ViewEstimate {
            legacy: estimate,
            retained_dense_bound: 0,
            adapter_peak: 0,
            work: 0,
            payload: 0,
        },
        storage: StorageReceipt::default(),
        sparse: None,
    }
}
impl TypedReplSession {
    pub fn new(resident_bytes: u64, response_bytes: usize) -> O<Self> {
        if resident_bytes > ViewLimits::default().resident
            || !(512..=RESPONSE_MAX).contains(&response_bytes)
        {
            return Err(error("R_CLI_USAGE", "cli", 0));
        }
        Ok(Self {
            session: Session::default(),
            limits: ViewLimits {
                resident: resident_bytes,
                ..Default::default()
            },
            response_bytes,
        })
    }
    fn response(
        &self,
        session: &Session,
        name: Option<&str>,
        receipt: ViewReceipt,
        digest: [u8; 32],
        cancel: &AtomicBool,
    ) -> O<String> {
        serialize(
            session,
            name,
            receipt,
            digest,
            "dense-repl-v1",
            self.limits,
            self.response_bytes,
            usize::MAX,
            cancel,
        )
    }
    /// Execute one request using the current bindings. A failed compiler,
    /// numeric operation, cancellation or response quote leaves all previous
    /// values/aliases untouched. Interactive line framing is a CLI concern.
    pub fn submit(&mut self, source: &str, cancel: &AtomicBool) -> O<TypedReplReply> {
        ensure_running(cancel, 0)?;
        if source.len() > SOURCE_MAX || !source.is_ascii() {
            return Err(error("R_SOURCE", "compile", 0));
        }
        let cmd = source.trim_ascii();
        if cmd.is_empty() {
            return Ok(TypedReplReply::Ignore);
        }
        if cmd.starts_with(':') {
            let digest = crate::content_digest::sha256_direct(source.as_bytes());
            let mut words = cmd.split_ascii_whitespace();
            let record = match (words.next(), words.next(), words.next()) {
                (Some(":quit"), None, None) => return Ok(TypedReplReply::Quit),
                (Some(":vars"), None, None) => {
                    self.response(&self.session, None, zero_receipt(), digest, cancel)?
                }
                (Some(":get"), Some(name), None) if crate::identifier(name) => {
                    self.response(&self.session, Some(name), zero_receipt(), digest, cancel)?
                }
                (Some(":clear"), None, None) => {
                    let empty = Session::default();
                    let record = self.response(&empty, None, zero_receipt(), digest, cancel)?;
                    ensure_running(cancel, 0)?;
                    self.session = empty;
                    record
                }
                _ => return Err(error("R_REPL_COMMAND", "repl", 0)),
            };
            return Ok(TypedReplReply::Record(record));
        }
        let p = compile_primary_dense(source, &self.session, self.limits)?;
        let (last, _) = p
            .linear
            .binds
            .last()
            .ok_or_else(|| error("R_EMPTY_SOURCE", "compile", 0))?;
        // The map clones only small names and Arc<Value> handles. No old
        // numeric values are copied or re-evaluated. Even late serialization
        // failure cannot publish the candidate binding map.
        let mut staged = Session {
            bindings: self.session.bindings.clone(),
        };
        let receipt = execute_views(&p, &mut staged, self.limits, cancel)
            .map_err(|f| failure(f, "execute"))?;
        #[cfg(test)]
        CANCEL_AFTER_EXECUTE.with(|cut| {
            if cut.replace(false) {
                cancel.store(true, Ordering::Release);
            }
        });
        let record = self.response(&staged, Some(last), receipt, p.linear.source_digest, cancel)?;
        ensure_running(cancel, receipt.legacy.kernels)?;
        self.session = staged;
        Ok(TypedReplReply::Record(record))
    }
}

#[cfg(test)]
thread_local! {
    static CANCEL_AFTER_EXECUTE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}
#[cfg(test)]
mod tests {
    use super::*;
    fn submit(session: &mut TypedReplSession, source: &str) -> String {
        match session.submit(source, &AtomicBool::new(false)).unwrap() {
            TypedReplReply::Record(s) => s,
            _ => panic!("expected typed record"),
        }
    }
    #[test]
    fn retained_physical_alias_and_cow_owner_release() {
        let mut tight = TypedReplSession::new(8, 2 * 1024 * 1024).unwrap();
        submit(&mut tight, "A=1;");
        submit(&mut tight, "B=A;F=A(:);");
        assert!(Arc::ptr_eq(
            &tight.session.bindings["A"],
            &tight.session.bindings["B"]
        ));
        assert!(tight.session.bindings["A"].shares_dense_backing(&tight.session.bindings["F"]));
        let map = tight.session.bindings.clone();
        let e = tight
            .submit("A=cow_set_f64(A,1,1,3);", &AtomicBool::new(false))
            .unwrap_err();
        assert_eq!(e.code, "R3_RESIDENT_LIMIT");
        assert!(
            map.iter()
                .all(|(n, v)| Arc::ptr_eq(v, &tight.session.bindings[n]))
        );
        let mut session = TypedReplSession::new(16, 2 * 1024 * 1024).unwrap();
        submit(&mut session, "A=1;B=A;");
        let old = Arc::downgrade(&session.session.bindings["B"]);
        submit(&mut session, "A=cow_set_f64(A,1,1,3);");
        assert!(Arc::ptr_eq(
            &old.upgrade().unwrap(),
            &session.session.bindings["B"]
        ));
        assert!(
            !session.session.bindings["A"].shares_dense_backing(&session.session.bindings["B"])
        );
        let detached = Arc::downgrade(&session.session.bindings["A"]);
        submit(&mut session, "A=B;");
        assert!(detached.upgrade().is_none());
        assert!(Arc::ptr_eq(
            &session.session.bindings["A"],
            &session.session.bindings["B"]
        ));
        submit(&mut session, ":clear");
        assert!(old.upgrade().is_none());
        assert!(session.session.bindings.is_empty());
    }
    #[test]
    fn actual_late_response_failure_and_cancel_rollback() {
        let mut session = TypedReplSession::new(1024, 700).unwrap();
        submit(&mut session, "A=1;");
        let original = session.session.bindings["A"].clone();
        let e = session
            .submit("A=[1 2;3 4];", &AtomicBool::new(false))
            .unwrap_err();
        assert_eq!(
            (e.code, e.stage, e.kernels_started),
            ("R5_RESPONSE_RESOURCE", "serialize", 1)
        );
        assert!(Arc::ptr_eq(&original, &session.session.bindings["A"]));
        let e = session
            .submit("A=2;Missing=not_a_name;", &AtomicBool::new(false))
            .unwrap_err();
        assert_eq!(e.code, "R_UNKNOWN_NAME");
        assert!(Arc::ptr_eq(&original, &session.session.bindings["A"]));
        let e = session
            .submit("A=2;Q=gemm_f64(1e308,1e308);", &AtomicBool::new(false))
            .unwrap_err();
        assert_eq!(
            (e.code, e.stage, e.kernels_started),
            ("R4_GEMM_NONFINITE_OUTPUT", "execute", 4)
        );
        assert!(Arc::ptr_eq(&original, &session.session.bindings["A"]));
        assert!(!session.session.bindings.contains_key("Q"));
        let cancel = AtomicBool::new(false);
        CANCEL_AFTER_EXECUTE.with(|cut| cut.set(true));
        let e = session
            .submit("A=cow_set_f64(A,1,1,9);", &cancel)
            .unwrap_err();
        assert_eq!((e.code, e.kernels_started), ("R_CANCELLED", 1));
        assert!(cancel.load(Ordering::Acquire));
        assert!(Arc::ptr_eq(&original, &session.session.bindings["A"]));
        assert_eq!(
            session.session.bindings["A"]
                .dense_f64_at(&[0, 0])
                .unwrap()
                .to_bits(),
            1.0f64.to_bits()
        );
    }
}

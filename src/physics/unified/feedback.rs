//! Narrow sampled bridge to the same terminal stamps, Newton residual,
//! consistent initial state and event storage-continuity solve as native v2.
use super::*;
use crate::graph::SampledController;
use crate::portable_float::PortableFloat;
mod capture;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FeedbackProfile {
    RcVoltage,
    RlCurrent,
    RlcVoltage,
    LinearVoltage,
    LinearCurrent,
}
impl FeedbackProfile {
    fn multi(self) -> bool {
        matches!(self, Self::LinearVoltage | Self::LinearCurrent)
    }

    pub(crate) fn unit(self) -> &'static str {
        match self {
            Self::RcVoltage | Self::RlcVoltage | Self::LinearVoltage => "V",
            Self::RlCurrent | Self::LinearCurrent => "A",
        }
    }
    pub(crate) fn gain_unit(self) -> &'static str {
        match self {
            Self::RcVoltage | Self::RlcVoltage | Self::LinearVoltage => "1",
            Self::RlCurrent | Self::LinearCurrent => "V/A",
        }
    }
    fn accepts(self, d: Device) -> bool {
        matches!(
            (self, d),
            (
                Self::RcVoltage | Self::RlcVoltage | Self::LinearVoltage,
                Device::Capacitor { .. }
            ) | (
                Self::RlCurrent | Self::LinearCurrent,
                Device::Inductor { .. }
            )
        )
    }
    fn columns(self) -> &'static str {
        match self {
            Self::LinearVoltage | Self::LinearCurrent => "",
            Self::RlcVoltage => {
                "time_s,tick,capacitor_V,inductor_A,command_V,applied_V,before_update_capacitor_V,before_update_inductor_A,before_update_drive_V,capacitor_stored_J,inductor_stored_J,left_source_W,left_resistors_W,left_capacitor_W,left_inductor_W,right_source_W,right_resistors_W,right_capacitor_W,right_inductor_W\n"
            }
            Self::RcVoltage => {
                "time_s,tick,capacitor_V,command_V,applied_V,capacitor_A,before_update_V,before_update_drive_V\n"
            }
            Self::RlCurrent => {
                "time_s,tick,inductor_A,command_V,applied_V,inductor_V,before_update_A,before_update_drive_V,before_update_inductor_V,inductor_stored_J\n"
            }
        }
    }
}

/// Typed projection of the native accepted branch ledger, shared by graph
/// capture and sampled feedback. Eligibility is a separate profile admission.
#[derive(Clone, Copy)]
pub(crate) enum BranchRead {
    Voltage,
    Current,
    AbsorbedPower,
}
impl BranchRead {
    fn unit(self) -> &'static str {
        match self {
            Self::Voltage => "V",
            Self::Current => "A",
            Self::AbsorbedPower => "W",
        }
    }
    fn value(self, reading: Reading) -> f64 {
        match self {
            Self::Voltage => reading.v,
            Self::Current => reading.i,
            Self::AbsorbedPower => reading.p,
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) enum FeedbackSensor {
    Storage(FeedbackProfile),
    Branch(BranchRead),
}
impl FeedbackSensor {
    pub(crate) fn unit(self) -> &'static str {
        match self {
            Self::Storage(p) => p.unit(),
            Self::Branch(r) => r.unit(),
        }
    }
    fn accepts(self, device: Device, admission: BranchAdmission) -> bool {
        match self {
            Self::Storage(p) => p.accepts(device),
            Self::Branch(r) => admission.accepts(r, device),
        }
    }
}
#[derive(Clone, Copy)]
enum BranchAdmission {
    Deny,
    ResistorCurrent,
}
impl BranchAdmission {
    fn allows(self) -> bool {
        !matches!(self, Self::Deny)
    }
    fn accepts(self, read: BranchRead, device: Device) -> bool {
        matches!(
            (self, read, device),
            (
                Self::ResistorCurrent,
                BranchRead::Current,
                Device::Resistor(_)
            )
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FeedbackMode {
    Single,
    Bank,
    Shockley,
    Scheduled,
    MultiRate,
    HybridMultirate,
    HybridBranchReadings,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum ClockPolicy {
    Fixed,
    Merged,
    MultiRate,
}
#[derive(Clone, Copy)]
enum Admission {
    Deny,
    Optional,
    Required,
}
impl Admission {
    fn allows(self) -> bool {
        !matches!(self, Self::Deny)
    }
    fn count_ok(self, n: usize) -> bool {
        match self {
            Self::Deny => n == 0,
            Self::Optional => n <= 8,
            Self::Required => (1..=8).contains(&n),
        }
    }
}
struct FeedbackCapabilities {
    clock: ClockPolicy,
    bank: bool,
    switches: Admission,
    diodes: Admission,
    branch_sensors: BranchAdmission,
}
impl FeedbackMode {
    fn capabilities(self) -> FeedbackCapabilities {
        use Admission::{Deny, Optional, Required};
        use ClockPolicy::{Fixed, Merged};
        let (clock, bank, switches, diodes) = match self {
            Self::Single => (Fixed, false, Deny, Deny),
            Self::Bank => (Fixed, true, Deny, Deny),
            Self::Shockley => (Fixed, true, Deny, Required),
            Self::Scheduled => (Merged, true, Required, Deny),
            Self::MultiRate => (ClockPolicy::MultiRate, true, Optional, Deny),
            Self::HybridMultirate | Self::HybridBranchReadings => {
                (ClockPolicy::MultiRate, true, Required, Required)
            }
        };
        FeedbackCapabilities {
            clock,
            bank,
            switches,
            diodes,
            branch_sensors: if self == Self::HybridBranchReadings {
                BranchAdmission::ResistorCurrent
            } else {
                BranchAdmission::Deny
            },
        }
    }
}
enum Calendar {
    Fixed {
        steps: usize,
        stride: usize,
        dt: f64,
    },
    Merged(Vec<(f64, bool, bool)>),
}
impl Calendar {
    fn len(&self) -> usize {
        match self {
            Self::Fixed { steps, .. } => steps + 1,
            Self::Merged(knots) => knots.len(),
        }
    }
    fn at(&self, k: usize) -> (f64, bool, bool) {
        match self {
            Self::Fixed { dt, stride, .. } => (k as f64 * dt, k.is_multiple_of(*stride), false),
            Self::Merged(knots) => knots[k],
        }
    }
}
pub(crate) struct FeedbackPlant<'a> {
    c: Circuit<'a>,
    quantity: FeedbackProfile,
    bank: bool,
    multirate: bool,
    diodes: Vec<usize>,
    switches: Vec<usize>,
    pins: Vec<(usize, FeedbackSensor)>,
    sources: Vec<usize>,
    companion: Option<usize>,
    stores: Vec<usize>,
    sense: usize,
    drive: usize,
    end: f64,
    calendar: Calendar,
}
impl<'a> FeedbackPlant<'a> {
    pub(crate) fn new(
        model: &'a Physics,
        sense: [&str; 3],
        drive: [&str; 3],
        period: f64,
        quantity: FeedbackProfile,
    ) -> Result<Self> {
        Self::new_ports(
            model,
            &[(sense, FeedbackSensor::Storage(quantity))],
            &[drive],
            period,
            FeedbackMode::Single,
        )
    }
    pub(crate) fn new_ports(
        model: &'a Physics,
        inputs: &[([&str; 3], FeedbackSensor)],
        outputs: &[[&str; 3]],
        period: f64,
        mode: FeedbackMode,
    ) -> Result<Self> {
        let policy = mode.capabilities();
        let hybrid = matches!(
            mode,
            FeedbackMode::HybridMultirate | FeedbackMode::HybridBranchReadings
        );
        let multirate = policy.clock == ClockPolicy::MultiRate;
        let scheduled = policy.switches.allows();
        let nonlinear = policy.diodes.allows();
        let bank = policy.bank;
        let merged = policy.clock != ClockPolicy::Fixed;
        if inputs.is_empty() || outputs.is_empty() {
            return Err("C14_PORT empty port bank".into());
        }
        let (sense, quantity) = if policy.branch_sensors.allows() {
            if !inputs
                .iter()
                .any(|(_, r)| matches!(r, FeedbackSensor::Branch(_)))
                || inputs
                    .iter()
                    .any(|(_, r)| matches!(r, FeedbackSensor::Storage(p) if !p.multi()))
            {
                return Err("C80_BRANCH_SCOPE requires a native branch measurement and storage sensor in the bank".into());
            }
            inputs.iter().find_map(|&(names, r)| match r {
                FeedbackSensor::Storage(p) => Some((names,p)),
                FeedbackSensor::Branch(_) => None,
            }).ok_or("C80_BRANCH_SCOPE requires a native branch measurement and storage sensor in the bank")?
        } else {
            if inputs
                .iter()
                .any(|(_, r)| matches!(r, FeedbackSensor::Branch(_)))
            {
                return Err("C14_PORT unsupported sensor quantity".into());
            }
            let (names, FeedbackSensor::Storage(p)) = inputs[0] else {
                return Err("C14_PORT unsupported sensor quantity".into());
            };
            (names, p)
        };
        let drive = outputs[0];
        let c = Circuit::new(model)?;
        let mut switches = Vec::new();
        if scheduled {
            switches = c
                .slots
                .iter()
                .enumerate()
                .filter_map(|(i, s)| matches!(s.device, Device::ScheduledSwitch(_)).then_some(i))
                .collect();
            if !policy.switches.count_ok(switches.len()) {
                return Err(if hybrid {
                    "C79_HYBRID_SCOPE requires 1..8 native prescheduled switches"
                } else if multirate {
                    "C17_SCOPE at most eight prescheduled switches"
                } else {
                    "C16_SCOPE requires 1..8 native prescheduled switches"
                }
                .into());
            }
            switches.sort_by_key(|&idx| c.slots[idx].label);
        }
        let mut diodes = Vec::new();
        if nonlinear {
            diodes = c
                .slots
                .iter()
                .enumerate()
                .filter_map(|(i, s)| matches!(s.device, Device::Diode(_)).then_some(i))
                .collect();
            if !policy.diodes.count_ok(diodes.len()) {
                return Err(if hybrid {
                    "C79_HYBRID_SCOPE requires 1..8 native Shockley junctions"
                } else {
                    "C15_SCOPE requires 1..8 native Shockley junctions"
                }
                .into());
            }
            diodes.sort_by_key(|&idx| c.slots[idx].label);
        }
        let pair = quantity == FeedbackProfile::RlcVoltage;
        let is_coil = |d: Device| matches!(d, Device::Inductor { .. });
        let multi = quantity.multi();
        let count = c
            .slots
            .iter()
            .filter(|s| quantity.accepts(s.device))
            .count();
        let storage = |d: Device| matches!(d, Device::Inductor { .. } | Device::Capacitor { .. });
        if !model.unified
            || (pair && c.slots.iter().filter(|s| is_coil(s.device)).count() != 1)
            || if multi { count == 0 } else { count != 1 }
            || c.slots
                .iter()
                .filter(|s| matches!(s.device, Device::Voltage(_)))
                .count()
                != outputs.len()
            || !c
                .slots
                .iter()
                .any(|s| matches!(s.device, Device::Resistor(_)))
            || c.slots.iter().any(|s| {
                !(scheduled && matches!(s.device, Device::ScheduledSwitch(_)))
                    && !(nonlinear && matches!(s.device, Device::Diode(_)))
                    && !(multi && storage(s.device))
                    && !quantity.accepts(s.device)
                    && !(pair && is_coil(s.device))
                    && !matches!(s.device, Device::Resistor(_) | Device::Voltage(_))
            })
        {
            if hybrid {
                return Err("C79_HYBRID_SCOPE only R/C/L, sealed voltage drives, native Shockley and prescheduled ideal switches".into());
            }
            if scheduled {
                return Err(
                    "C16_SCOPE only R/C/L, sealed voltage drives and prescheduled ideal switches"
                        .into(),
                );
            }
            if nonlinear {
                return Err(
                    "C15_SCOPE admitted devices: R, C, L, registered voltage drives, Shockley"
                        .into(),
                );
            }
            if bank {
                return Err("C14_SCOPE expected linear passive C/L/resistors with exactly the registered independent voltage sources".into());
            }
            return Err(match quantity {
                FeedbackProfile::LinearVoltage|FeedbackProfile::LinearCurrent => "C13_SCOPE expected linear C/L/resistors, one DC voltage drive and a matching storage state",
                FeedbackProfile::RlcVoltage => "C9_SCOPE requires one capacitor, one inductor, one DC drive and a resistive network",
                FeedbackProfile::RcVoltage => {
                    "C7_SCOPE requires one capacitor, one DC drive and a resistive network"
                }
                FeedbackProfile::RlCurrent => {
                    "C8_SCOPE requires one inductor, one DC drive and a resistive network"
                }
            }
            .into());
        }
        let resolve = |names: [&str; 3]| {
            c.slots
                .iter()
                .position(|s| {
                    s.label == names[0] && [c.names[s.ports[0]], c.names[s.ports[1]]] == names[1..]
                })
                .ok_or("C7_PORT branch terminals differ from directed binding")
        };
        let (sense, drive) = (resolve(sense)?, resolve(drive)?);
        if !quantity.accepts(c.slots[sense].device)
            || !matches!(c.slots[drive].device, Device::Voltage(_))
        {
            return Err(match quantity {
                FeedbackProfile::RcVoltage
                | FeedbackProfile::RlcVoltage
                | FeedbackProfile::LinearVoltage => {
                    "C7_PORT required state-voltage sensor and independent voltage actuator"
                }
                FeedbackProfile::RlCurrent | FeedbackProfile::LinearCurrent => {
                    "C8_PORT required state-current sensor and independent voltage actuator"
                }
            }
            .into());
        }
        let pins = inputs
            .iter()
            .map(|(names, k)| {
                let i = resolve(*names)?;
                if !k.accepts(c.slots[i].device, policy.branch_sensors) {
                    return Err("C14_PORT sensor type differs from physical branch".into());
                }
                Ok((i, *k))
            })
            .collect::<Result<Vec<_>>>()?;
        let sources = outputs
            .iter()
            .map(|names| {
                let i = resolve(*names)?;
                if !matches!(c.slots[i].device, Device::Voltage(_)) {
                    return Err("C14_PORT non-voltage source".into());
                }
                Ok(i)
            })
            .collect::<Result<Vec<_>>>()?;
        // An ideal voltage-source cycle makes source currents underdetermined even
        // if one initial command happens to satisfy its voltage constraint.
        let mut component: Vec<usize> = (0..c.names.len()).collect();
        if bank {
            for &i in &sources {
                let [a, b, _] = c.slots[i].ports;
                let (old, new) = (component[a], component[b]);
                if old == new {
                    return Err("C14_CONSTRAINT dependent cycle of ideal voltage sources".into());
                }
                for g in &mut component {
                    if *g == old {
                        *g = new;
                    }
                }
            }
        }
        let [cp, cn, _] = c.slots[sense].ports;
        let [vp, vn, _] = c.slots[drive].ports;
        if matches!(
            quantity,
            FeedbackProfile::RcVoltage | FeedbackProfile::RlcVoltage
        ) && ((cp, cn) == (vp, vn) || (cp, cn) == (vn, vp))
        {
            return Err("C7_LOOP ideal voltage clamp directly across sensed storage".into());
        }
        let mut stores = Vec::new();
        if multi {
            for (idx, s) in c
                .slots
                .iter()
                .enumerate()
                .filter(|(_, s)| storage(s.device))
            {
                let [p, n, _] = s.ports;
                if matches!(s.device, Device::Capacitor { .. })
                    && (if bank {
                        component[p] == component[n]
                    } else {
                        (p, n) == (vp, vn) || (n, p) == (vp, vn)
                    })
                {
                    return Err("C13_CLAMP ideal source across a capacitor conflicts with fixed event storage".into());
                }
                stores.push(idx);
            }
            stores.sort_by_key(|&idx| c.slots[idx].label);
        }
        let (dt, end) = model.timing.ok_or("C7_CLOCK missing plant time")?;
        let lattice = |a: f64, b: f64, cap: f64| -> Result<usize> {
            let n = (a / b).nearest_away();
            if !(1. ..=cap).contains(&n) || n * b != a {
                return Err("C7_CLOCK bounded integral shared time lattice required".into());
            }
            Ok(n as usize)
        };
        let stride = lattice(period, dt, 8192.)?;
        let ticks = lattice(end, period, 2048.)?;
        let steps = lattice(end, dt, 8192.)?;
        if steps != stride * ticks
            || (0..=ticks).any(|k| k as f64 * period != (k * stride) as f64 * dt)
        {
            return Err("C7_CLOCK inconsistent time lattices".into());
        }
        let calendar = if merged {
            let mut calendar = (0..=steps)
                .map(|k| (k as f64 * dt, k % stride == 0, false))
                .collect::<Vec<_>>();
            // Do not infer tick status from the merged index. Only the original
            // grid owns graph ticks; exact-equal author times share one knot.
            calendar.extend(c.events.iter().copied().map(|t| (t, false, true)));
            calendar.sort_by(|a, b| a.0.total_cmp(&b.0));
            calendar.dedup_by(|b, a| {
                if b.0 == a.0 {
                    a.1 |= b.1;
                    a.2 |= b.2;
                    true
                } else {
                    false
                }
            });
            if calendar.len() > 8193 || calendar.windows(2).any(|w| w[1].0 - w[0].0 < dt / 1024.) {
                return Err(
                    "C16_CLOCK calendar exceeds 8193 knots or interval below declared step/1024"
                        .into(),
                );
            }
            // One initial solve, one BE per positive interval, one algebraic
            // solve per union of tick and event. Never count a coincidence twice.
            c.check_work(calendar.len() + calendar.iter().filter(|k| k.1 || k.2).count())?;
            Calendar::Merged(calendar)
        } else {
            c.check_work(steps + ticks + 2)?;
            Calendar::Fixed { steps, stride, dt }
        };
        // Native per-audit byte budget. Include upper bound of eight optional
        // graph observations; each f64 CSV field fits 26 bytes and delimiter.
        if multi
            && calendar
                .len()
                .checked_mul(
                    32 * (25
                        + 2 * stores.len()
                        + if nonlinear { 5 + 6 * diodes.len() } else { 0 }
                        + if scheduled { 5 + 8 * switches.len() } else { 0 }
                        + if multirate {
                            pins.len() + sources.len() + 8
                        } else {
                            0
                        }
                        + if bank {
                            pins.len() + 3 * sources.len()
                        } else {
                            0
                        }),
                )
                .and_then(|b| b.checked_add(16384))
                .is_none_or(|b| b > AUDIT_BYTES)
        {
            return Err("C13_LIMIT sampled full-state trace exceeds audit byte budget".into());
        }
        let companion = if pair {
            Some(
                c.slots
                    .iter()
                    .position(|s| is_coil(s.device))
                    .ok_or("C9_SCOPE missing inductor")?,
            )
        } else {
            None
        };
        Ok(Self {
            bank,
            diodes,
            switches,
            multirate,
            pins,
            sources,
            stores,
            companion,
            c,
            quantity,
            sense,
            drive,
            end,
            calendar,
        })
    }
    pub(crate) fn end(&self) -> f64 {
        self.end
    }
    fn sensed(&self, x: &[f64]) -> Result<f64> {
        self.sensed_at(x, self.sense, self.quantity)
    }
    fn sensed_at(&self, x: &[f64], idx: usize, kind: FeedbackProfile) -> Result<f64> {
        match kind {
            FeedbackProfile::RcVoltage
            | FeedbackProfile::RlcVoltage
            | FeedbackProfile::LinearVoltage => self.branch_voltage(x, idx),
            FeedbackProfile::RlCurrent | FeedbackProfile::LinearCurrent => {
                Ok(x[self.c.current_column(&self.c.slots[idx])?])
            }
        }
    }
    fn branch_voltage(&self, x: &[f64], idx: usize) -> Result<f64> {
        let [p, n, _] = self.c.slots[idx].ports;
        voltage_difference(x, p, n, self.c.names.len() - 1, "sampled storage voltage")
    }
    /// Keep every candidate state private; no caller receives partial results on error.
    pub(crate) fn execute(self, controller: SampledController) -> Result<String> {
        let mut counts = Counts::default();
        self.execute_with(controller, None, &DenseBackend, &mut counts)
    }
    pub(crate) fn capture(
        self,
        controller: SampledController,
        selection: &str,
    ) -> Result<(Waveforms, String)> {
        let mut sink = capture::Recorder::new(&self, selection)?;
        let mut counts = Counts::default();
        self.execute_with(controller, Some(&mut sink), &DenseBackend, &mut counts)?;
        sink.finish()
    }
    #[cfg(test)]
    pub(crate) fn sparse_feedback_trial(
        self,
        ctl: SampledController,
    ) -> (Result<String>, String, usize) {
        let b = SparseBackend::ordered();
        let mut c = Counts::default();
        let out = self.execute_with(ctl, None, &b, &mut c);
        let w = b.receipt(&c).expect("actual sparse receipt");
        if let Err(ref error) = out {
            println!("SPARSE_FEEDBACK_TRIAL_REFUSED {error}; receipt={w}");
        }
        if out.is_ok() {
            Self::assert_sparse_trial_receipt(&b, &c, &w);
        }
        (out, w, b.calls.get())
    }
    #[cfg(test)]
    fn assert_sparse_trial_receipt(b: &SparseBackend, c: &Counts, w: &str) {
        assert!(
            b.calls.get() > 0
                && b.touched.get() > 0
                && b.nnz.get() > 0
                && b.factor_work.get() > 0
                && b.peak_slots.get() > 0
        );
        assert!(
            b.nnz.get() <= b.touched.get()
                && b.touched.get() <= STAMP_LIMIT
                && b.peak_slots.get() <= sparse_linear_trial::Budget::default().slots
        );
        assert!(
            b.factor_work.get() <= c.work && c.work <= MAX_WORK && c.evaluations <= MAX_EVALUATIONS
        );
        assert!(
            w.contains("\"name\":\"sparse-experimental\",\"fallback\":false,")
                && w.contains(&format!("\"corrections\":{},", b.calls.get()))
                && w.contains(&format!("\"charged_work\":{},", c.work))
        );
    }
    #[cfg(test)]
    pub(crate) fn sparse_capture_trial(
        self,
        ctl: SampledController,
        selection: &str,
    ) -> (Result<(Waveforms, String)>, String, Option<f64>) {
        let mut sink = capture::Recorder::new(&self, selection).expect("fixed test selector");
        let b = SparseBackend::ordered();
        let mut c = Counts::default();
        let out = self.execute_with(ctl, Some(&mut sink), &b, &mut c);
        let last = sink.last_time_for_test();
        let w = b.receipt(&c).expect("actual sparse receipt");
        if let Err(ref error) = out {
            println!("SPARSE_FEEDBACK_TRIAL_REFUSED {error}; last={last:?}; receipt={w}");
        }
        if out.is_ok() {
            Self::assert_sparse_trial_receipt(&b, &c, &w);
        }
        (out.and_then(|_| sink.finish()), w, last)
    }
    fn execute_with<B: NewtonBackend>(
        mut self,
        mut controller: SampledController,
        mut sink: Option<&mut capture::Recorder>,
        backend: &B,
        counts: &mut Counts,
    ) -> Result<String> {
        let budget = self.c.iteration_budget();
        let mut x = self.c.initial_state_with(0., counts, backend)?;
        let mut out = String::from(self.quantity.columns());
        if self.quantity.multi() {
            if self.bank {
                out.push_str("time_s,tick,capacitor_J,inductor_J,left_source_W,left_resistor_W,left_capacitor_W,left_inductor_W,right_source_W,right_resistor_W,right_capacitor_W,right_inductor_W");
                for &(i, q) in &self.pins {
                    write!(out, ",input_{}_{}", self.c.slots[i].label, q.unit())
                        .map_err(|_| "C14_OUTPUT")?;
                }
                for &i in &self.sources {
                    let id = self.c.slots[i].label;
                    write!(out, ",command_{id}_V,applied_{id}_V,before_{id}_V")
                        .map_err(|_| "C14_OUTPUT")?;
                }
            } else {
                write!(out,"time_s,tick,measurement_{},command_V,applied_V,before_measurement_{},before_drive_V,capacitor_J,inductor_J,left_source_W,left_resistor_W,left_capacitor_W,left_inductor_W,right_source_W,right_resistor_W,right_capacitor_W,right_inductor_W",self.quantity.unit(),self.quantity.unit()).map_err(|_|"C13_OUTPUT formatting")?;
            }
            if self.multirate || !self.switches.is_empty() {
                out.push_str(
                    ",switch_transitions,graph_updates,event_solves,left_ideal_W,right_ideal_W",
                );
                for &idx in &self.switches {
                    let id = self.c.slots[idx].label;
                    for side in ["left", "right"] {
                        write!(
                            out,
                            ",{side}_{id}_closed,{side}_{id}_V,{side}_{id}_A,{side}_{id}_W"
                        )
                        .map_err(|_| "C16_OUTPUT")?;
                    }
                }
            }
            if self.multirate {
                for &(i, _) in &self.pins {
                    write!(out, ",sample_{}", self.c.slots[i].label).map_err(|_| "C17_OUTPUT")?;
                }
                for &i in &self.sources {
                    write!(out, ",update_{}", self.c.slots[i].label).map_err(|_| "C17_OUTPUT")?;
                }
                for alias in controller.memory_headers() {
                    write!(out, ",update_{alias}").map_err(|_| "C17_OUTPUT")?;
                }
            }
            if !self.diodes.is_empty() {
                out.push_str(",left_junction_W,right_junction_W,newton_iterations,newton_evaluations,newton_backtracks");
                for &idx in &self.diodes {
                    let id = self.c.slots[idx].label;
                    for side in ["left", "right"] {
                        write!(out, ",{side}_{id}_V,{side}_{id}_A,{side}_{id}_W")
                            .map_err(|_| "C15_OUTPUT")?;
                    }
                }
            }
            for &idx in &self.stores {
                let s = &self.c.slots[idx];
                let unit = if matches!(s.device, Device::Capacitor { .. }) {
                    "V"
                } else {
                    "A"
                };
                write!(out, ",state_{}_{unit},before_{}_{unit}", s.label, s.label)
                    .map_err(|_| "C13_OUTPUT formatting")?;
            }
            out.push('\n');
        }
        if controller.is_pi() {
            out.pop();
            out.push_str(if self.quantity == FeedbackProfile::RlCurrent {
                ",sampled_error_A,sampled_p_V,sampled_integral_V\n"
            } else {
                ",sampled_error_V,sampled_p_V,sampled_integral_V\n"
            });
        }
        if controller.memory_headers().next().is_some() {
            out.pop();
            for name in controller.memory_headers() {
                out.push(',');
                out.push_str(name);
            }
            out.push('\n');
        }
        let mut sampled = Vec::new();
        let mut held_bank = Vec::new();
        let mut held = 0.;
        let mut last = 0.;
        let (mut graph_updates, mut event_solves) = (0usize, 0usize);
        for k in 0..self.calendar.len() {
            let (t, tick, switch_event) = self.calendar.at(k);
            if k > 0 {
                let dt = t - last;
                if dt <= 0. {
                    return Err("C7_CLOCK non-increasing time".into());
                }
                let method = ResidualMethod::Implicit(ImplicitDiscretization::new(
                    finite(dt.recip(), "coupled reciprocal time step")?,
                    None,
                )?);
                let ctx = ResidualEvaluation {
                    time: t,
                    method,
                    old: Some(&x),
                    older: None,
                    left_limit: switch_event,
                };
                x = self.c.newton(&ctx, x.clone(), budget, counts, backend)?;
            }
            let pre = self.sensed(&x)?;
            let [p, n, _] = self.c.slots[self.drive].ports;
            let pre_drive =
                voltage_difference(&x, p, n, self.c.names.len() - 1, "physical prior drive")?;
            let left_v = if self.quantity == FeedbackProfile::RlCurrent {
                Some(self.branch_voltage(&x, self.sense)?)
            } else {
                None
            };
            let multi_left = if self.quantity.multi() {
                Some(self.c.measure(&x, t, switch_event)?)
            } else {
                None
            };
            let pair_arrival = if let Some(coil) = self.companion {
                Some((coil, self.c.measure(&x, t, false)?))
            } else {
                None
            };
            let mut update_drives = tick;
            if tick {
                if self.bank {
                    sampled = self
                        .pins
                        .iter()
                        .map(|&(idx, read)| match read {
                            FeedbackSensor::Storage(q) => self.sensed_at(&x, idx, q),
                            FeedbackSensor::Branch(read) => {
                                let left = multi_left
                                    .as_ref()
                                    .ok_or("C80_BRANCH_SCOPE missing accepted left native point")?;
                                Ok(read.value(left.readings[idx]))
                            }
                        })
                        .collect::<Result<_>>()?;
                    let cmds = controller.tick_ports(t, &sampled)?;
                    if cmds.len() != self.sources.len() {
                        return Err("C14_PORT missing commands".into());
                    }
                    // Complete acquisition/evaluation before mutating any circuit stamp;
                    // no intermediate source vector is ever submitted to MNA.
                    if self.multirate {
                        let (observed, _, due, _) = controller
                            .rate_sample()
                            .ok_or("C17_PORT missing native capture")?;
                        if due.len() != cmds.len() || observed.len() != self.pins.len() {
                            return Err("C17_PORT incomplete native clock witnesses".into());
                        }
                        sampled.clear();
                        sampled.extend_from_slice(observed);
                        update_drives = due.iter().any(|d| *d);
                        for (j, (&idx, &v)) in self.sources.iter().zip(&cmds).enumerate() {
                            if due[j] {
                                self.c.slots[idx].device = Device::Voltage(v);
                            } else if held_bank.get(j).copied() != Some(v) {
                                return Err(
                                    "C17_PORT unclocked source changed or was not initialized"
                                        .into(),
                                );
                            }
                        }
                    } else {
                        for (&idx, &v) in self.sources.iter().zip(&cmds) {
                            self.c.slots[idx].device = Device::Voltage(v);
                        }
                    }
                    held_bank = cmds;
                } else {
                    held = controller.tick(t, pre)?;
                    self.c.slots[self.drive].device = Device::Voltage(held);
                }
                graph_updates += 1;
            }
            if update_drives || switch_event {
                // Same native event solve holds C voltage or L current. All other
                // algebraic unknowns are recomputed under the new voltage drive.
                let ctx = ResidualEvaluation {
                    time: t,
                    method: ResidualMethod::Event,
                    old: Some(&x),
                    older: None,
                    left_limit: false,
                };
                x = self.c.newton(&ctx, x.clone(), budget, counts, backend)?;
                event_solves += 1;
            }
            let state = self.sensed(&x)?;
            let [p, n, _] = self.c.slots[self.drive].ports;
            let applied =
                voltage_difference(&x, p, n, self.c.names.len() - 1, "physical drive voltage")?;
            if let Some(left) = multi_left {
                let right = self.c.measure(&x, t, false)?;
                if let Some(s) = sink.as_deref_mut() {
                    s.push(t, &left, &right, &sampled, &held_bank)?;
                    last = t;
                    continue;
                }
                write!(out, "{t:.17e},{}", u8::from(tick)).map_err(|_| "C13_OUTPUT formatting")?;
                if !self.bank {
                    for v in [state, held, applied, pre, pre_drive] {
                        write!(out, ",{v:.17e}").map_err(|_| "C13_OUTPUT formatting")?;
                    }
                }
                for v in [
                    right.capacitor_stored,
                    right.inductor_stored,
                    left.source_delivered,
                    left.resistor_power,
                    left.capacitor_power,
                    left.inductor_power,
                    right.source_delivered,
                    right.resistor_power,
                    right.capacitor_power,
                    right.inductor_power,
                ] {
                    write!(out, ",{v:.17e}").map_err(|_| "C13_OUTPUT formatting")?;
                }
                if self.bank {
                    for v in &sampled {
                        write!(out, ",{v:.17e}").map_err(|_| "C14_OUTPUT")?;
                    }
                    for (&idx, cmd) in self.sources.iter().zip(&held_bank) {
                        let (r, l) = (right.readings[idx].v, left.readings[idx].v);
                        write!(out, ",{cmd:.17e},{r:.17e},{l:.17e}").map_err(|_| "C14_OUTPUT")?;
                    }
                }
                if self.multirate || !self.switches.is_empty() {
                    let mut branch_log = String::new();
                    let mut count = 0;
                    for &idx in &self.switches {
                        let Device::ScheduledSwitch(id) = self.c.slots[idx].device else {
                            return Err("C16_SCOPE unexpected switch".into());
                        };
                        let switch = self.c.scheduled[id];
                        let before = switch.closed_at(t, switch_event);
                        let after = switch.closed_at(t, false);
                        count += usize::from(before != after);
                        for (side, closed) in [(&left, before), (&right, after)] {
                            let r = &side.readings[idx];
                            write!(
                                branch_log,
                                ",{},{:.17e},{:.17e},{:.17e}",
                                u8::from(closed),
                                r.v,
                                r.i,
                                r.p
                            )
                            .map_err(|_| "C16_OUTPUT")?;
                        }
                    }
                    write!(
                        out,
                        ",{count},{graph_updates},{event_solves},{:.17e},{:.17e}{branch_log}",
                        left.ideal_power, right.ideal_power
                    )
                    .map_err(|_| "C16_OUTPUT")?;
                }
                if self.multirate {
                    let (_, ins, outs, mem) = controller
                        .rate_sample()
                        .ok_or("C17_PORT missing native rates")?;
                    for flag in ins.iter().chain(outs).chain(mem) {
                        write!(out, ",{}", u8::from(tick && *flag)).map_err(|_| "C17_OUTPUT")?;
                    }
                }
                if !self.diodes.is_empty() {
                    write!(
                        out,
                        ",{:.17e},{:.17e},{},{},{}",
                        left.diode_power,
                        right.diode_power,
                        counts.iterations,
                        counts.evaluations,
                        counts.backtracks
                    )
                    .map_err(|_| "C15_OUTPUT")?;
                    for &idx in &self.diodes {
                        for side in [&left, &right] {
                            let r = &side.readings[idx];
                            write!(out, ",{:.17e},{:.17e},{:.17e}", r.v, r.i, r.p)
                                .map_err(|_| "C15_OUTPUT")?;
                        }
                    }
                }
                for &idx in &self.stores {
                    let (r, l) = if matches!(self.c.slots[idx].device, Device::Capacitor { .. }) {
                        (right.readings[idx].v, left.readings[idx].v)
                    } else {
                        (right.readings[idx].i, left.readings[idx].i)
                    };
                    write!(out, ",{r:.17e},{l:.17e}").map_err(|_| "C13_OUTPUT formatting")?;
                }
                out.push('\n');
            } else if let Some((coil, left)) = pair_arrival {
                let right = self.c.measure(&x, t, false)?;
                // Both sets of powers come from the native branch-power ledger, not an
                // analytic reconstruction. The left side precedes a possible source jump.
                write!(out, "{t:.17e},{}", u8::from(tick)).map_err(|_| "C9_OUTPUT formatting")?;
                for val in [
                    state,
                    right.readings[coil].i,
                    held,
                    applied,
                    pre,
                    left.readings[coil].i,
                    pre_drive,
                    right.capacitor_stored,
                    right.inductor_stored,
                    left.source_delivered,
                    left.resistor_power,
                    left.capacitor_power,
                    left.inductor_power,
                    right.source_delivered,
                    right.resistor_power,
                    right.capacitor_power,
                    right.inductor_power,
                ] {
                    write!(out, ",{val:.17e}").map_err(|_| "C9_OUTPUT formatting")?;
                }
                out.push('\n');
            } else {
                match left_v {
                None => {
                    let current = x[self.c.current_column(&self.c.slots[self.sense])?];
                    writeln!(out,"{t:.17e},{},{state:.17e},{held:.17e},{applied:.17e},{current:.17e},{pre:.17e},{pre_drive:.17e}",u8::from(tick))
                }
                Some(left) => {
                    let v=self.branch_voltage(&x,self.sense)?;
                    let e=self.c.measure(&x,t,false)?.inductor_stored;
                    writeln!(out,"{t:.17e},{},{state:.17e},{held:.17e},{applied:.17e},{v:.17e},{pre:.17e},{pre_drive:.17e},{left:.17e},{e:.17e}",u8::from(tick))
                }
            }.map_err(|_| "C7_OUTPUT formatting")?;
            }
            if let Some([error, p, i]) = controller.pi_terms() {
                out.pop();
                writeln!(out, ",{error:.17e},{p:.17e},{i:.17e}")
                    .map_err(|_| "C10_OUTPUT formatting")?;
            }
            if !controller.memory_values().is_empty() {
                out.pop();
                for value in controller.memory_values() {
                    write!(out, ",{value:.17e}").map_err(|_| "C12_OUTPUT formatting")?;
                }
                out.push('\n');
            }
            last = t;
        }
        Ok(out)
    }
}

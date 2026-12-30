#![cfg(feature = "runtime-scalable-value-experimental")]
// Independent public CI integration fixture. Exact public synthetic RC carrier and
// actual previous published V2 stream; new pure/live consumer has no test hooks.
use ruat::{
    native_physics::*,
    native_physics_series::*,
    resource_context_v1::{ResourceLimitsV1, ledger_v1::*},
};
use std::{
    cell::Cell,
    io::{self, Write},
    path::Path,
    process::Command,
    rc::Rc,
    sync::atomic::AtomicBool,
    thread,
};
const CHILD: &str = "NV_N2D4B_PUBLIC_SERIES_CHILD";
const TIMES: [f64; 6] = [0., 1., 2., 2.5, 4., 5.5];
const BINARY: &[u8] = &[
    78, 86, 77, 78, 65, 48, 48, 49, 1, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0,
    0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0,
    0, 0, 0, 240, 63, 0, 0, 0, 0, 0, 0, 240, 63, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 192, 88,
    64, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 24, 64, 0, 0, 0, 0, 0, 0,
    240, 63, 0, 0, 0, 0, 0, 0, 28, 64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 63, 0, 0, 0,
    0, 0, 0, 0, 64, 0, 0, 0, 0, 0, 0, 4, 64, 0, 0, 0, 0, 0, 0, 16, 64, 0, 0, 0, 0, 0, 0, 22, 64, 0,
    0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1,
    0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
const TEXT: &[u8] = &[
    78, 86, 77, 78, 65, 84, 69, 88, 84, 49, 32, 49, 32, 51, 32, 52, 32, 49, 32, 50, 32, 54, 32, 50,
    13, 10, 91, 116, 111, 112, 111, 108, 111, 103, 121, 93, 13, 10, 82, 32, 48, 32, 103, 110, 100,
    35, 32, 114, 101, 115, 105, 115, 116, 111, 114, 32, 99, 111, 109, 109, 101, 110, 116, 13, 10,
    67, 32, 48, 32, 103, 110, 100, 13, 10, 73, 32, 103, 110, 100, 32, 48, 13, 10, 91, 112, 97, 114,
    97, 109, 101, 116, 101, 114, 115, 93, 13, 10, 48, 32, 49, 48, 48, 48, 32, 109, 206, 169, 13,
    10, 49, 32, 49, 48, 48, 48, 48, 48, 48, 32, 206, 188, 70, 32, 48, 32, 86, 13, 10, 50, 32, 57,
    57, 48, 48, 48, 32, 109, 65, 13, 10, 91, 100, 114, 105, 118, 101, 110, 93, 13, 10, 50, 13, 10,
    91, 107, 110, 111, 116, 115, 93, 13, 10, 48, 32, 115, 13, 10, 54, 48, 48, 48, 32, 109, 115, 13,
    10, 91, 97, 109, 112, 108, 105, 116, 117, 100, 101, 115, 93, 13, 10, 49, 32, 65, 13, 10, 55,
    48, 48, 48, 48, 48, 48, 32, 194, 181, 65, 13, 10, 91, 116, 97, 114, 103, 101, 116, 115, 93, 13,
    10, 48, 32, 115, 13, 10, 49, 32, 115, 13, 10, 50, 32, 115, 13, 10, 50, 53, 48, 48, 32, 109,
    115, 13, 10, 52, 32, 115, 13, 10, 53, 46, 53, 32, 115, 13, 10, 91, 109, 101, 116, 104, 111,
    100, 115, 93, 13, 10, 73, 110, 105, 116, 105, 97, 108, 32, 66, 69, 32, 66, 68, 70, 50, 32, 66,
    68, 70, 50, 32, 66, 69, 32, 66, 68, 70, 50, 13, 10, 91, 103, 117, 101, 115, 115, 93, 13, 10,
    48, 32, 86, 13, 10, 48, 32, 65, 13, 10, 91, 101, 110, 100, 93,
];
const RAW:&[u8]=br#"{"schema":2,"kind":"header","scope":"native-scheduled-discrete-observations-v2","format":"NVMNA001","nodes":1,"devices":3,"unknowns":2,"targets":6,"observe_start":0,"observe_count":2,"selection":"all","source_owner_ids":[[0,1],[1,1]],"structure_owner_ids":[[3,1],[4,1]],"plan_owner_ids":[[8,1],[9,1]],"policy":{"direction_profile":"exact-original-defect-refinement","restart":2,"max_iterations":128,"relative_tolerance":2.00000000000000000e-14,"absolute_tolerance":0.00000000000000000e0,"orthogonality_tolerance":1.00000000000000004e-10,"breakdown_tolerance":9.99999999999999999e-15,"pivot_tolerance":9.99999999999999999e-15,"absolute_a":9.99999999999999999e-15,"absolute_v":9.99999999999999999e-15,"scale_a":1.00000000000000000e0,"scale_v":1.00000000000000000e0,"initial_damping":1.00000000000000000e0,"minimum_damping":5.00000000000000000e-1,"max_accepted_iterations":8,"max_backtracks_per_direction":4}}
{"schema":2,"kind":"state_begin","ordinal":0,"time_bits":"0000000000000000","time":0.00000000000000000e0,"method_tag":0,"method":"initial","lineage":1,"predecessor":null,"older":null,"observe_start":0,"observe_count":2,"sample":"exact","disposition":"moved-corrected","nonlinear":{"directions_issued":1,"directions_completed":1,"trials_issued":1,"trials_completed":1,"accepted_iterations":1,"rejected_trials":0},"selection":{"prepaid":16,"authorized":16,"unused":0,"actions":1,"refills":1,"barriers":1},"physical":{"max_kcl_a":0.00000000000000000e0,"max_kcl_relative":0.00000000000000000e0,"max_voltage_source_relative":0.00000000000000000e0,"max_storage_relative":0.00000000000000000e0,"source_delivered_w":0.00000000000000000e0,"resistor_absorbed_w":0.00000000000000000e0,"capacitor_absorbed_w":0.00000000000000000e0,"inductor_absorbed_w":0.00000000000000000e0,"power_balance_w":0.00000000000000000e0,"capacitor_stored_j":0.00000000000000000e0,"inductor_stored_j":0.00000000000000000e0,"energy":null}}
{"schema":2,"kind":"observations","ordinal":0,"first_index":0,"count":2,"values":[{"index":0,"unit":"V","bits":"0000000000000000","value":0.00000000000000000e0},{"index":1,"unit":"A","bits":"3ff0000000000000","value":1.00000000000000000e0}]}
{"schema":2,"kind":"state_end","ordinal":0,"observe_count":2}
{"schema":2,"kind":"state_begin","ordinal":1,"time_bits":"3ff0000000000000","time":1.00000000000000000e0,"method_tag":1,"method":"be","lineage":2,"predecessor":1,"older":null,"observe_start":0,"observe_count":2,"sample":"interpolated","disposition":"moved-corrected","nonlinear":{"directions_issued":1,"directions_completed":1,"trials_issued":1,"trials_completed":1,"accepted_iterations":1,"rejected_trials":0},"selection":{"prepaid":16,"authorized":16,"unused":0,"actions":1,"refills":1,"barriers":1},"physical":{"max_kcl_a":0.00000000000000000e0,"max_kcl_relative":5.55111512312578270e-17,"max_voltage_source_relative":0.00000000000000000e0,"max_storage_relative":1.11022302462515629e-16,"source_delivered_w":2.00000000000000000e0,"resistor_absorbed_w":1.00000000000000000e0,"capacitor_absorbed_w":1.00000000000000022e0,"inductor_absorbed_w":0.00000000000000000e0,"power_balance_w":-2.22044604925031308e-16,"capacitor_stored_j":5.00000000000000000e-1,"inductor_stored_j":0.00000000000000000e0,"energy":{"kind":"be","source_work_j":2.00000000000000000e0,"resistor_work_j":1.00000000000000000e0,"capacitor_change_j":5.00000000000000000e-1,"inductor_change_j":0.00000000000000000e0,"capacitor_be_damping_j":5.00000000000000000e-1,"inductor_be_damping_j":0.00000000000000000e0,"energy_balance_j":0.00000000000000000e0,"reciprocal_mismatch_bound":0.00000000000000000e0,"max_storage_energy_defect_j":2.22044604925031308e-16,"energy_allowance_j":9.94759830064140891e-14}}}
{"schema":2,"kind":"observations","ordinal":1,"first_index":0,"count":2,"values":[{"index":0,"unit":"V","bits":"3ff0000000000000","value":1.00000000000000000e0},{"index":1,"unit":"A","bits":"3ff0000000000001","value":1.00000000000000022e0}]}
{"schema":2,"kind":"state_end","ordinal":1,"observe_count":2}
{"schema":2,"kind":"state_begin","ordinal":2,"time_bits":"4000000000000000","time":2.00000000000000000e0,"method_tag":2,"method":"bdf2-fixed","lineage":3,"predecessor":2,"older":1,"observe_start":0,"observe_count":2,"sample":"interpolated","disposition":"moved-corrected","nonlinear":{"directions_issued":1,"directions_completed":1,"trials_issued":1,"trials_completed":1,"accepted_iterations":1,"rejected_trials":0},"selection":{"prepaid":16,"authorized":16,"unused":0,"actions":1,"refills":1,"barriers":1},"physical":{"max_kcl_a":0.00000000000000000e0,"max_kcl_relative":0.00000000000000000e0,"max_voltage_source_relative":0.00000000000000000e0,"max_storage_relative":0.00000000000000000e0,"source_delivered_w":6.00000000000000000e0,"resistor_absorbed_w":4.00000000000000000e0,"capacitor_absorbed_w":2.00000000000000000e0,"inductor_absorbed_w":0.00000000000000000e0,"power_balance_w":0.00000000000000000e0,"capacitor_stored_j":2.00000000000000000e0,"inductor_stored_j":0.00000000000000000e0,"energy":{"kind":"bdf2-fixed","source_work_j":6.00000000000000000e0,"resistor_work_j":4.00000000000000000e0,"capacitor_change_j":1.50000000000000000e0,"inductor_change_j":0.00000000000000000e0,"capacitor_discrete_defect_j":5.00000000000000000e-1,"inductor_discrete_defect_j":0.00000000000000000e0,"capacitor_g_change_j":2.00000000000000000e0,"inductor_g_change_j":0.00000000000000000e0,"capacitor_g_dissipation_j":0.00000000000000000e0,"inductor_g_dissipation_j":0.00000000000000000e0,"energy_balance_j":0.00000000000000000e0,"reciprocal_mismatch_bound":0.00000000000000000e0,"max_storage_energy_defect_j":0.00000000000000000e0,"max_g_identity_defect_j":0.00000000000000000e0,"energy_allowance_j":2.84217094304040175e-13}}}
{"schema":2,"kind":"observations","ordinal":2,"first_index":0,"count":2,"values":[{"index":0,"unit":"V","bits":"4000000000000000","value":2.00000000000000000e0},{"index":1,"unit":"A","bits":"3ff0000000000000","value":1.00000000000000000e0}]}
{"schema":2,"kind":"state_end","ordinal":2,"observe_count":2}
{"schema":2,"kind":"state_begin","ordinal":3,"time_bits":"4004000000000000","time":2.50000000000000000e0,"method_tag":2,"method":"bdf2-variable","lineage":4,"predecessor":3,"older":2,"observe_start":0,"observe_count":2,"sample":"interpolated","disposition":"moved-corrected","nonlinear":{"directions_issued":1,"directions_completed":1,"trials_issued":1,"trials_completed":1,"accepted_iterations":1,"rejected_trials":0},"selection":{"prepaid":16,"authorized":16,"unused":0,"actions":1,"refills":1,"barriers":1},"physical":{"max_kcl_a":0.00000000000000000e0,"max_kcl_relative":0.00000000000000000e0,"max_voltage_source_relative":0.00000000000000000e0,"max_storage_relative":2.22044604925031308e-16,"source_delivered_w":8.75000000000000000e0,"resistor_absorbed_w":6.25000000000000000e0,"capacitor_absorbed_w":2.50000000000000000e0,"inductor_absorbed_w":0.00000000000000000e0,"power_balance_w":0.00000000000000000e0,"capacitor_stored_j":3.12500000000000000e0,"inductor_stored_j":0.00000000000000000e0,"energy":{"kind":"bdf2-variable","source_work_j":4.37500000000000000e0,"resistor_work_j":3.12500000000000000e0,"capacitor_change_j":1.12500000000000000e0,"inductor_change_j":0.00000000000000000e0,"capacitor_discrete_defect_j":1.25000000000000000e-1,"inductor_discrete_defect_j":0.00000000000000000e0,"energy_balance_j":0.00000000000000000e0,"reciprocal_mismatch_bound":0.00000000000000000e0,"max_storage_energy_defect_j":0.00000000000000000e0,"energy_allowance_j":1.96759275539193469e-13}}}
{"schema":2,"kind":"observations","ordinal":3,"first_index":0,"count":2,"values":[{"index":0,"unit":"V","bits":"4004000000000000","value":2.50000000000000000e0},{"index":1,"unit":"A","bits":"3ff0000000000000","value":1.00000000000000000e0}]}
{"schema":2,"kind":"state_end","ordinal":3,"observe_count":2}
{"schema":2,"kind":"state_begin","ordinal":4,"time_bits":"4010000000000000","time":4.00000000000000000e0,"method_tag":1,"method":"be","lineage":5,"predecessor":4,"older":null,"observe_start":0,"observe_count":2,"sample":"interpolated","disposition":"moved-corrected","nonlinear":{"directions_issued":1,"directions_completed":1,"trials_issued":1,"trials_completed":1,"accepted_iterations":1,"rejected_trials":0},"selection":{"prepaid":16,"authorized":16,"unused":0,"actions":1,"refills":1,"barriers":1},"physical":{"max_kcl_a":0.00000000000000000e0,"max_kcl_relative":0.00000000000000000e0,"max_voltage_source_relative":0.00000000000000000e0,"max_storage_relative":1.11022302462515654e-16,"source_delivered_w":2.00000000000000000e1,"resistor_absorbed_w":1.60000000000000000e1,"capacitor_absorbed_w":4.00000000000000000e0,"inductor_absorbed_w":0.00000000000000000e0,"power_balance_w":0.00000000000000000e0,"capacitor_stored_j":8.00000000000000000e0,"inductor_stored_j":0.00000000000000000e0,"energy":{"kind":"be","source_work_j":3.00000000000000000e1,"resistor_work_j":2.40000000000000000e1,"capacitor_change_j":4.87500000000000000e0,"inductor_change_j":0.00000000000000000e0,"capacitor_be_damping_j":1.12500000000000000e0,"inductor_be_damping_j":0.00000000000000000e0,"energy_balance_j":0.00000000000000000e0,"reciprocal_mismatch_bound":2.22044604925031357e-16,"max_storage_energy_defect_j":0.00000000000000000e0,"energy_allowance_j":1.10977893541530688e-12}}}
{"schema":2,"kind":"observations","ordinal":4,"first_index":0,"count":2,"values":[{"index":0,"unit":"V","bits":"4010000000000000","value":4.00000000000000000e0},{"index":1,"unit":"A","bits":"3ff0000000000000","value":1.00000000000000000e0}]}
{"schema":2,"kind":"state_end","ordinal":4,"observe_count":2}
{"schema":2,"kind":"state_begin","ordinal":5,"time_bits":"4016000000000000","time":5.50000000000000000e0,"method_tag":2,"method":"bdf2-fixed","lineage":6,"predecessor":5,"older":4,"observe_start":0,"observe_count":2,"sample":"interpolated","disposition":"moved-corrected","nonlinear":{"directions_issued":1,"directions_completed":1,"trials_issued":1,"trials_completed":1,"accepted_iterations":1,"rejected_trials":0},"selection":{"prepaid":16,"authorized":16,"unused":0,"actions":1,"refills":1,"barriers":1},"physical":{"max_kcl_a":0.00000000000000000e0,"max_kcl_relative":3.41607084500048185e-17,"max_voltage_source_relative":0.00000000000000000e0,"max_storage_relative":2.77555756156289086e-16,"source_delivered_w":3.57500000000000000e1,"resistor_absorbed_w":3.02500000000000000e1,"capacitor_absorbed_w":5.50000000000000266e0,"inductor_absorbed_w":0.00000000000000000e0,"power_balance_w":-2.66453525910037570e-15,"capacitor_stored_j":1.51250000000000000e1,"inductor_stored_j":0.00000000000000000e0,"energy":{"kind":"bdf2-fixed","source_work_j":5.36250000000000000e1,"resistor_work_j":4.53750000000000000e1,"capacitor_change_j":7.12500000000000000e0,"inductor_change_j":0.00000000000000000e0,"capacitor_discrete_defect_j":1.12500000000000000e0,"inductor_discrete_defect_j":0.00000000000000000e0,"capacitor_g_change_j":8.25000000000000000e0,"inductor_g_change_j":0.00000000000000000e0,"capacitor_g_dissipation_j":0.00000000000000000e0,"inductor_g_dissipation_j":0.00000000000000000e0,"energy_balance_j":0.00000000000000000e0,"reciprocal_mismatch_bound":2.22044604925031357e-16,"max_storage_energy_defect_j":3.55271367880050093e-15,"max_g_identity_defect_j":0.00000000000000000e0,"energy_allowance_j":2.00395255944840836e-12}}}
{"schema":2,"kind":"observations","ordinal":5,"first_index":0,"count":2,"values":[{"index":0,"unit":"V","bits":"4016000000000000","value":5.50000000000000000e0},{"index":1,"unit":"A","bits":"3ff0000000000002","value":1.00000000000000044e0}]}
{"schema":2,"kind":"state_end","ordinal":5,"observe_count":2}
{"schema":2,"kind":"end","scope":"native-scheduled-discrete-observations-v2","accepted_prefix":6,"emitted_prefix":6,"response_before_end":11593,"work_spent":143913,"payload_before_end":11961,"peak_resident_bytes":856,"limits":{"resident_bytes":134217728,"work_credits":1000000000,"payload_bytes":33554432,"metadata_bytes":1000000,"response_bytes":1048576},"verified_external":false,"lte":false,"active_ordinal":null,"state_begin_emitted":false,"observations_emitted":0}
"#;

fn unit(index: u64) -> NativePhysicsSeriesUnitV1 {
    if index == 0 {
        NativePhysicsSeriesUnitV1::Volt
    } else {
        NativePhysicsSeriesUnitV1::Ampere
    }
}
fn expected(index: u64, i: usize) -> f64 {
    if index == 0 { TIMES[i] } else { 1. }
}
fn near(actual: f64, want: f64) {
    assert!((actual - want).abs() <= 64. * f64::EPSILON * want.abs().max(1.));
}
fn check_pure(index: u64) {
    let mut decoder = NativePhysicsSeriesDecoderV1::new(index);
    let mut points = 0usize;
    let mut header = false;
    let mut end = false;
    for frame in RAW.split_inclusive(|b| *b == b'\n') {
        match decoder.consume_frame(frame).unwrap() {
            Some(NativePhysicsSeriesEventV1::Header(h)) => {
                assert!(!header);
                header = true;
                assert_eq!(
                    (
                        h.nodes,
                        h.unknowns,
                        h.targets,
                        h.observe_start,
                        h.observe_count,
                        h.index,
                        h.unit
                    ),
                    (1, 2, 6, 0, 2, index, unit(index))
                );
            }
            Some(NativePhysicsSeriesEventV1::Point(p)) => {
                assert_eq!(
                    (p.ordinal, p.index, p.unit, p.time_bits),
                    (points as u64, index, unit(index), TIMES[points].to_bits())
                );
                near(f64::from_bits(p.value_bits), expected(index, points));
                points += 1;
            }
            Some(NativePhysicsSeriesEventV1::End(e)) => {
                assert_eq!((e.accepted_prefix, e.emitted_prefix), (6, 6));
                end = true;
            }
            None => {}
        }
    }
    assert!(header && end);
    assert_eq!(points, 6);
    decoder.finish().unwrap();
    let p = decoder.progress();
    assert_eq!(
        (
            p.frame_bytes,
            p.frames,
            p.complete_prefix,
            p.active_ordinal,
            p.ended
        ),
        (RAW.len() as u64, 20, 6, None, true)
    );
}
struct Sink {
    raw: Vec<u8>,
    calls: Rc<Cell<usize>>,
    caller: thread::ThreadId,
}
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        assert_eq!(self.caller, thread::current().id());
        self.calls.set(self.calls.get() + 1);
        self.raw.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        assert_eq!(self.caller, thread::current().id());
        Ok(())
    }
}
fn options() -> NativePhysicsObservationOptionsV2 {
    NativePhysicsObservationOptionsV2 {
        limits: ResourceLimitsV1 {
            resident_bytes: 134217728,
            work_credits: 1000000000,
            payload_bytes: 33554432,
            disk_bytes: 0,
            workers: 1,
        },
        slots: LedgerSlotsV1 {
            jobs: 1,
            owners: 96,
            pins: 128,
            reservations: 48,
            metadata_bytes: 1000000,
        },
        selection: NativePhysicsObservationSelectionV2::All,
        input_bytes: 65536,
        response_bytes: 1048576,
    }
}
fn selected(index: u64, output_bytes: u64) -> NativePhysicsSeriesOptionsV1 {
    NativePhysicsSeriesOptionsV1 {
        index,
        input_bytes: 1048576,
        output_bytes,
    }
}
#[inline(never)]
fn live(
    path: &Path,
    text: bool,
    index: u64,
    cap: u64,
) -> (u64, NativePhysicsObservationRunReceiptV2) {
    let cancel = AtomicBool::new(false);
    let mut sink = Sink {
        raw: Vec::new(),
        calls: Rc::new(Cell::new(0)),
        caller: thread::current().id(),
    };
    let run = if text {
        run_native_physics_text_series_v1(path, options(), selected(index, cap), &mut sink, &cancel)
    } else {
        run_native_physics_series_v1(path, options(), selected(index, cap), &mut sink, &cancel)
    };
    assert!(
        run.error.is_none(),
        "unexpected consumer error {:?}",
        run.error
    );
    assert!(run.receipt.end_emitted);
    let native = match &run.native {
        Some(Ok(r)) => *r,
        Some(Err(e)) => panic!("native error {:?} {:?}", e.stage, e.cause),
        None => panic!("no actual native run"),
    };
    assert_eq!(
        (
            native.progress.accepted_prefix,
            native.progress.emitted_prefix,
            run.receipt.projected_complete_prefix,
            run.receipt.projected_bytes
        ),
        (6, 6, 6, sink.raw.len() as u64)
    );
    assert!(sink.calls.get() >= 8);
    let content = std::str::from_utf8(&sink.raw).unwrap();
    let rows: Vec<_> = content.lines().collect();
    assert_eq!(rows.len(), 8);
    let label = if index == 0 { "V" } else { "A" };
    assert!(rows[0].contains("\"kind\":\"series_header\""));
    for (i, row) in rows[1..7].iter().enumerate() {
        assert!(row.contains("\"kind\":\"point\""));
        assert!(row.contains(&format!("\"index\":{index},\"unit\":\"{label}\"")));
        let time = row
            .split_once("\"time\":")
            .unwrap()
            .1
            .split(',')
            .next()
            .unwrap()
            .parse::<f64>()
            .unwrap();
        let value = row
            .split_once("\"value\":")
            .unwrap()
            .1
            .split('}')
            .next()
            .unwrap()
            .parse::<f64>()
            .unwrap();
        assert_eq!(time.to_bits(), TIMES[i].to_bits());
        near(value, expected(index, i));
    }
    assert!(rows[7].contains("\"kind\":\"series_end\""));
    (sink.raw.len() as u64, native)
}
#[inline(never)]
fn terminal_cap(
    path: &Path,
    text: bool,
    index: u64,
    cap: u64,
    want: NativePhysicsObservationRunReceiptV2,
) {
    let cancel = AtomicBool::new(false);
    let mut sink = Sink {
        raw: Vec::new(),
        calls: Rc::new(Cell::new(0)),
        caller: thread::current().id(),
    };
    let run = if text {
        run_native_physics_text_series_v1(path, options(), selected(index, cap), &mut sink, &cancel)
    } else {
        run_native_physics_series_v1(path, options(), selected(index, cap), &mut sink, &cancel)
    };
    assert_eq!(
        run.error.as_ref().map(|e| e.code),
        Some(NativePhysicsSeriesErrorCodeV1::OutputLimit)
    );
    assert!(!run.receipt.end_emitted);
    assert_eq!(run.receipt.projected_complete_prefix, 6);
    assert_eq!(
        run.native.as_ref().and_then(|r| r.as_ref().ok()),
        Some(&want)
    );
    assert_eq!(run.receipt.projected_bytes, sink.raw.len() as u64);
    let content = std::str::from_utf8(&sink.raw).unwrap();
    assert_eq!(content.lines().count(), 7);
    assert!(!content.contains("\"kind\":\"series_end\""));
}
#[test]
fn series_stack_child() {
    let Ok(spec) = std::env::var(CHILD) else {
        return;
    };
    let (fmt, index) = spec.split_once(':').unwrap();
    let index = index.parse::<u64>().unwrap();
    let text = fmt == "text";
    assert!(text || fmt == "binary");
    let path = std::env::temp_dir().join(format!(
        "nv-n2d4b-series-{}-{fmt}-{index}.deck",
        std::process::id()
    ));
    std::fs::write(&path, if text { TEXT } else { BINARY }).unwrap();
    let requested = if cfg!(debug_assertions) {
        2 * 1024 * 1024
    } else {
        1024 * 1024
    };
    thread::Builder::new()
        .stack_size(requested)
        .spawn(move || {
            check_pure(index);
            let (bytes, native) = live(&path, text, index, 1048576);
            terminal_cap(&path, text, index, bytes - 1, native);
            std::fs::remove_file(path).unwrap();
        })
        .unwrap()
        .join()
        .unwrap();
}
#[test]
fn public_native_physics_series_stack() {
    if std::env::var_os(CHILD).is_some() {
        return;
    }
    for spec in ["binary:0", "binary:1", "text:0", "text:1"] {
        let r = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "series_stack_child", "--nocapture"])
            .env(CHILD, spec)
            .output()
            .unwrap();
        assert!(
            r.status.success(),
            "{spec} direct series child failed: {} {} {}",
            r.status,
            String::from_utf8_lossy(&r.stdout),
            String::from_utf8_lossy(&r.stderr)
        );
    }
}

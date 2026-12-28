//! Numeric-v9 transforms inside the existing staged evaluator.
use super::*;
use crate::runtime_foundation::array_static::ArrayTransform;
use array_proof::{ArrayExecution, MetaSite};

impl EvalState {
    pub(in crate::runtime_foundation) fn array_transform(
        &mut self,
        (at, source): (usize, usize),
        transform: ArrayTransform,
        input: &Value,
        desc: Desc,
        array: &ArrayExecution,
        (s, l): (Span, Limits),
    ) -> R<Value> {
        let (_, info) = array.check(
            input,
            Some((desc, self.bounds[source])),
            MetaSite::TransformSource,
            s,
        )?;
        let result = match transform {
            ArrayTransform::Slice {
                axis,
                start,
                len,
                step,
            } => input
                .view_slice_nd(
                    usize::from(axis),
                    start,
                    len,
                    step,
                    l.value,
                    self.resident(),
                )
                .map_err(|_| err("R_ND_INDEX", s))?,
            ArrayTransform::Permute { rank, order } => {
                let mut axes = [0usize; 8];
                for (a, &b) in axes.iter_mut().zip(&order) {
                    *a = usize::from(b);
                }
                input
                    .view_permute_nd(&axes[..usize::from(rank)], l.value, self.resident())
                    .map_err(|_| err("R_ND_PERMUTE", s))?
            }
            ArrayTransform::Reshape { shape } => input
                .view_reshape_nd(shape.axes(), l.value, self.resident())
                .map_err(|_| err("R_ND_RESHAPE_LAYOUT", s))?,
            #[cfg(feature = "runtime-scalable-value-experimental")]
            ArrayTransform::Broadcast { .. } => return Err(err("C7_PROFILE", s)),
            ArrayTransform::Materialize => {
                #[cfg(test)]
                array_proof::observer::update(|o| o.materialize_attempts += 1);
                let (value, words, copied, output) = input
                    .materialize_array(
                        l.value,
                        self.resident(),
                        self.bounds[at],
                        #[cfg(test)]
                        |allocation| {
                            array_proof::observer::update(|o| {
                                if allocation {
                                    o.materialize_buffers += 1;
                                } else {
                                    o.materialize_words += 1;
                                }
                            })
                        },
                    )
                    .map_err(|_| err("C8_ARRAY_PROVENANCE", s))?;
                if words != info.shape.logical() {
                    return Err(err("C8_ARRAY_PROVENANCE", s));
                }
                array.materialize_complete(words, copied, output, s)?;
                value
            }
        };
        Ok(result)
    }
    pub(in crate::runtime_foundation) fn observe_array(
        &mut self,
        at: usize,
        ins: &Inst,
        regs: &[Arc<Value>],
        value: &Arc<Value>,
        array: &ArrayExecution,
    ) -> R<Desc> {
        let s = ins.span;
        let (_, got) = array.check(
            value,
            Some((ins.desc, self.bounds[at])),
            MetaSite::VmOutput,
            s,
        )?;
        let mut created = false;
        match ins.op {
            Op::Input(_) => {}
            Op::ArrayTransform { source, transform } => {
                let (_, old) = array.check(&regs[source], None, MetaSite::TransformSource, s)?;
                if old.capacity > self.bounds[source] {
                    return Err(err("R3_BACKING_BOUND", s));
                }
                if matches!(transform, ArrayTransform::Materialize) {
                    created = true;
                    if value.shares_dense_backing(&regs[source]) {
                        return Err(err("C8_ARRAY_PROVENANCE", s));
                    }
                } else {
                    if !matches!(value.as_ref(), Value::DenseView(_))
                        || !value.shares_dense_backing(&regs[source])
                        || got.capacity != old.capacity
                        || got.backing_shape != old.backing_shape
                    {
                        return Err(err("R3_VIEW_NOT_SHARED", s));
                    }
                    // Offset/strides are those derived by the existing checked
                    // View methods, never reconstructed from copied numeric data.
                    self.storage.view_ops += 1;
                    array.alias_complete(s)?;
                }
            }
            Op::GemmF64 { .. } => created = true,
            _ => return Err(err("C7_PROFILE", s)),
        }
        if created {
            if !matches!(value.as_ref(), Value::Dense(_))
                || got.capacity != self.bounds[at]
                || got.capacity != checked_mul(got.shape.logical(), 8, s)?
                || got.shape != got.backing_shape
                || got.offset != 0
            {
                return Err(err("C8_ARRAY_PROVENANCE", s));
            }
            self.storage.created_dense_buffers += 1;
            self.storage.created_dense_capacity =
                checked_add(self.storage.created_dense_capacity, got.capacity, s)?;
        }
        Ok(ins.desc)
    }
}

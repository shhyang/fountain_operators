// Copyright (c) 2025 Shenghao Yang. All rights reserved.
// Licensed under the MIT License. See LICENSE-MIT for details.

//! [`DataOperator`] backed by contiguous [`SlabStorage`].

use bytes::Bytes;
use fountain_engine::algebra::finite_field::GF256;
use fountain_engine::traits::DataOperator;
use fountain_engine::types::{GF2_FIELD_POLY, Operation};
use std::any::Any;

use crate::gf_kernels::{GfBlockKernel, default_kernel};
use crate::slab_storage::SlabStorage;

/// Slab-backed operator: one contiguous buffer, `data_id → slot` map.
///
/// Operation semantics match [`VecDataOperater`](fountain_utility::VecDataOperater) (golden reference).
/// Uses the portable kernel via [`default_kernel()`]; see [`SimdDataOperator`](crate::simd_data_operator::SimdDataOperator) for SIMD.
pub struct SlabDataOperator {
    storage: SlabStorage,
    gf256: Option<GF256>,
    kernel: &'static dyn GfBlockKernel,
}

impl SlabDataOperator {
    #[must_use]
    pub fn new(vector_len: usize) -> Self {
        Self::with_kernel(vector_len, None, default_kernel())
    }

    #[must_use]
    pub fn new_with_gf256(vector_len: usize, pp: u16) -> Self {
        Self::with_kernel(
            vector_len,
            Some(GF256::new_with_primitive_polynomial(pp)),
            default_kernel(),
        )
    }

    /// Construct with an explicit kernel (used by [`SimdDataOperator`](crate::simd_data_operator::SimdDataOperator)).
    #[must_use]
    pub fn with_kernel(
        vector_len: usize,
        gf256: Option<GF256>,
        kernel: &'static dyn GfBlockKernel,
    ) -> Self {
        Self {
            storage: SlabStorage::new(vector_len),
            gf256,
            kernel,
        }
    }

    #[must_use]
    pub fn gf256(&self) -> Option<&GF256> {
        self.gf256.as_ref()
    }

    #[must_use]
    pub fn storage(&self) -> &SlabStorage {
        &self.storage
    }

    #[must_use]
    pub fn storage_mut(&mut self) -> &mut SlabStorage {
        &mut self.storage
    }

    /// Bind an external byte window as the payload for `data_id` (no copy).
    pub fn attach_view(&mut self, data_id: usize, owner: Bytes, offset: usize, len: usize) {
        assert_eq!(
            len,
            self.storage.vector_len(),
            "attach_view len {len} must match operator vector_len {}",
            self.storage.vector_len()
        );
        self.storage.attach_view(data_id, owner, offset);
    }

    /// Zero-copy `Bytes` when `data_id` is an attached view.
    #[must_use]
    pub fn view_bytes_for_id(&self, data_id: usize) -> Option<Bytes> {
        self.storage.view_bytes_for_id(data_id)
    }

    /// `Bytes` for `data_id` (view slice or copied slab slot).
    #[must_use]
    pub fn bytes_for_id(&self, data_id: usize) -> Bytes {
        self.storage.bytes_for_id(data_id)
    }

    /// Promote a slab slot to an attached `Bytes` view (no-op if already a view).
    pub fn materialize_as_bytes_view(&mut self, data_id: usize) -> Bytes {
        self.storage.materialize_as_bytes_view(data_id)
    }

    fn ensure_zero(&mut self, list_id: &[usize]) {
        for &id in list_id {
            self.storage.ensure_zero_by_id(id);
        }
    }

    fn multiply_alpha(&mut self, vector_id: usize) {
        let gf = self
            .gf256
            .as_ref()
            .expect("GF(256) is not set on SlabDataOperator");
        let slot = self.storage.ensure_id_exists(vector_id);
        self.kernel
            .mul_alpha_inplace(gf, self.storage.slot_slice_mut(slot));
    }

    fn multiply_scalar(&mut self, scalar: u8, vector_id: usize) {
        let slot = self.storage.ensure_id_exists(vector_id);
        match scalar {
            0 => self.storage.slot_slice_mut(slot).fill(0),
            1 => {}
            _ => {
                let gf = self
                    .gf256
                    .as_ref()
                    .expect("GF(256) is not set on SlabDataOperator");
                self.kernel
                    .mul_scalar_inplace(gf, self.storage.slot_slice_mut(slot), scalar);
            }
        }
    }

    fn xor_id_into(&mut self, src_id: usize, target_id: usize) {
        if src_id == target_id {
            return;
        }
        let target_slot = self.storage.ensure_id_exists(target_id);
        if self.storage.is_view(src_id) {
            let src = self.storage.get_by_id(src_id).to_vec();
            self.kernel
                .xor_inplace(self.storage.slot_slice_mut(target_slot), &src);
            return;
        }
        let Some(src_slot) = self.storage.slot_for_id_opt(src_id) else {
            return;
        };
        if src_slot == target_slot {
            return;
        }
        let (dst, src) = self.storage.get_pair_mut(target_slot, src_slot);
        self.kernel.xor_inplace(dst, src);
    }

    fn add_to_vector(&mut self, list_id: &[usize], target_id: usize) {
        let _ = self.storage.ensure_id_exists(target_id);
        for &id in list_id {
            self.xor_id_into(id, target_id);
        }
    }

    fn broadcast_add(&mut self, source_id: usize, target_ids: &[usize]) {
        for &target_id in target_ids {
            self.xor_id_into(source_id, target_id);
        }
    }

    fn mul_add(&mut self, source_id: usize, scalar: u8, target_id: usize) {
        let target_slot = self.storage.ensure_id_exists(target_id);
        match scalar {
            0 => self.storage.slot_slice_mut(target_slot).fill(0),
            1 => self.add_to_vector(&[source_id], target_id),
            _ => {
                let src = self.storage.get_by_id(source_id).to_vec();
                let gf = self
                    .gf256
                    .as_ref()
                    .expect("GF(256) is not set on SlabDataOperator");
                let dst = self.storage.slot_slice_mut(target_slot);
                self.kernel.mul_add_inplace(gf, dst, &src, scalar);
            }
        }
    }

    fn move_to(&mut self, src_id: usize, target_id: usize) {
        self.storage.move_id(src_id, target_id);
    }

    fn copy_to(&mut self, src_id: usize, target_id: usize) {
        self.storage.copy_id(src_id, target_id);
    }

    fn remove(&mut self, id: usize) {
        self.storage.remove_id(id);
    }
}

impl DataOperator for SlabDataOperator {
    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }

    fn alias_to(&mut self, src_id: usize, target_id: usize) -> bool {
        self.storage.alias_id(src_id, target_id);
        true
    }

    fn config_finite_field(&mut self, pp: u16) {
        if pp == GF2_FIELD_POLY {
            self.gf256 = None;
            return;
        }
        if self
            .gf256
            .as_ref()
            .is_some_and(|gf| gf.primitive_polynomial() == pp)
        {
            return;
        }
        self.gf256 = Some(GF256::new_with_primitive_polynomial(pp));
    }

    fn config_finite_field_from(&mut self, gf: &GF256) {
        if self
            .gf256
            .as_ref()
            .is_some_and(|f| f.primitive_polynomial() == gf.primitive_polynomial())
        {
            return;
        }
        self.gf256 = Some(gf.clone());
    }

    fn insert_vector(&mut self, src: &[u8], data_id: usize) {
        self.storage.insert_by_id(data_id, src);
    }

    fn get_vector(&self, data_id: usize) -> &[u8] {
        self.storage.get_by_id(data_id)
    }

    fn ensure_zero_range(&mut self, range: std::ops::Range<usize>) {
        for id in range {
            self.storage.ensure_zero_by_id(id);
        }
    }

    fn move_to_n(&mut self, src_start: usize, dst_start: usize, count: usize) {
        for i in 0..count {
            self.move_to(src_start + i, dst_start + i);
        }
    }

    fn copy_to_n(&mut self, src_start: usize, dst_start: usize, count: usize) {
        for i in 0..count {
            self.copy_to(src_start + i, dst_start + i);
        }
    }

    fn execute(&mut self, operation: &Operation) {
        match operation {
            Operation::EnsureZero { list_id } => self.ensure_zero(list_id),
            Operation::EnsureZeroOne { id } => self.storage.ensure_zero_by_id(*id),
            Operation::EnsureZeroRange { start, end } => {
                for id in *start..*end {
                    self.storage.ensure_zero_by_id(id);
                }
            }
            Operation::MultiplyAlpha { id } => self.multiply_alpha(*id),
            Operation::MultiplyScalar { scalar, id } => self.multiply_scalar(*scalar, *id),
            Operation::AddOneToVector { src_id, target_id } => {
                self.add_to_vector(&[*src_id], *target_id);
            }
            Operation::AddTwoToVector { s0, s1, target_id } => {
                self.add_to_vector(&[*s0, *s1], *target_id);
            }
            Operation::AddThreeToVector {
                s0,
                s1,
                s2,
                target_id,
            } => {
                self.add_to_vector(&[*s0, *s1, *s2], *target_id);
            }
            Operation::AddToVector { list_id, target_id } => {
                self.add_to_vector(list_id, *target_id);
            }
            Operation::BroadcastAdd { src_id, target_ids } => {
                self.broadcast_add(*src_id, target_ids);
            }
            Operation::MulAdd {
                src_id,
                scalar,
                target_id,
            } => self.mul_add(*src_id, *scalar, *target_id),
            Operation::MoveTo { src_id, target_id } => self.move_to(*src_id, *target_id),
            Operation::MoveToN {
                src_start,
                dst_start,
                count,
            } => self.move_to_n(*src_start, *dst_start, *count),
            Operation::CopyTo { src_id, target_id } => self.copy_to(*src_id, *target_id),
            Operation::CopyToN {
                src_start,
                dst_start,
                count,
            } => self.copy_to_n(*src_start, *dst_start, *count),
            Operation::Remove { id } => self.remove(*id),
            Operation::InfoCodedVector { .. } => {}
        }
    }
}

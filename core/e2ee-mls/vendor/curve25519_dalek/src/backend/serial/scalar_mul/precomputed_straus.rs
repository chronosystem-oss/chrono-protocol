// -*- mode: rust; -*-
//
// This file is part of curve25519-dalek.
// Copyright (c) 2019 Henry de Valence.
// See LICENSE for licensing information.
//
// Authors:
// - Henry de Valence <hdevalence@hdevalence.ca>

//! Precomputation for Straus's method.

#![allow(non_snake_case)]

use alloc::vec::Vec;

use core::borrow::Borrow;
use core::cmp::Ordering;
use core::ops::{Add,Sub};

use crate::backend::serial::curve_models::{
    AffineNielsPoint, CompletedPoint, ProjectiveNielsPoint, ProjectivePoint,
};
use crate::edwards::EdwardsPoint;
use crate::scalar::Scalar;
use crate::traits::Identity;
use crate::traits::VartimePrecomputedMultiscalarMul;
use crate::window::{NafLookupTable5, NafLookupTable8};

#[allow(missing_docs)]
pub struct VartimePrecomputedStraus {
    static_lookup_tables: Vec<NafLookupTable8<AffineNielsPoint>>,
}

impl VartimePrecomputedMultiscalarMul for VartimePrecomputedStraus {
    type Point = EdwardsPoint;

    fn new<I>(static_points: I) -> Self
    where
        I: IntoIterator,
        I::Item: Borrow<Self::Point>,
    {
        Self {
            static_lookup_tables: static_points
                .into_iter()
                .map(|P| NafLookupTable8::<AffineNielsPoint>::from(P.borrow()))
                .collect(),
        }
    }

    fn len(&self) -> usize {
        self.static_lookup_tables.len()
    }

    fn is_empty(&self) -> bool {
        self.static_lookup_tables.is_empty()
    }

    fn optional_mixed_multiscalar_mul<I, J, K>(
        &self,
        static_scalars: I,
        dynamic_scalars: J,
        dynamic_points: K,
    ) -> Option<Self::Point>
    where
        I: IntoIterator,
        I::Item: Borrow<Scalar>,
        J: IntoIterator,
        J::Item: Borrow<Scalar>,
        K: IntoIterator<Item = Option<Self::Point>>,
    {
        shared_mixed(&self.static_lookup_tables, static_scalars, dynamic_scalars, dynamic_points)

    }
}


// SafeTap SDK23 candidate typed lookup: callers cannot mismatch scalar window and table size.
trait StaticLookup {
    type Point: Copy;
    const WIDTH: usize;
    fn select(&self, positive_digit: usize) -> Self::Point;
}
// Private borrowed-table forwarding; arithmetic loop and dispatch ordering unchanged.
impl<L:StaticLookup+?Sized> StaticLookup for &L {
    type Point=L::Point; const WIDTH:usize=L::WIDTH;
    fn select(&self,digit:usize)->Self::Point { <L as StaticLookup>::select(*self,digit) }
}
impl StaticLookup for NafLookupTable8<AffineNielsPoint> {
    type Point=AffineNielsPoint; const WIDTH:usize=8;
    fn select(&self,digit:usize)->Self::Point { NafLookupTable8::<AffineNielsPoint>::select(self,digit) }
}

impl StaticLookup for NafLookupTable5<ProjectiveNielsPoint> {
    type Point=ProjectiveNielsPoint; const WIDTH:usize=5;
    fn select(&self,digit:usize)->Self::Point { NafLookupTable5::<ProjectiveNielsPoint>::select(self,digit) }
}
// ONE original arithmetic loop. Every operation below is an existing curve API.
fn shared_mixed<L,I,J,K>(tables:&[L],static_scalars:I,dynamic_scalars:J,dynamic_points:K)->Option<EdwardsPoint>
where L:StaticLookup,
 I:IntoIterator,I::Item:Borrow<Scalar>,J:IntoIterator,J::Item:Borrow<Scalar>,K:IntoIterator<Item=Option<EdwardsPoint>>,
 for<'a,'b> &'a EdwardsPoint: Add<&'b L::Point,Output=CompletedPoint> + Sub<&'b L::Point,Output=CompletedPoint>,
{
        let static_nafs = static_scalars
            .into_iter()
            .map(|c| c.borrow().non_adjacent_form(L::WIDTH))
            .collect::<Vec<_>>();
        let dynamic_nafs: Vec<_> = dynamic_scalars
            .into_iter()
            .map(|c| c.borrow().non_adjacent_form(5))
            .collect::<Vec<_>>();

        let dynamic_lookup_tables = dynamic_points
            .into_iter()
            .map(|P_opt| P_opt.map(|P| NafLookupTable5::<ProjectiveNielsPoint>::from(&P)))
            .collect::<Option<Vec<_>>>()?;

        let sp = tables.len();
        let dp = dynamic_lookup_tables.len();
        assert!(sp >= static_nafs.len());
        assert_eq!(dp, dynamic_nafs.len());

        // We could save some doublings by looking for the highest
        // nonzero NAF coefficient, but since we might have a lot of
        // them to search, it's not clear it's worthwhile to check.
        // SafeTap SDK23 candidate public-input optimization: skip only leading zero NAF
        // rounds. Scan actual digits, retaining 65/129-bit carry positions.
        let highest = static_nafs.iter().chain(dynamic_nafs.iter())
            .filter_map(|naf| naf.iter().rposition(|digit| *digit != 0))
            .max().unwrap_or(0);
        let mut S = ProjectivePoint::identity();
        for j in (0..=highest).rev() {
            let mut R: CompletedPoint = S.double();

            for i in 0..dp {
                let t_ij = dynamic_nafs[i][j];
                match t_ij.cmp(&0) {
                    Ordering::Greater => {
                        R = <&EdwardsPoint as Add<&ProjectiveNielsPoint>>::add(&R.as_extended(), &dynamic_lookup_tables[i].select(t_ij as usize))
                    }
                    Ordering::Less => {
                        R = <&EdwardsPoint as Sub<&ProjectiveNielsPoint>>::sub(&R.as_extended(), &dynamic_lookup_tables[i].select(-t_ij as usize))
                    }
                    Ordering::Equal => {}
                }
            }

            #[allow(clippy::needless_range_loop)]
            for i in 0..static_nafs.len() {
                let t_ij = static_nafs[i][j];
                match t_ij.cmp(&0) {
                    Ordering::Greater => {
                        R = &R.as_extended() + &tables[i].select(t_ij as usize)
                    }
                    Ordering::Less => {
                        R = &R.as_extended() - &tables[i].select(-t_ij as usize)
                    }
                    Ordering::Equal => {}
                }
            }

            S = R.as_projective();
        }

        Some(S.as_extended())
}

/// SafeTap SDK23 candidate explicit Projective window5 public-point storage.
pub struct VartimeProjectivePrecomputedStraus5 {
    static_lookup_tables:Vec<NafLookupTable5<ProjectiveNielsPoint>>,
}
impl VartimePrecomputedMultiscalarMul for VartimeProjectivePrecomputedStraus5 {
    type Point=EdwardsPoint;
    fn new<I>(points:I)->Self where I:IntoIterator,I::Item:Borrow<EdwardsPoint> {
        Self {static_lookup_tables:points.into_iter().map(|p|NafLookupTable5::<ProjectiveNielsPoint>::from(p.borrow())).collect()}
    }
    fn len(&self)->usize {self.static_lookup_tables.len()}
    fn is_empty(&self)->bool {self.static_lookup_tables.is_empty()}
    fn optional_mixed_multiscalar_mul<I,J,K>(&self,a:I,b:J,p:K)->Option<EdwardsPoint>
    where I:IntoIterator,I::Item:Borrow<Scalar>,J:IntoIterator,J::Item:Borrow<Scalar>,K:IntoIterator<Item=Option<EdwardsPoint>> {
        shared_mixed(&self.static_lookup_tables,a,b,p)
    }
}

/// SafeTap SDK23 candidate explicit Projective window8 public-point storage.
impl VartimeProjectivePrecomputedStraus5 {
    /// Logical retained lookup payload, based on the actual table type/capacity.
    pub fn retained_heap_bytes(&self) -> usize {
        self.static_lookup_tables.capacity() * size_of::<NafLookupTable5<ProjectiveNielsPoint>>()
    }
}

#[cfg(all(feature="safetap-shared-fixed-b",target_arch="aarch64",curve25519_dalek_backend="serial",curve25519_dalek_bits="64"))]
impl VartimeProjectivePrecomputedStraus5 {
    // Fixed canonical B only: no caller-supplied B or lifetime/reference can enter.
    pub(crate) fn fixed_b_fourway(&self,scalars:&[Scalar;8])->EdwardsPoint {
        let a=&self.static_lookup_tables;
        let b=&crate::safetap_shared_b_table::FIXED_B;
        assert_eq!(a.len(),4);
        let interleaved=[&a[0],&b[0],&a[1],&b[1],&a[2],&b[2],&a[3],&b[3]];
        shared_mixed(&interleaved,scalars.iter(),core::iter::empty::<&Scalar>(),core::iter::empty::<Option<EdwardsPoint>>()).expect("fixed eight tables")
    }
}

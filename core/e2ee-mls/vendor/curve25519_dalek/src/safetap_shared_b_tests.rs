// Created by Kimiharu Miyakoshi on 2026/10/25.
// Copyright © 2003-2026 Chronosystem Co., Ltd.
// SPDX-License-Identifier: BSD-3-Clause
//! Fixed public B only; existing field and point operations, no arithmetic implementation.
use crate::{constants,edwards::EdwardsPoint,scalar::Scalar,traits::Identity,window::NafLookupTable5,backend::serial::curve_models::ProjectiveNielsPoint,safetap_shared_b_table::FIXED_B};
#[test]fn all32_entries_four_coordinates_and_odd_shifted_points_match(){
 assert_eq!(size_of_val(&FIXED_B),5120);let mut independent_base=constants::ED25519_BASEPOINT_POINT;
 for i in 0..4 {let base=if i==0{constants::ED25519_BASEPOINT_POINT}else{constants::ED25519_BASEPOINT_POINT.mul_by_pow_2(i as u32*64)};let runtime=NafLookupTable5::<ProjectiveNielsPoint>::from(&base);
  for j in 0..8 {let a=&FIXED_B[i].0[j];let b=&runtime.0[j];for(x,y)in[(a.Y_plus_X,b.Y_plus_X),(a.Y_minus_X,b.Y_minus_X),(a.Z,b.Z),(a.T2d,b.T2d)]{assert!(x.to_bytes()==y.to_bytes());}
   let odd=2*j+1;let actual=(&EdwardsPoint::identity()+&FIXED_B[i].select(odd)).as_extended();let expected=&independent_base*&Scalar::from(odd as u64);assert!(actual.compress()==expected.compress());}
  independent_base=independent_base.mul_by_pow_2(64);
 }
}
#[test]fn reference_lookups_match_owned_lookups_with_full_65bit_carries_and_mixed_order(){
 use crate::edwards::FourWayProjective5Precomputation;
 for p in constants::EIGHT_TORSION {let p=p+constants::ED25519_BASEPOINT_POINT;let table=FourWayProjective5Precomputation::new(&p);
  for a in [Scalar::ZERO,Scalar::ONE,Scalar::from(u64::MAX),Scalar::from(u128::MAX),-Scalar::ONE] {for b in [Scalar::ZERO,Scalar::ONE,Scalar::from(u64::MAX),Scalar::from(u128::MAX),-Scalar::ONE]{let expected=EdwardsPoint::vartime_double_scalar_mul_basepoint(&a,&p,&b);let got=table.evaluate(&a,&b);assert!(expected.compress()==got.compress());}}
 }
}
#[test]fn fixed_public_table_is_send_sync_and_shared_immutable(){fn proof<T:Send+Sync>(){}proof::<[NafLookupTable5<ProjectiveNielsPoint>;4]>();let base=FIXED_B.as_ptr()as usize;let jobs=(0..8).map(|_|std::thread::spawn(move||{assert!(FIXED_B.as_ptr()as usize==base);for table in &FIXED_B{for odd in (1..16).step_by(2){let _=table.select(odd);}}})).collect::<std::vec::Vec<_>>();for job in jobs{job.join().unwrap();}}

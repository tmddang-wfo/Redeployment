#![allow(non_snake_case)]

use crate::utils::{STAFF_NUM, WEEK_NUM};

#[derive(Debug, Clone)]
pub struct Staff {
    pub id: usize,
    pub agency: usize,
    pub group: usize,
}

#[derive(Debug)]
pub struct Dummy {
    pub id: usize,
    pub agency: usize,
}

#[derive(Debug)]
pub struct Day {
    pub order: usize,
    pub id: usize,
    pub day_type: usize,
    pub morning_cov: usize,
    pub afternoon_cov: usize,
}

#[derive(Debug)]
pub struct Shift {
    pub id: usize,
    pub shift_type : usize,
    pub shift_duration: usize,
}

#[derive(Clone, Debug)]
pub struct Solution {
    pub staffs_schedule: Vec<Vec<usize>>,
    pub dummy_assignment: Vec<[usize; 3]>,
    pub actual_wh: Vec<usize>,
    pub obj_value: f64
}

impl Solution {
    pub fn new(staffs_schedule: Vec<Vec<usize>>,dummy_assignment: Vec<[usize; 3]>, actual_wh: Vec<usize>, obj_value: f64) -> Solution {
        Self{staffs_schedule, dummy_assignment, actual_wh, obj_value}
    }
}

#[derive(Clone, Debug)]
pub struct RedeploymentSolution {
    pub redeployment_schedule: Vec<usize>,
    pub dummy_assignment: Vec<[usize;3]>,
    pub actual_wh: f64,
    pub obj_value: f64
}

impl RedeploymentSolution {
    pub fn new(redeployment_schedule: Vec<usize>,dummy_assignment: Vec<[usize;3]>, actual_wh: f64, obj_value: f64) -> RedeploymentSolution {
        Self{redeployment_schedule, dummy_assignment, actual_wh, obj_value}
    }
}

#[derive(Debug)]
pub struct SolverInput {
    pub redeploy_staff: Staff,
    pub actual_morning_cov: Vec<usize>,
    pub actual_afternoon_cov: Vec<usize>,
    pub actual_morning_agency: Vec<usize>,
    pub actual_afternoon_agency: Vec<usize>,
}
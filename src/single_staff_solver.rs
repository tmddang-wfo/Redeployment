#![allow(non_snake_case)]

use std::arch::x86_64::_mm256_testc_pd;
use crate::utils::*;
use crate::structs::*;
use highs::{Sense, HighsModelStatus, RowProblem};

fn get_2D_idx(subset: &usize, shift: &usize, day: &usize) -> usize{
    let flatten_idx = subset + shift*DAY_NUM + day;
    flatten_idx
}

pub fn run_single_staff_solver(redeployment_data: &SolverInput,
                  shifts: &Vec<Shift>,
                  days: &Vec<Day>) -> RedeploymentSolution {

    //Define redeployment parameters
    let staff_id = redeployment_data.redeploy_staff.id;
    let staff_agency = redeployment_data.redeploy_staff.agency;
    let staff_group = redeployment_data.redeploy_staff.group;
    let actual_morning_cov = redeployment_data.actual_morning_cov.clone();
    let actual_afternoon_cov = redeployment_data.actual_afternoon_cov.clone();
    let actual_morning_agency = redeployment_data.actual_morning_agency.clone();
    let actual_afternoon_agency = redeployment_data.actual_afternoon_agency.clone();

    //Define number of variables for flatten function
    let NUM_VARS_X: usize = SHIFT_NUM*DAY_NUM;
    let NUM_VARS_Z: usize = SHIFT_NUM*DAY_NUM;
    let NUM_VARS_ACTUAL: usize = 1;
    let NUM_VARS_GAP: usize = 1;
    let NUM_VARS_TOTAL: usize = NUM_VARS_X + NUM_VARS_Z + NUM_VARS_ACTUAL + NUM_VARS_GAP;

    let SUBSET_X: usize =  0;
    let SUBSET_Z: usize = &SUBSET_X + &NUM_VARS_X;
    let SUBSET_ACTUAL: usize = &SUBSET_Z + &NUM_VARS_Z;
    let SUBSET_GAP: usize = &SUBSET_ACTUAL + &NUM_VARS_ACTUAL;

    //Initiate solver
    let mut pb = RowProblem::default();
    let mut total_vars: Vec<highs::Col> = Vec::new();


    //-----------------------Define decision variables & objective function-----------------------
    //Add decision variables x(i,j,k)
    for _ in 0..NUM_VARS_X{
        let col_x = pb.add_integer_column(COEF_X, 0.0..=1.0);
        total_vars.push(col_x);
    }

    //Add decision variable z(i_prime, j, k)
    for _ in 0..NUM_VARS_Z{
        let col_z = pb.add_integer_column(COEF_Z, 0.0..);
        total_vars.push(col_z);
    }

    //Add decision variables actual(i)
    for _ in 0..NUM_VARS_ACTUAL{
        let col_actual = pb.add_integer_column(COEF_ACTUAL, 0.0..);
        total_vars.push(col_actual);
    }

    //Add decision variables gap(i)
    for _ in 0..NUM_VARS_GAP{
        let col_gap = pb.add_integer_column(COEF_GAP, 0.0..);
        total_vars.push(col_gap);
    }


    //Define objective function
    //Constraint 1: Calculate the actual working hour
    let mut coef: Vec<(highs::Col, f64)> = Vec::new();
    let actual_idx = SUBSET_ACTUAL;
    let col_actual = total_vars[actual_idx];
    coef.push((col_actual, -1.0));

    for j in 0..SHIFT_NUM {
        for k in 0..DAY_NUM {
            let x_idx = get_2D_idx(&SUBSET_X, &j, &k);
            let col_x = total_vars[x_idx];
            coef.push((col_x, (shifts[j].shift_duration as f64)))
            }
        } pb.add_row(0.0..=0.0, &coef);


    //Constraint 2.1 Calculate gap working hour (1): 44 <= Gap + Actual <= Inf
    let mut coef: Vec<(highs::Col, f64)> = Vec::new();
    let actual_idx = SUBSET_ACTUAL;
    let actual_col = total_vars[actual_idx];
    coef.push((actual_col, 1.0));

    let gap_idx = SUBSET_GAP;
    let gap_col = total_vars[gap_idx];
    coef.push((gap_col, 1.0));

    //Add constraint
    pb.add_row(44.0.., &coef);


    //Constraint 2.2 Calculate gap working hour(2): 0 <= Actual - Gap <= 44
    let mut coef: Vec<(highs::Col, f64)> = Vec::new();
    let actual_idx = SUBSET_ACTUAL;
    let actual_col= total_vars[actual_idx];
    coef.push((actual_col, 1.0));

    let gap_idx = SUBSET_GAP;
    let gap_col = total_vars[gap_idx];
    coef.push((gap_col, -1.0));

    //Add constraint
    pb.add_row(0.0..=44.0, &coef);


    //Constraint 3 Calculate total penalty for dummy assignment
    let mut coef: Vec<(highs::Col, f64)> = Vec::new();
    for j in 0..SHIFT_NUM{
        for k in 0..DAY_NUM{
            let z_idx = get_2D_idx(&SUBSET_Z, &j, &k);
            let col_z= total_vars[z_idx];
            coef.push((col_z, 1.0));
        }
    } pb.add_row(0.0.., &coef);


    //----------------------------------Add set of constraints----------------------------------
    //Constraint 4: Each staff works exactly one shift per day
    for k in 0..DAY_NUM{
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        for j in 0..SHIFT_NUM{
            let x_idx = get_2D_idx(&SUBSET_X, &j, &k);
            let col_x= total_vars[x_idx];
            coef.push((col_x, 1.0));
        } pb.add_row(1.0..=1.0, &coef)
    }

    //Constraint 5: Each staff has exactly on DO shift per week
    let mut coef: Vec<(highs::Col, f64)> = Vec::new();
    for k in 0..DAY_NUM{
        let x_idx = get_2D_idx(&SUBSET_X, &SHIFT_DO, &k);
        let col_x= total_vars[x_idx];
        coef.push((col_x, 1.0));
    } pb.add_row(1.0..=1.0, &coef);


    //Constraint 6.1: Assign shift PH to staff who needs it
    if staff_group == GROUP_PH_OFF{
        for k in 0..DAY_NUM{
            if days[k].day_type == DAY_TYPE_PH{
                let mut coef: Vec<(highs::Col, f64)> = Vec::new();
                let x_idx = get_2D_idx(&SUBSET_X, &SHIFT_PH, &k);
                let col_x= total_vars[x_idx];
                coef.push((col_x, 1.0));
                pb.add_row(1.0..=1.0, &coef)
            } else {
                let mut coef: Vec<(highs::Col, f64)> = Vec::new();
                let x_idx = get_2D_idx(&SUBSET_X, &SHIFT_PH, &k);
                let col_x= total_vars[x_idx];
                coef.push((col_x, 1.0));
                pb.add_row(0.0..=0.0, &coef)
            }
        }
    //Constraint 6.2: Don't assign shift PH if 2 criteria do not meet
    } else {
        for k in 0..DAY_NUM{
            let mut coef: Vec<(highs::Col, f64)> = Vec::new();
            let x_idx = get_2D_idx(&SUBSET_X, &SHIFT_PH, &k);
            let col_x= total_vars[x_idx];
            coef.push((col_x, 1.0));
            pb.add_row(0.0..=0.0, &coef)
        }
    }

    //Constraint 7.1: Undesired afternoon shift after a dayoff
    for k in 0..(DAY_NUM-1) {
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        let mut x_idx = get_2D_idx(&SUBSET_X, &SHIFT_DO, &k);
        let col_x= total_vars[x_idx];
        coef.push((col_x, 1.0));
        for j in 0..SHIFT_NUM{
            if shifts[j].shift_type == SHIFT_TYPE_AFTERNOON{
                x_idx = get_2D_idx(&SUBSET_X, &j, &(k+1));
                let col_x= total_vars[x_idx];
                coef.push((col_x, 1.0));
            }
        } pb.add_row(0.0..=1.0, &coef)
    }

    //Constraint 7.2: Undesired afternoon shift after a PH shift
    for k in 0..(DAY_NUM-1){
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        let mut x_idx = get_2D_idx(&SUBSET_X, &SHIFT_PH, &k);
        let col_x= total_vars[x_idx];
        coef.push((col_x, 1.0));
        for j in 0..SHIFT_NUM{
            if shifts[j].shift_type == SHIFT_TYPE_AFTERNOON{
                x_idx = get_2D_idx(&SUBSET_X, &j, &(k+1));
                let col_x= total_vars[x_idx];
                coef.push((col_x, 1.0));
            }
        } pb.add_row(0.0..=1.0, &coef)
    }


    //Constraint 8: Undesired 3 consecutive afternoon shift
    for k in 1..(DAY_NUM-1) {
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        for j in 0..SHIFT_NUM{
            if shifts[j].shift_type == SHIFT_TYPE_AFTERNOON {
                let mut x_idx = get_2D_idx(&SUBSET_X, &j, &(k-1));
                let col_x = total_vars[x_idx];
                coef.push((col_x, 1.0));

                x_idx = get_2D_idx(&SUBSET_X, &j, &k);
                let col_x= total_vars[x_idx];
                coef.push((col_x, 1.0));

                x_idx = get_2D_idx(&SUBSET_X, &j, &(k+1));
                let col_x= total_vars[x_idx];
                coef.push((col_x, 1.0));
            }
        } pb.add_row(0.0..=2.0, &coef)
    }

    /*
    //Constraint 9: Undesire mixed AM-PM for fixed shift group
    if staff_group == GROUP_FIXED_SHIFT {
        for k in 0..DAY_NUM{
            for j in (0..SHIFT_NUM)
                .filter(|&j| shifts[j].shift_type == SHIFT_TYPE_AFTERNOON) {
                let mut coef: Vec<(highs::Col, f64)> = Vec::new();
                let mut x_idx = get_2D_idx(&SUBSET_X, &j, &k);
                let col = total_vars[x_idx];
                coef.push((col, 1.0));
            }
        } pb.add_row(0.0..=0.0, &coef)
    }
     */


    //Constraint 10: Required number of staffs for morning shifts
    for k in 0..DAY_NUM{
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        let morning_cov = days[k].morning_cov as f64;
        let diff_morning_cov = (morning_cov - actual_morning_cov[k] as f64).max(0.0);
        for j in (0..SHIFT_NUM)
            .filter(|&j| shifts[j].shift_type == SHIFT_TYPE_MORNING) {
            //Add variable x
            let x_idx = get_2D_idx(&SUBSET_X, &j, &k);
            let col_x = total_vars[x_idx];
            coef.push((col_x, 1.0));

            //Add variable z
            let z_idx = get_2D_idx(&SUBSET_Z, &j, &k);
            let col_z = total_vars[z_idx];
            coef.push((col_z, 1.0));

        } pb.add_row(diff_morning_cov..,&coef)
    }

    //Constraint 11: Required number of staffs for afternoon shifts
    for k in 0..DAY_NUM{
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        let afternoon_cov = days[k].afternoon_cov as f64;
        let diff_afternoon_cov = (afternoon_cov - actual_afternoon_cov[k] as f64).max(0.0);
        for j in (0..SHIFT_NUM)
            .filter(|&j| shifts[j].shift_type == SHIFT_TYPE_AFTERNOON) {
            //Add variable x
            let x_idx = get_2D_idx(&SUBSET_X, &j, &k);
            let col_x= total_vars[x_idx];
            coef.push((col_x, 1.0));

            //Add variable z
            let z_idx = get_2D_idx(&SUBSET_Z, &j, &k);
            let col_z= total_vars[z_idx];
            coef.push((col_z, 1.0));

        } pb.add_row(diff_afternoon_cov..,&coef)
    }

    //Constraint 12: Required number of staffs from an agency for morning shifts
    for k in 0..DAY_NUM{
        let diff_morning_agency = (1.0 - actual_morning_agency[k] as f64).max(0.0);
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();

        for j in (0..SHIFT_NUM)
            .filter(|&j| shifts[j].shift_type == SHIFT_TYPE_MORNING) {

            let x_idx = get_2D_idx(&SUBSET_X, &j, &k);
            let col_x= total_vars[x_idx];
            coef.push((col_x, 1.0));

            let z_idx = get_2D_idx(&SUBSET_Z, &j, &k);
            let col_z= total_vars[z_idx];
            coef.push((col_z, 1.0));
        } pb.add_row(diff_morning_agency.., &coef)
    }

    //Constraint 13: Required number of staffs from an agency for afternoon shifts
    for k in 0..DAY_NUM{
        let diff_afternoon_agency = (1.0 - actual_afternoon_agency[k] as f64).max(0.0);
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();

        for j in (0..SHIFT_NUM)
            .filter(|&j| shifts[j].shift_type == SHIFT_TYPE_AFTERNOON) {

            let x_idx = get_2D_idx(&SUBSET_X, &j, &k);
            let col_x= total_vars[x_idx];
            coef.push((col_x, 1.0));

            let z_idx = get_2D_idx(&SUBSET_Z, &j, &k);
            let col_z= total_vars[z_idx];
            coef.push((col_z, 1.0));
        } pb.add_row(diff_afternoon_agency.., &coef)
    }

    //Start solving optimization problem
    let solving = pb.optimise(Sense::Minimise).solve();

    let mut redeployment_schedule: Vec<usize> = Vec::new();
    let mut dummy_assignment: Vec<[usize;3]> = Vec::new();
    let mut actual_wh: f64 = 0.0;
    let obj_val: f64 = solving.objective_value();

    match solving.status() {
        HighsModelStatus::Optimal => {
            println!("Optimal solution found!");

            // 3. Extract the solution object
            let solution = solving.get_solution();

            //Export staffs schedule
            let mut week_schedule: Vec<usize> =  Vec::new();
            for k in 0..DAY_NUM{
                for j in 0..SHIFT_NUM{
                    let x_idx = get_2D_idx(&SUBSET_X, &j, &k);
                    let col = total_vars[x_idx];
                    let val = solution[col];
                    if val > 0.5 {
                        redeployment_schedule.push(j)
                    }
                }
            }

            //Export dummy assignment
            for j in 0..SHIFT_NUM{
                for k in 0..DAY_NUM{
                    let z_idx = get_2D_idx(&SUBSET_Z, &j, &k);
                    let col = total_vars[z_idx];
                    let val = solution[col];
                    if val > 0.5 {
                        dummy_assignment.push([k,j,(val as usize)])
                    }
                }
            }


            //Export actual working hour for each staff
            let actual_idx = SUBSET_ACTUAL;
            let col = total_vars[actual_idx];
            let val = solution[col];
            actual_wh = val;

        }
        HighsModelStatus::Infeasible => {
            println!("❌ The model is Infeasible. Check your constraints.");
            // Consider relaxing constraints or debugging specific rows here
        }
        HighsModelStatus::Unbounded => {
            println!("⚠ The model is Unbounded. Check for missing constraints.");
        }
        other_status => {
            println!("Solver finished with status: {:?}", other_status);
        }
    }
    RedeploymentSolution::new(redeployment_schedule, dummy_assignment, actual_wh, obj_val)
}
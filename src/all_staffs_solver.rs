#![allow(non_snake_case)]

use std::arch::x86_64::_mm256_testc_pd;
use crate::utils::*;
use crate::structs::*;
use highs::{Sense, HighsModelStatus, RowProblem};

fn get_1D_idx(subset: &usize, staff: &usize) -> usize {
    let flatten_idx = subset + staff;
    flatten_idx
}

fn get_3D_idx(subset: &usize, id: &usize, shift: &usize, day: &usize) -> usize{
    let flatten_idx = subset + id*(SHIFT_NUM*DAY_NUM) + shift*DAY_NUM + day;
    flatten_idx
}

pub fn run_all_staffs_solver(staffs: &Vec<Staff>,
                  dummy: &Vec<Dummy>,
                  shifts: &Vec<Shift>,
                  days: &Vec<Day>) -> Solution {

    //Define number of variables for flatten function
    let NUM_VARS_X: usize = STAFF_NUM*SHIFT_NUM*DAY_NUM;
    let NUM_VARS_Z: usize = DUMMY_NUM*SHIFT_NUM*DAY_NUM;
    let NUM_VARS_ACTUAL: usize = STAFF_NUM;
    let NUM_VARS_GAP: usize = STAFF_NUM;
    let NUM_VARS_TOTAL: usize = NUM_VARS_X + NUM_VARS_Z + NUM_VARS_ACTUAL + NUM_VARS_GAP;

    let SUBSET_X: usize =  0;
    let SUBSET_Z: usize = &SUBSET_X + &NUM_VARS_X;
    let SUBSET_ACTUAL: usize = &SUBSET_Z + &NUM_VARS_Z;
    let SUBSET_GAP: usize = &SUBSET_ACTUAL + &NUM_VARS_ACTUAL;

    //Initiate solver
    let mut pb = RowProblem::default();
    let mut total_vars: Vec<highs::Col> = Vec::new();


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
    for i in 0..STAFF_NUM {
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        let actual_idx = get_1D_idx(&SUBSET_ACTUAL, &i);
        let col = total_vars[actual_idx];
        coef.push((col, -1.0));

        for j in 0..SHIFT_NUM {
            for k in 0..DAY_NUM {
                let x_idx = get_3D_idx(&SUBSET_X, &i, &j, &k);
                let col = total_vars[x_idx];
                coef.push((col, (shifts[j].shift_duration as f64)))
            }
        }pb.add_row(0.0..=0.0, &coef)
    }

    //Constraint 2.1 Calculate gap working hour (1): 44 <= Gap + Actual <= Inf
    for i in 0..STAFF_NUM{
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        let actual_idx = get_1D_idx(&SUBSET_ACTUAL, &i);
        let actual_col = total_vars[actual_idx];
        coef.push((actual_col, 1.0));

        let gap_idx = get_1D_idx(&SUBSET_GAP, &i);
        let gap_col = total_vars[gap_idx];
        coef.push((gap_col, 1.0));

        //Add constraint
        pb.add_row(44.0.., &coef)
    }

    //Constraint 2.2 Calculate gap working hour(2): 0 <= Actual - Gap <= 44
    for i in 0..STAFF_NUM{
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        let actual_idx = get_1D_idx(&SUBSET_ACTUAL, &i);
        let actual_col= total_vars[actual_idx];
        coef.push((actual_col, 1.0));

        let gap_idx = get_1D_idx(&SUBSET_GAP, &i);
        let gap_col = total_vars[gap_idx];
        coef.push((gap_col, -1.0));

        //Add constraint
        pb.add_row(0.0..=44.0, &coef)
    }

    //Constraint 3 Calculate total penalty for dummy assignment
    let mut coef: Vec<(highs::Col, f64)> = Vec::new();
    for i_prime in 0..DUMMY_NUM{
        for j in 0..SHIFT_NUM{
            for k in 0..DAY_NUM{
                let z_idx = get_3D_idx(&SUBSET_Z, &i_prime, &j, &k);
                let col= total_vars[z_idx];
                coef.push((col, 1.0));
            }
        }
    } pb.add_row(0.0.., &coef);

    //Add set of constraints
    //Constraint 4: Each staff works exactly one shift per day
    for i in 0..STAFF_NUM{
        for k in 0..DAY_NUM{
            let mut coef: Vec<(highs::Col, f64)> = Vec::new();
            for j in 0..SHIFT_NUM{
                let x_idx = get_3D_idx(&SUBSET_X, &i, &j, &k);
                let col= total_vars[x_idx];
                coef.push((col, 1.0));
            }pb.add_row(1.0..=1.0, &coef)
        }
    }

    //Constraint 5: Each staff has exactly on DO shift per week
    for i in 0..STAFF_NUM{
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        for k in 0..DAY_NUM{
            let x_idx = get_3D_idx(&SUBSET_X, &i, &SHIFT_DO, &k);
            let col= total_vars[x_idx];
            coef.push((col, 1.0));
        }pb.add_row(1.0..=1.0, &coef)
    }


    //Constraint 6.1: Assign shift PH to staff who needs it
    for i in 0..STAFF_NUM{
        if staffs[i].group == GROUP_PH_OFF{
            for k in 0..DAY_NUM{
                if days[k].day_type == DAY_TYPE_PH{
                    let mut coef: Vec<(highs::Col, f64)> = Vec::new();
                    let x_idx = get_3D_idx(&SUBSET_X, &i, &SHIFT_PH, &k);
                    let col= total_vars[x_idx];
                    coef.push((col, 1.0));
                    pb.add_row(1.0..=1.0, &coef)
                }
            }
        //Constraint 6.2: Don't assign shift PH if 2 criteria do not meet
        } else {
            for k in 0..DAY_NUM{
                let mut coef: Vec<(highs::Col, f64)> = Vec::new();
                let x_idx = get_3D_idx(&SUBSET_X, &i, &SHIFT_PH, &k);
                let col= total_vars[x_idx];
                coef.push((col, 1.0));
                pb.add_row(0.0..=0.0, &coef)
            }
        }
    }

    //Constraint 7.1: Undesired afternoon shift after a dayoff
    for i in 0..STAFF_NUM{
        for k in 0..(DAY_NUM-1) {
            let mut coef: Vec<(highs::Col, f64)> = Vec::new();
            let mut x_idx = get_3D_idx(&SUBSET_X, &i, &SHIFT_DO, &k);
            let col= total_vars[x_idx];
            coef.push((col, 1.0));
            for j in 0..SHIFT_NUM{
                if shifts[j].shift_type == SHIFT_TYPE_AFTERNOON{
                    x_idx = get_3D_idx(&SUBSET_X, &i, &j, &(k+1));
                    let col= total_vars[x_idx];
                    coef.push((col, 1.0));
                }
            } pb.add_row(0.0..=1.0, &coef)
        }
    }

    //Constraint 7.2: Undesired afternoon shift after a PH shift
    for i in 0..STAFF_NUM{
        for k in 0..(DAY_NUM-1){
            let mut coef: Vec<(highs::Col, f64)> = Vec::new();
            let mut x_idx = get_3D_idx(&SUBSET_X, &i, &SHIFT_PH, &k);
            let col= total_vars[x_idx];
            coef.push((col, 1.0));
            for j in 0..SHIFT_NUM{
                if shifts[j].shift_type == SHIFT_TYPE_AFTERNOON{
                    x_idx = get_3D_idx(&SUBSET_X, &i, &j, &(k+1));
                    let col= total_vars[x_idx];
                    coef.push((col, 1.0));
                }
            } pb.add_row(0.0..=1.0, &coef)
        }
    }

    //Constraint 8: Undesired 3 consecutive afternoon shift
    for i in 0..STAFF_NUM{
        for k in 1..(DAY_NUM-1) {
            let mut coef: Vec<(highs::Col, f64)> = Vec::new();
            for j in 0..SHIFT_NUM{
                if shifts[j].shift_type == SHIFT_TYPE_AFTERNOON {
                    let mut x_idx = get_3D_idx(&SUBSET_X, &i, &j, &(k-1));
                    let col = total_vars[x_idx];
                    coef.push((col, 1.0));

                    x_idx = get_3D_idx(&SUBSET_X, &i, &j, &k);
                    let col= total_vars[x_idx];
                    coef.push((col, 1.0));

                    x_idx = get_3D_idx(&SUBSET_X, &i, &j, &(k+1));
                    let col= total_vars[x_idx];
                    coef.push((col, 1.0));
                }
            } pb.add_row(0.0..=2.0, &coef)
        }
    }

    //Constraint 9: Required number of staffs for morning shifts
    for k in 0..DAY_NUM{
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        let morning_cov = days[k].morning_cov as f64;
        for j in 0..SHIFT_NUM{
            if shifts[j].shift_type == SHIFT_TYPE_MORNING{
                for i in 0..STAFF_NUM{
                    let x_idx = get_3D_idx(&SUBSET_X, &i, &j, &k);
                    let col = total_vars[x_idx];
                        coef.push((col, 1.0));
                }
                for i_prime in 0..DUMMY_NUM{
                    let z_idx = get_3D_idx(&SUBSET_Z, &i_prime, &j, &k);
                    let col = total_vars[z_idx];
                        coef.push((col, 1.0));
                }
            }
        } pb.add_row(morning_cov..,&coef)
    }

    //Constraint 10: Required number of staffs for afternoon shifts
    for k in 0..DAY_NUM{
        let mut coef: Vec<(highs::Col, f64)> = Vec::new();
        let afternoon_cov = days[k].afternoon_cov as f64;
        for j in 0..SHIFT_NUM{
            if shifts[j].shift_type == SHIFT_TYPE_AFTERNOON{
                for i in 0..STAFF_NUM{
                    let x_idx = get_3D_idx(&SUBSET_X, &i, &j, &k);
                    let col= total_vars[x_idx];
                    coef.push((col, 1.0));

                }
                for i_prime in 0..DUMMY_NUM{
                    let z_idx = get_3D_idx(&SUBSET_Z, &i_prime, &j, &k);
                    let col= total_vars[z_idx];
                    coef.push((col, 1.0));
                }
            }
        } pb.add_row(afternoon_cov..,&coef)
    }

    /*
    //Constraint 11: Undesire mixed AM-PM for fixed shift group
    for i in 0..STAFF_NUM{
        if staffs[i].group == GROUP_FIXED_SHIFT {
            for k in 0..DAY_NUM{
                for j in (0..SHIFT_NUM)
                    .filter(|&j| shifts[j].shift_type != SHIFT_TYPE_AFTERNOON) {
                    let mut coef: Vec<(highs::Col, f64)> = Vec::new();
                    let mut x_idx = get_3D_idx(&SUBSET_X, &i, &j, &k);
                    let col = total_vars[x_idx];
                    coef.push((col, 1.0));
                }
            } pb.add_row(0.0..=0.0, &coef)
        }
    }
     */

    //Constraint 12: Required number of staffs from an agency for morning shifts
    for a in AGENCY.iter(){
        for k in 0..DAY_NUM{
            let mut coef: Vec<(highs::Col, f64)> = Vec::new();
            for j in 0..SHIFT_NUM{
                if shifts[j].shift_type == SHIFT_TYPE_MORNING {
                    for i in 0..STAFF_NUM{
                        if staffs[i].agency == *a {
                            let x_idx = get_3D_idx(&SUBSET_X, &i, &j, &k);
                            let col= total_vars[x_idx];
                            coef.push((col, 1.0));
                        }
                    }
                    for i_prime in 0..DUMMY_NUM{
                        if dummy[i_prime].agency == *a {
                            let z_idx = get_3D_idx(&SUBSET_Z, &i_prime, &j, &k);
                            let col= total_vars[z_idx];
                            coef.push((col, 1.0));
                        }
                    }
                }
            } pb.add_row(1.0.., &coef)
        }
    }

    //Constraint 13: Required number of staffs from an agency for afternoon shifts
    for a in AGENCY.iter(){
        for k in 0..DAY_NUM{
            let mut coef: Vec<(highs::Col, f64)> = Vec::new();
            for j in 0..SHIFT_NUM{
                if shifts[j].shift_type == SHIFT_TYPE_AFTERNOON {
                    for i in 0..STAFF_NUM{
                        if staffs[i].agency == *a {
                            let x_idx = get_3D_idx(&SUBSET_X, &i, &j, &k);
                            let col = total_vars[x_idx];
                            coef.push((col, 1.0));

                        }
                    }
                    for i_prime in 0..DUMMY_NUM{
                        if dummy[i_prime].agency == *a {
                            let z_idx = get_3D_idx(&SUBSET_Z, &i_prime, &j, &k);
                            let col= total_vars[z_idx];
                            coef.push((col, 1.0));
                        }
                    }
                }
            } pb.add_row(1.0.., &coef)
        }
    }

    //Start solving optimization problem
    let solving = pb.optimise(Sense::Minimise).solve();

    let mut staffs_schedule: Vec<Vec<usize>> = Vec::new();
    let mut dummy_assignment: Vec<[usize; 3]> = Vec::new();
    let mut actual_wh: Vec<usize> = Vec::new();
    let obj_val: f64 = solving.objective_value();

    match solving.status() {
        HighsModelStatus::Optimal => {
            println!("Optimal solution found!");

            // 3. Extract the solution object
            let solution = solving.get_solution();

            //Export staffs schedule
            for i in 0..STAFF_NUM{
                let mut week_schedule: Vec<usize> =  Vec::new();
                for k in 0..DAY_NUM{
                    for j in 0..SHIFT_NUM{
                        let x_idx = get_3D_idx(&SUBSET_X, &i, &j, &k);
                        let col = total_vars[x_idx];
                        let val = solution[col];
                        if val > 0.5 {
                            week_schedule.push(j)
                        }
                    }
                } staffs_schedule.push(week_schedule);
            }

            //Export dummy assignment
            for i in 0..DUMMY_NUM{
                for j in 0..SHIFT_NUM{
                    for k in 0..DAY_NUM{
                        let z_idx = get_3D_idx(&SUBSET_Z, &i, &j, &k);
                        let col = total_vars[z_idx];
                        let val = solution[col];
                        if val > 0.5 {
                            dummy_assignment.push([k,j,(val as usize)])
                        }
                    }
                }
            }

            //Export actual working hour for each staff
            for i in 0..STAFF_NUM{
                let actual_idx = get_1D_idx(&SUBSET_ACTUAL, &i);
                let col = total_vars[actual_idx];
                let val = solution[col];
                actual_wh.push(val as usize)
            }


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
    Solution::new(staffs_schedule, dummy_assignment, actual_wh, obj_val)
}
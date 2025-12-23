//Define all constant values
pub const SHIFT_NUM: usize = 7;
pub const STAFF_NUM: usize = 9;
pub const DAY_NUM: usize = 7;
pub const SHIFT_DO:usize = 5;
pub const SHIFT_PH:usize = 6;
pub const MORNING_SHIFT: [i32; 3] = [0, 1, 2];
pub const AFTERNOON_SHIFT: [i32; 2] = [3, 4];
//pub const ALL_SHIFT: [i32; 5] = [1, 2, 3, 4, 5];
//pub const OTHER_SHIFT: [i32; 2] = [6, 7];
//pub const WORKING_SHIFT: [i32; 5] = [1, 2, 3, 4 ,5];
pub const WEEK_NUM: usize = 4;
pub const AGENCY: [usize; 3] = [0,1,2];
pub const PENALTY: f64 = 100.0;
pub const DUMMY_NUM: usize = 3;
pub const GROUP_FIXED_SHIFT: usize = 1;
pub const GROUP_PH_OFF: usize = 2;
pub const SHIFT_TYPE_MORNING: usize = 0;
pub const SHIFT_TYPE_AFTERNOON: usize = 1;
pub const DAY_TYPE_WE: usize = 1;
pub const DAY_TYPE_PH: usize = 2;

//HiGHS params
pub const COEF_Z: f64 = PENALTY;
pub const COEF_GAP: f64 = 1.0;
pub const COEF_X: f64 = 0.0;
pub const COEF_ACTUAL: f64 = 0.0;
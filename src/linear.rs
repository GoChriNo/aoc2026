use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    ops::{Add, Div, Index, IndexMut, Mul, Sub, SubAssign},
};

pub struct Matrix<T> {
    data: Vec<T>,
    rows: usize,
    cols: usize,
}

impl<T: Copy> Matrix<T> {
    fn new() -> Self {
        Self {
            data: Vec::new(),
            rows: 0,
            cols: 0,
        }
    }

    fn add_row(&mut self, row: Vec<T>, index: usize) {
        let row_len = row.len();
        if row_len == 0 {
            return;
        }
        if self.cols != 0 && row_len != self.cols {
            panic!();
        }

        if index == self.rows {
            self.data.extend(row);
        } else {
            self.data.splice(index * self.cols..index * self.cols, row);
        }
        self.rows += 1;

        if self.cols == 0 {
            self.cols = row_len;
        }
    }

    fn add_col(&mut self, col: Vec<T>, index: usize) {
        if index > self.cols {
            panic!()
        };
        let col_len = col.len();
        if col_len == 0 {
            return;
        }
        if self.rows != 0 && col_len != self.rows {
            panic!();
        }
        for row in (1..self.rows + 1).rev() {
            self.data.insert(row * self.cols - (self.cols - index), col[row - 1]);
        }

        self.cols += 1;
        if self.rows == 0 {
            self.rows = col_len;
        }
    }

    fn delete_row(&mut self, index: usize) {
        if index >= self.rows {
            panic!()
        }

        if self.rows == 1 {
            self.data.clear();
            self.rows = 0;
            self.cols = 0;
            return;
        }

        self.data.drain(index * self.cols..index * self.cols + self.cols);
        self.rows -= 1;
    }

    fn delete_col(&mut self, index: usize) {
        if index >= self.cols {
            panic!()
        }

        if self.cols == 1 {
            self.data.clear();
            self.rows = 0;
            self.cols = 0;
            return;
        }

        for row in (1..self.rows + 1).rev() {
            self.data.remove((row - 1) * self.cols + index);
        }
        self.cols -= 1;
    }
}

impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;
    fn index(&self, (r, c): (usize, usize)) -> &T {
        &self.data[c + r * self.cols]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T {
        &mut self.data[c + r * self.cols]
    }
}

pub trait Scalar:
    Copy
    + Default
    + PartialEq
    + SubAssign
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
{
}

impl<X> Scalar for X where
    X: Copy + Default + PartialEq + SubAssign + Add<Output = X> + Sub<Output = X> + Mul<Output = X> + Div<Output = X>
{
}

pub trait Vector<C>:
    Copy + Default + SubAssign + Add<Output = Self> + Sub<Output = Self> + Mul<C, Output = Self> + Div<C, Output = Self>
{
}

impl<X, C> Vector<C> for X where
    X: Copy + Default + SubAssign + Add<Output = X> + Sub<Output = X> + Mul<C, Output = X> + Div<C, Output = X>
{
}

pub struct LinearSystemSolver<C, T> {
    eqs: Matrix<C>,
    rhs: Vec<T>,
    mapping: Vec<String>,
    already_imported: HashSet<String>,
    solved_variables: HashMap<usize, T>,
    final_solved_variables: HashMap<String, T>,
}

impl<C: Scalar + Display, T: Vector<C> + Display> LinearSystemSolver<C, T> {
    pub fn new() -> Self {
        Self {
            eqs: Matrix::new(),
            rhs: Vec::new(),
            mapping: Vec::new(),
            already_imported: HashSet::new(),
            solved_variables: HashMap::new(),
            final_solved_variables: HashMap::new(),
        }
    }

    // fn reverse_mapping(&self, i: usize) -> Option<String> {
    //     for (c, id) in &self.mapping {
    //         if *id == i {
    //             return Some(c.to_owned());
    //         }
    //     }
    //     return None;
    // }

    //equation must only contain variables on left and one constant on the right
    pub fn add_equation(&mut self, eq_lhs: Vec<(C, &str)>, eq_rhs: T) {
        let mut new_row: Vec<C> = vec![C::default(); self.eqs.cols];

        for (c, var) in eq_lhs {
            let var_owned = var.to_string();
            if !self.already_imported.contains(&var_owned) {
                self.already_imported.insert(var_owned.clone());
                self.mapping.push(var_owned.clone());
                self.eqs.add_col(vec![C::default(); self.eqs.rows], self.eqs.cols);
                new_row.push(C::default());
            }
            new_row[self.mapping.iter().position(|x| *x == var_owned).unwrap()] = c;
        }

        self.eqs.add_row(new_row, self.eqs.rows);
        self.rhs.push(eq_rhs);
    }

    fn replace_solved_variables(&mut self) {
        if self.eqs.data.len() == 0 {
            for (var, val) in &self.solved_variables {
                self.final_solved_variables.insert(self.mapping[*var].to_string(), *val);
            }
            self.solved_variables.clear();
            return;
        }

        for (var, val) in &self.solved_variables {
            for row in 0..self.eqs.rows {
                if self.eqs[(row, *var)] != C::default() {
                    let c = self.eqs[(row, *var)];
                    self.eqs[(row, *var)] = C::default();
                    self.rhs[row] = self.rhs[row] - (*val) * c;
                }
            }
        }

        for (var, val) in &self.solved_variables {
            self.final_solved_variables.insert(self.mapping[*var].to_string(), *val);
        }

        let mut vars: Vec<&usize> = self.solved_variables.keys().collect();
        vars.sort_by(|a, b| b.cmp(a));

        for var in vars {
            self.mapping.remove(*var);
            self.eqs.delete_col(*var);
        }

        self.solved_variables.clear();
    }

    fn simple_elimination(&mut self) {
        loop {
            let mut changed: bool = false;
            let mut rows_to_delete: Vec<usize> = Vec::new();
            for row in 0..self.eqs.rows {
                let mut index_of_vals: Vec<usize> = Vec::new();
                for col in 0..self.eqs.cols {
                    if self.eqs[(row, col)] != C::default() {
                        index_of_vals.push(col);
                    }
                }
                if index_of_vals.len() == 1 {
                    let i = index_of_vals[0];
                    self.solved_variables.insert(i, self.rhs[row] / self.eqs[(row, i)]);
                    changed = true;
                }
                if index_of_vals.len() <= 1 {
                    rows_to_delete.push(row);
                }
            }
            rows_to_delete.reverse();
            for row in rows_to_delete {
                self.eqs.delete_row(row);
                self.rhs.remove(row);
            }
            self.replace_solved_variables();
            if !changed {
                break;
            }
        }
    }

    fn eliminate_line(&mut self, to_eliminate: usize, row: usize, coefficient: C) {
        for col in 0..self.eqs.cols {
            let c = self.eqs[(row, col)];
            self.eqs[(to_eliminate, col)] -= c * coefficient;
        }
        let c = self.rhs[row];
        self.rhs[to_eliminate] -= c * coefficient;
    }

    pub fn solve(&mut self) {
        println!("start solving");
        assert!(self.eqs.rows == self.rhs.len());

        //naive elimination
        //self.simple_elimination();

        // main algorithm
        let mut r: usize = 0;
        for c in 0..self.eqs.cols {
            if r >= self.eqs.rows {
                break;
            }

            //search pivotrow
            let mut i = r;
            while self.eqs[(i, c)] == C::default() {
                i += 1;
                if i >= self.eqs.rows {
                    break;
                }
            }
            if i >= self.eqs.rows {
                continue;
            }

            // swap pivotrow
            if i != r {
                for col in 0..self.eqs.cols {
                    let tmp = self.eqs[(r, col)];
                    self.eqs[(r, col)] = self.eqs[(i, col)];
                    self.eqs[(i, col)] = tmp;
                }

                let tmp = self.rhs[r];
                self.rhs[r] = self.rhs[i];
                self.rhs[i] = tmp;
            }

            // divide pivotrow
            let pivot = self.eqs[(r, c)];
            for col in 0..self.eqs.cols {
                self.eqs[(r, col)] = self.eqs[(r, col)] / pivot;
            }
            self.rhs[r] = self.rhs[r] / pivot;

            // eliminate lines
            for row in 0..self.eqs.rows {
                if row == r {
                    continue;
                }
                if self.eqs[(row, c)] == C::default() {
                    continue;
                }

                let coefficient = self.eqs[(row, c)];

                self.eliminate_line(row, r, coefficient);
            }

            r += 1;
        }

        // find solutions
        self.simple_elimination();
    }

    pub fn get_result_for(&self, var: &str) -> T {
        *self.final_solved_variables.get(var).expect("no solution found")
    }
}

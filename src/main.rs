use rand::Rng;
use rayon::prelude::*;
use rayon::ThreadPoolBuilder;
use std::time::Instant;

fn initialize_matrix(rows: usize, cols: usize) -> Vec<Vec<i32>> {
    let mut rng = rand::rng();
    (0..rows)
    .map(|_| (0..cols).map(|_| rng.random_range(0..100)).collect())
    .collect()
}

fn multiply_matrices_sequential(a: &Vec<Vec<i32>>, b: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let rows = a.len();
    let cols_b = b[0].len();
    let cols_a = a[0].len();

    let mut result = vec![vec![0; cols_b]; rows];
    for i in 0..rows {
        for j in 0..cols_b {
            let mut temp = 0;
            for k in 0..cols_a {
                temp += a[i][k] * b[k][j];
            }
            result[i][j] = temp;
        }
    }
    result
}

fn multiply_matrices_parallel(a: &Vec<Vec<i32>>, b: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let rows = a.len();
    let cols_b = b[0].len();
    let cols_a = a[0].len();

    (0..rows)
    .into_par_iter()
    .map(|i| {
        let mut row = vec![0; cols_b];
        for j in 0..cols_b {
            let mut temp = 0;
            for k in 0..cols_a {
                temp += a[i][k] * b[k][j];
            }
            row[j] = temp;
        }
        row
    })
    .collect()
}

fn amdahl_speedup(alpha: f64, p: usize) -> f64 {
    1.0 / (alpha + (1.0 - alpha) / p as f64)
}

fn main() {
    let row_count = 200;
    let col_count = 400;
    let col_count2 = 600;
    let n_experiments = 5;

    let mut alpha_sum = 0.0;
    let mut error_sum = 0.0;

    for exp in 1..=n_experiments {
        let a = initialize_matrix(row_count, col_count);
        let b = initialize_matrix(col_count, col_count2);

        // sequential baseline
        let start = Instant::now();
        let _ = multiply_matrices_sequential(&a, &b);
        let seq_time = start.elapsed().as_secs_f64();

        let mut real_results = Vec::new();

        for &threads in &[1, 2, 4] {
            let pool = ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
            let par_time = pool.install(|| {
                let start = Instant::now();
                let _ = multiply_matrices_parallel(&a, &b);
                start.elapsed().as_secs_f64()
            });
            let real_speedup = seq_time / par_time;
            println!(
                "[Run {}] Threads: {}, time: {:.3} sec, speedup: {:.2}",
                exp, threads, par_time, real_speedup
            );
            real_results.push((threads, real_speedup));
        }

        // подбор alpha для этого прогона
        let mut best_alpha = 0.0;
        let mut best_error = f64::MAX;
        for step in 0..500 {
            let alpha = step as f64 / 1000.0;
            let mut error_sum_local = 0.0;
            for &(p, real) in &real_results {
                let theoretical = amdahl_speedup(alpha, p);
                error_sum_local += (theoretical - real).abs();
            }
            let avg_error = error_sum_local / real_results.len() as f64;
            if avg_error < best_error {
                best_error = avg_error;
                best_alpha = alpha;
            }
        }

        println!(
            "[Run {}] Best alpha ≈ {:.3}, avg error ≈ {:.3}",
            exp, best_alpha, best_error
        );

        alpha_sum += best_alpha;
        error_sum += best_error;
    }

    println!(
        "==============================\nGlobal stats over {} runs:",
        n_experiments
    );
    println!(
        "Average alpha: {:.3}, average error: {:.3}",
        alpha_sum / n_experiments as f64,
        error_sum / n_experiments as f64
    );
}

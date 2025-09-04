use rand::Rng;
use rayon::prelude::*;
use rayon::ThreadPoolBuilder;
use std::time::Instant;

// Инициализация матрицы случайными числами
fn initialize_matrix(rows: usize, cols: usize) -> Vec<Vec<i32>> {
    let mut rng = rand::rng();
    (0..rows)
    .map(|_| (0..cols).map(|_| rng.random_range(0..100)).collect())
    .collect()
}

// Последовательное умножение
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

// Параллельное умножение (аналог Parallel.For)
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

// Расчёт ускорения по формуле Амдала
fn amdahl_speedup(alpha: f64, p: usize) -> f64 {
    1.0 / (alpha + (1.0 - alpha) / p as f64)
}

fn main() {
    let row_count = 200;
    let col_count = 400;
    let col_count2 = 600;

    let a = initialize_matrix(row_count, col_count);
    let b = initialize_matrix(col_count, col_count2);

    // Базовое время последовательного варианта
    println!("Sequential multiplication...");
    let start = Instant::now();
    let _ = multiply_matrices_sequential(&a, &b);
    let seq_time = start.elapsed().as_secs_f64();
    println!("Time: {:.3} sec", seq_time);

    // Тесты на разном числе потоков
    for &threads in &[1, 2, 4] {
        let pool = ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .unwrap();

        pool.install(|| {
            println!("Parallel multiplication with {} threads...", threads);
            let start = Instant::now();
            let _ = multiply_matrices_parallel(&a, &b);
            let par_time = start.elapsed().as_secs_f64();
            println!("Time: {:.3} sec", par_time);

            let real_speedup = seq_time / par_time;
            // alpha можно варьировать (например, 0.05–0.1 для замеров)
            let alpha = 0.05;
            let ideal = amdahl_speedup(alpha, threads);
            println!(
                "Real speedup: {:.2}, Theoretical (alpha={}): {:.2}",
                     real_speedup, alpha, ideal
            );
        });
    }
}

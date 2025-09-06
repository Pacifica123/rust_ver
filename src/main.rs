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
    let row_count = 1000;
    let col_count = 400;
    let col_count2 = 600;

    let a = initialize_matrix(row_count, col_count);
    let b = initialize_matrix(col_count, col_count2);

    println!("Тест производительности умножения матриц");
    println!("Размеры матриц: A [{}×{}], B [{}×{}]\n", row_count, col_count, col_count, col_count2);

    println!("Последовательное умножение...");
    let start = Instant::now();
    let _ = multiply_matrices_sequential(&a, &b);
    let seq_time = start.elapsed().as_secs_f64();
    println!("  Затраченное время: {:>7.3} сек\n", seq_time);

    println!("{:<10} | {:>14} | {:>14} | {:>25}", "Потоки", "Время, сек", "Реальное ускорение", "Теоретическое ускорение");
    println!("{}", "-".repeat(70));

    for &threads in &[1, 2, 4] {
        let pool = ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();

        pool.install(|| {
            print!("{:<10} | ", threads);
            let start = Instant::now();
            let _ = multiply_matrices_parallel(&a, &b);
            let par_time = start.elapsed().as_secs_f64();
            print!("{:>14.3} | ", par_time);

            let real_speedup = seq_time / par_time;
            let alpha = 0.05;
            let ideal = amdahl_speedup(alpha, threads);
            print!("{:>14.2} | {:>25.2}\n", real_speedup, ideal);
        });
    }

    println!("\nПримечание: теоретическое ускорение рассчитано по закону Амдала (alpha = 0.05).");
}
